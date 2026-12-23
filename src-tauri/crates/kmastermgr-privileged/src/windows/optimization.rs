//! Service-native declarative registry optimizations with backup, verification,
//! and restore. Rules are compile-time shared with the core crate.
use kmastermgr_privileged_protocol::{
    OptimizationAction, OptimizationRequest, OptimizationRuleResult, OptimizationRuleState,
    OptimizationTaskStatus,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use winreg::{
    enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_DWORD, REG_EXPAND_SZ, REG_SZ},
    RegKey, RegValue,
};

const RULES_SOURCE: &str = include_str!("../../../kmastermgr-core/rules/optimization/rules.toml");
const MAX_RULES: usize = 32;
const MAX_RULE_ID_LEN: usize = 64;
const BACKUP_SCHEMA_VERSION: u32 = 1;
const ALLOWED_ROOTS: [&str; 2] = [r"SOFTWARE\Microsoft", r"SYSTEM\CurrentControlSet\Control"];

#[derive(Debug, Clone, Deserialize)]
struct RulesFile {
    schema_version: u32,
    rules: Vec<OptimizationRule>,
}

#[derive(Debug, Clone, Deserialize)]
struct OptimizationRule {
    id: String,
    category: String,
    risk: String,
    hive: String,
    path: String,
    value_name: String,
    value_type: String,
    string_value: Option<String>,
    dword_value: Option<u32>,
}

impl OptimizationRule {
    fn target(&self) -> Result<RegistryValue, String> {
        match (
            self.value_type.as_str(),
            &self.string_value,
            self.dword_value,
        ) {
            ("string", Some(value), None) => Ok(RegistryValue::String(value.clone())),
            ("dword", None, Some(value)) => Ok(RegistryValue::Dword(value)),
            _ => Err(format!(
                "optimization rule {} has mismatched value data",
                self.id
            )),
        }
    }
}

fn validate_rule(rule: &OptimizationRule) -> Result<(), String> {
    if rule.id.trim().is_empty() || rule.id.len() > MAX_RULE_ID_LEN || rule.id.trim() != rule.id {
        return Err("optimization rule id is invalid".into());
    }
    if rule.hive != "HKLM" {
        return Err(format!("optimization rule {} must target HKLM", rule.id));
    }
    if !ALLOWED_ROOTS
        .iter()
        .any(|root| rule.path == *root || rule.path.starts_with(&format!("{root}\\")))
        || rule.path.len() > 240
        || rule.path.contains("..")
        || rule.path.ends_with('\\')
    {
        return Err(format!(
            "optimization rule {} path is not allowlisted",
            rule.id
        ));
    }
    if rule.value_name.trim().is_empty()
        || rule.value_name.len() > 120
        || rule.value_name.contains('\\')
    {
        return Err(format!(
            "optimization rule {} value name is invalid",
            rule.id
        ));
    }
    if rule.category.trim().is_empty() || rule.risk != "low" {
        return Err(format!(
            "optimization rule {} must declare a category and low risk",
            rule.id
        ));
    }
    rule.target()?;
    Ok(())
}

fn parse_rules(source: &str) -> Result<Vec<OptimizationRule>, String> {
    let parsed: RulesFile = toml::from_str(source)
        .map_err(|error| format!("optimization rules TOML is invalid: {error}"))?;
    if parsed.schema_version != 1 {
        return Err("optimization rules schema version is unsupported".into());
    }
    if parsed.rules.is_empty() || parsed.rules.len() > MAX_RULES {
        return Err("optimization rules count is out of bounds".into());
    }
    let mut seen = HashSet::new();
    for rule in &parsed.rules {
        validate_rule(rule)?;
        if !seen.insert(rule.id.clone()) {
            return Err(format!("duplicate optimization rule id {}", rule.id));
        }
    }
    Ok(parsed.rules)
}

fn rules() -> &'static [OptimizationRule] {
    use std::sync::OnceLock;
    static RULES: OnceLock<Vec<OptimizationRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        parse_rules(RULES_SOURCE)
            .unwrap_or_else(|error| panic!("embedded optimization rules must be valid: {error}"))
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RegistryValue {
    String(String),
    Dword(u32),
}

impl RegistryValue {
    fn display(&self) -> String {
        match self {
            Self::String(value) => value.clone(),
            Self::Dword(value) => value.to_string(),
        }
    }
    fn backup(&self) -> BackupValue {
        match self {
            Self::String(value) => BackupValue {
                value_type: "string".into(),
                string_value: Some(value.clone()),
                dword_value: None,
            },
            Self::Dword(value) => BackupValue {
                value_type: "dword".into(),
                string_value: None,
                dword_value: Some(*value),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BackupValue {
    value_type: String,
    string_value: Option<String>,
    dword_value: Option<u32>,
}

impl BackupValue {
    fn decode(&self) -> Result<RegistryValue, String> {
        match (
            self.value_type.as_str(),
            &self.string_value,
            self.dword_value,
        ) {
            ("string", Some(value), None) => Ok(RegistryValue::String(value.clone())),
            ("dword", None, Some(value)) => Ok(RegistryValue::Dword(value)),
            _ => Err("backup registry value is invalid".into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BackupEntry {
    rule_id: String,
    path: String,
    value_name: String,
    existed: bool,
    original: Option<BackupValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BackupFile {
    schema_version: u32,
    backup_id: String,
    entries: Vec<BackupEntry>,
}

fn decode_registry_string(bytes: &[u8]) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("registry string value is not UTF-16".into());
    }
    let mut units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|chunk| u16::from_le_bytes(*chunk))
        .collect::<Vec<_>>();
    while units.last() == Some(&0) {
        units.pop();
    }
    String::from_utf16(&units).map_err(|error| format!("registry string is invalid: {error}"))
}

fn read_value(rule: &OptimizationRule) -> Result<Option<RegistryValue>, String> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(&rule.path, KEY_READ)
        .map_err(|error| format!("open registry key failed: {error}"))?;
    match key.get_raw_value(&rule.value_name) {
        Ok(RegValue { bytes, vtype }) if vtype == REG_SZ || vtype == REG_EXPAND_SZ => {
            Ok(Some(RegistryValue::String(decode_registry_string(&bytes)?)))
        }
        Ok(RegValue { bytes, vtype }) if vtype == REG_DWORD && bytes.len() >= 4 => {
            Ok(Some(RegistryValue::Dword(u32::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3],
            ]))))
        }
        Ok(_) => Err(format!(
            "registry value {} has an unsupported type",
            rule.value_name
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("read registry value failed: {error}")),
    }
}

fn write_value(rule: &OptimizationRule, value: &RegistryValue) -> Result<(), String> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(&rule.path, KEY_READ | KEY_WRITE)
        .map_err(|error| format!("open registry key for write failed: {error}"))?;
    match value {
        RegistryValue::String(value) => key
            .set_value(&rule.value_name, value)
            .map_err(|error| format!("write registry string failed: {error}")),
        RegistryValue::Dword(value) => key
            .set_value(&rule.value_name, value)
            .map_err(|error| format!("write registry dword failed: {error}")),
    }
}

fn backup_path() -> PathBuf {
    std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
        .join("KMaster")
        .join("optimization-backup.json")
}

fn save_backup(path: &Path, backup: &BackupFile) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("create backup dir failed: {error}"))?;
    }
    let json = serde_json::to_vec_pretty(backup)
        .map_err(|error| format!("serialize backup failed: {error}"))?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, json).map_err(|error| format!("write backup temp failed: {error}"))?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("replace backup failed: {error}"))?;
    }
    fs::rename(&temp, path).map_err(|error| format!("commit backup failed: {error}"))
}

fn load_backup(path: &Path) -> Result<BackupFile, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("read optimization backup failed: {error}"))?;
    let backup: BackupFile = serde_json::from_slice(&bytes)
        .map_err(|error| format!("parse optimization backup failed: {error}"))?;
    if backup.schema_version != BACKUP_SCHEMA_VERSION
        || backup.backup_id.trim().is_empty()
        || backup.backup_id.len() > 64
    {
        return Err("optimization backup header is invalid".into());
    }
    for entry in &backup.entries {
        if entry.rule_id.trim().is_empty()
            || entry.path.is_empty()
            || entry.value_name.is_empty()
            || (entry.existed && entry.original.is_none())
            || (!entry.existed && entry.original.is_some())
        {
            return Err("optimization backup entry is invalid".into());
        }
        if let Some(original) = &entry.original {
            original.decode()?;
        }
    }
    Ok(backup)
}

fn state(rule: &OptimizationRule, state: OptimizationRuleState) -> OptimizationRuleResult {
    OptimizationRuleResult {
        rule_id: rule.id.clone(),
        state,
        before_value: None,
        after_value: None,
        message: None,
    }
}

fn selected_rules<'a>(
    request: &OptimizationRequest,
    rules: &'a [OptimizationRule],
) -> Result<Vec<&'a OptimizationRule>, String> {
    if request.selected_rule_ids.is_empty() {
        if request.action == OptimizationAction::Preview {
            return Ok(rules.iter().collect());
        }
        return Err("optimization rule selection is required".into());
    }
    let mut selected = Vec::new();
    for id in &request.selected_rule_ids {
        let Some(rule) = rules.iter().find(|rule| rule.id == *id) else {
            return Err(format!("unknown optimization rule {id}"));
        };
        selected.push(rule);
    }
    Ok(selected)
}

fn preview_rules(rules: &[&OptimizationRule]) -> (Vec<OptimizationRuleResult>, bool) {
    let mut results = Vec::new();
    let mut failed = false;
    for rule in rules {
        let mut result = state(rule, OptimizationRuleState::Pending);
        match (read_value(rule), rule.target()) {
            (Ok(current), Ok(target)) => {
                result.before_value = current.as_ref().map(RegistryValue::display);
                result.after_value = Some(target.display());
                if current.as_ref() == Some(&target) {
                    result.state = OptimizationRuleState::AlreadyOptimized;
                }
            }
            (Err(error), _) | (_, Err(error)) => {
                failed = true;
                result.state = OptimizationRuleState::Failed;
                result.message = Some(error);
            }
        }
        results.push(result);
    }
    (results, failed)
}

fn verify_rules(rules: &[&OptimizationRule]) -> (Vec<OptimizationRuleResult>, bool, bool) {
    let mut results = Vec::new();
    let mut any_failed = false;
    let mut all_verified = true;
    for rule in rules {
        let mut result = state(rule, OptimizationRuleState::Verified);
        match (read_value(rule), rule.target()) {
            (Ok(current), Ok(target)) => {
                result.before_value = current.as_ref().map(RegistryValue::display);
                result.after_value = Some(target.display());
                if current.as_ref() != Some(&target) {
                    result.state = OptimizationRuleState::Drifted;
                    all_verified = false;
                }
            }
            (Err(error), _) | (_, Err(error)) => {
                any_failed = true;
                all_verified = false;
                result.state = OptimizationRuleState::Failed;
                result.message = Some(error);
            }
        }
        results.push(result);
    }
    (results, any_failed, all_verified)
}

fn restore_entry(entry: &BackupEntry) -> Result<(), String> {
    let key_path = entry.path.clone();
    let value_name = entry.value_name.clone();
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(&key_path, KEY_READ | KEY_WRITE)
        .map_err(|error| format!("open registry key for restore failed: {error}"))?;
    if entry.existed {
        let original = entry
            .original
            .as_ref()
            .ok_or_else(|| "backup entry has no original value".to_string())?
            .decode()?;
        match original {
            RegistryValue::String(value) => key
                .set_value(&value_name, &value)
                .map_err(|error| format!("restore registry string failed: {error}"))?,
            RegistryValue::Dword(value) => key
                .set_value(&value_name, &value)
                .map_err(|error| format!("restore registry dword failed: {error}"))?,
        }
    } else {
        match key.delete_value(&value_name) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("delete restored registry value failed: {error}")),
        }
    }
    Ok(())
}

fn original_display(entry: &BackupEntry) -> Option<String> {
    if !entry.existed {
        return None;
    }
    entry.original.as_ref().map(|value| match value {
        BackupValue {
            value_type,
            string_value,
            dword_value,
        } if value_type == "string" => string_value.clone().unwrap_or_default(),
        BackupValue {
            value_type,
            dword_value,
            ..
        } if value_type == "dword" => dword_value.unwrap_or_default().to_string(),
        _ => String::new(),
    })
}

fn restore_rules(
    backup: &BackupFile,
    request: &OptimizationRequest,
) -> (Vec<OptimizationRuleResult>, bool, bool) {
    let mut results = Vec::new();
    let mut any_failed = false;
    let mut all_restored = true;
    let selected = &request.selected_rule_ids;
    for entry in &backup.entries {
        if !selected.is_empty() && !selected.contains(&entry.rule_id) {
            continue;
        }
        let mut result = OptimizationRuleResult {
            rule_id: entry.rule_id.clone(),
            state: OptimizationRuleState::Restored,
            before_value: None,
            after_value: original_display(entry),
            message: None,
        };
        match restore_entry(entry) {
            Ok(()) => {
                result.state = OptimizationRuleState::Restored;
            }
            Err(error) => {
                any_failed = true;
                all_restored = false;
                result.state = OptimizationRuleState::Failed;
                result.message = Some(error);
            }
        }
        results.push(result);
    }
    for id in selected {
        if !backup.entries.iter().any(|entry| entry.rule_id == *id) {
            all_restored = false;
            results.push(OptimizationRuleResult {
                rule_id: id.clone(),
                state: OptimizationRuleState::Skipped,
                before_value: None,
                after_value: None,
                message: Some("rule is not present in the optimization backup".into()),
            });
        }
    }
    (results, any_failed, all_restored)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OptimizationRunSummary {
    pub status: OptimizationTaskStatus,
    pub backup_id: Option<String>,
    pub rules: Vec<OptimizationRuleResult>,
    pub verified: bool,
    pub message: Option<String>,
}

fn summary(
    status: OptimizationTaskStatus,
    backup_id: Option<String>,
    rules: Vec<OptimizationRuleResult>,
    verified: bool,
    message: Option<String>,
) -> OptimizationRunSummary {
    OptimizationRunSummary {
        status,
        backup_id,
        rules,
        verified,
        message,
    }
}

fn now_backup_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    format!("opt-{millis}")
}

pub(crate) fn run(request: &OptimizationRequest) -> OptimizationRunSummary {
    static EXECUTION: Mutex<()> = Mutex::new(());
    let Ok(_guard) = EXECUTION.try_lock() else {
        return summary(
            OptimizationTaskStatus::Busy,
            None,
            Vec::new(),
            false,
            Some("another optimization task is already running".into()),
        );
    };
    let all_rules = rules();
    let selected = match selected_rules(request, all_rules) {
        Ok(selected) => selected,
        Err(error) => {
            return summary(
                OptimizationTaskStatus::Failed,
                None,
                Vec::new(),
                false,
                Some(error),
            )
        }
    };
    if request.action == OptimizationAction::Preview {
        let (results, failed) = preview_rules(&selected);
        return summary(
            if failed {
                OptimizationTaskStatus::Partial
            } else {
                OptimizationTaskStatus::Completed
            },
            None,
            results,
            !failed,
            None,
        );
    }
    if request.action == OptimizationAction::Verify {
        let (results, any_failed, all_verified) = verify_rules(&selected);
        let status = if any_failed {
            OptimizationTaskStatus::Partial
        } else if all_verified {
            OptimizationTaskStatus::Completed
        } else {
            OptimizationTaskStatus::Failed
        };
        return summary(status, None, results, all_verified, None);
    }
    if request.action == OptimizationAction::Restore {
        let path = backup_path();
        let backup = match load_backup(&path) {
            Ok(backup) => backup,
            Err(error) => {
                return summary(
                    OptimizationTaskStatus::Failed,
                    None,
                    Vec::new(),
                    false,
                    Some(error),
                )
            }
        };
        let (results, any_failed, all_restored) = restore_rules(&backup, request);
        return summary(
            if any_failed {
                OptimizationTaskStatus::Partial
            } else if all_restored {
                OptimizationTaskStatus::Completed
            } else {
                OptimizationTaskStatus::Failed
            },
            Some(backup.backup_id.clone()),
            results,
            all_restored,
            None,
        );
    }

    // Apply: build a complete backup before touching any registry value.
    let mut backup_entries = Vec::new();
    let mut results = Vec::new();
    let mut failed = false;
    for rule in &selected {
        let target = match rule.target() {
            Ok(target) => target,
            Err(error) => {
                failed = true;
                let mut result = state(rule, OptimizationRuleState::Failed);
                result.message = Some(error);
                results.push(result);
                continue;
            }
        };
        match read_value(rule) {
            Ok(current) if current.as_ref() == Some(&target) => {
                let mut result = state(rule, OptimizationRuleState::AlreadyOptimized);
                result.before_value = current.as_ref().map(RegistryValue::display);
                result.after_value = Some(target.display());
                results.push(result);
            }
            Ok(current) => {
                let original = current.as_ref().map(RegistryValue::backup);
                backup_entries.push(BackupEntry {
                    rule_id: rule.id.clone(),
                    path: rule.path.clone(),
                    value_name: rule.value_name.clone(),
                    existed: current.is_some(),
                    original,
                });
                let mut result = state(rule, OptimizationRuleState::Pending);
                result.before_value = current.as_ref().map(RegistryValue::display);
                result.after_value = Some(target.display());
                results.push(result);
            }
            Err(error) => {
                failed = true;
                let mut result = state(rule, OptimizationRuleState::Failed);
                result.message = Some(error);
                results.push(result);
            }
        }
    }
    if failed {
        return summary(
            OptimizationTaskStatus::Failed,
            None,
            results,
            false,
            Some("optimization preview failed; no registry value was changed".into()),
        );
    }
    if backup_entries.is_empty() {
        return summary(OptimizationTaskStatus::Completed, None, results, true, None);
    }
    let backup_id = now_backup_id();
    let backup = BackupFile {
        schema_version: BACKUP_SCHEMA_VERSION,
        backup_id: backup_id.clone(),
        entries: backup_entries,
    };
    let path = backup_path();
    if let Err(error) = save_backup(&path, &backup) {
        return summary(
            OptimizationTaskStatus::Failed,
            None,
            results,
            false,
            Some(error),
        );
    }

    let mut applied = Vec::new();
    for rule in &selected {
        let Some(entry) = backup.entries.iter().find(|entry| entry.rule_id == rule.id) else {
            continue;
        };
        let target = match rule.target() {
            Ok(target) => target,
            Err(_) => continue,
        };
        let result = results
            .iter_mut()
            .find(|result| result.rule_id == rule.id)
            .expect("selected rule has a result");
        match write_value(rule, &target).and_then(|()| read_value(rule)) {
            Ok(current) if current.as_ref() == Some(&target) => {
                result.state = OptimizationRuleState::Applied;
                applied.push(entry.clone());
            }
            Ok(_) => {
                failed = true;
                result.state = OptimizationRuleState::Failed;
                result.message = Some("registry value verification failed after write".into());
                break;
            }
            Err(error) => {
                failed = true;
                result.state = OptimizationRuleState::Failed;
                result.message = Some(error);
                break;
            }
        }
    }
    if failed {
        for entry in &applied {
            let _ = restore_entry(entry);
        }
        for result in &mut results {
            if result.state == OptimizationRuleState::Applied {
                result.state = OptimizationRuleState::Failed;
                result.message = Some("rolled back after optimization failure".into());
            }
        }
        return summary(
            OptimizationTaskStatus::Failed,
            Some(backup_id),
            results,
            false,
            Some("optimization failed and applied values were rolled back".into()),
        );
    }
    summary(
        OptimizationTaskStatus::Completed,
        Some(backup_id),
        results,
        true,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_rules_are_low_risk_hklm_only() {
        let rules = rules();
        assert_eq!(rules.len(), 3);
        for rule in rules {
            assert_eq!(rule.hive, "HKLM");
            assert_eq!(rule.risk, "low");
            assert!(
                rule.path.starts_with("SOFTWARE\\Microsoft\\")
                    || rule.path.starts_with("SYSTEM\\CurrentControlSet\\Control")
            );
        }
    }

    #[test]
    fn invalid_rules_are_rejected() {
        for source in [
            "schema_version = 1\n[[rules]]\nid = \"x\"\ncategory = \"boot\"\nrisk = \"low\"\nhive = \"HKCU\"\npath = \"Software\\\\X\"\nvalue_name = \"V\"\nvalue_type = \"string\"\nstring_value = \"Y\"\n",
            "schema_version = 1\n[[rules]]\nid = \"x\"\ncategory = \"boot\"\nrisk = \"low\"\nhive = \"HKLM\"\npath = \"SOFTWARE\\\\Microsoft\\\\X\"\nvalue_name = \"V\"\nvalue_type = \"string\"\n",
            "schema_version = 1\n[[rules]]\nid = \"x\"\ncategory = \"boot\"\nrisk = \"low\"\nhive = \"HKLM\"\npath = \"SOFTWARE\\\\Microsoft\\\\X\"\nvalue_name = \"V\"\nvalue_type = \"dword\"\ndword_value = 1\n[[rules]]\nid = \"x\"\ncategory = \"boot\"\nrisk = \"low\"\nhive = \"HKLM\"\npath = \"SOFTWARE\\\\Microsoft\\\\Y\"\nvalue_name = \"V\"\nvalue_type = \"dword\"\ndword_value = 1\n",
        ] {
            assert!(parse_rules(source).is_err());
        }
    }

    #[test]
    fn backup_round_trip_preserves_missing_and_existing_values() {
        let backup = BackupFile {
            schema_version: BACKUP_SCHEMA_VERSION,
            backup_id: "opt-test".into(),
            entries: vec![
                BackupEntry {
                    rule_id: "a".into(),
                    path: "SOFTWARE\\Microsoft\\A".into(),
                    value_name: "Va".into(),
                    existed: true,
                    original: Some(RegistryValue::String("old".into()).backup()),
                },
                BackupEntry {
                    rule_id: "b".into(),
                    path: "SYSTEM\\CurrentControlSet\\Control".into(),
                    value_name: "Vb".into(),
                    existed: false,
                    original: None,
                },
            ],
        };
        let encoded = serde_json::to_vec(&backup).unwrap();
        let decoded: BackupFile = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded, backup);
        assert_eq!(
            original_display(&decoded.entries[0]).as_deref(),
            Some("old")
        );
        assert_eq!(original_display(&decoded.entries[1]), None);
    }

    #[test]
    fn selection_requires_known_unique_rules() {
        let rules = rules();
        let preview = OptimizationRequest {
            action: OptimizationAction::Preview,
            selected_rule_ids: Vec::new(),
        };
        assert_eq!(selected_rules(&preview, rules).unwrap().len(), 3);
        let invalid = OptimizationRequest {
            action: OptimizationAction::Preview,
            selected_rule_ids: vec!["missing".into()],
        };
        assert!(selected_rules(&invalid, rules).is_err());
        let apply_without_selection = OptimizationRequest {
            action: OptimizationAction::Apply,
            selected_rule_ids: Vec::new(),
        };
        assert!(selected_rules(&apply_without_selection, rules).is_err());
    }
}
