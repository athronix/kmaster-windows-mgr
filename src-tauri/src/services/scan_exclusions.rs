//! Reads the desktop scan-exclusion preferences for resident service APIs.
//!
//! The frontend persists `scanExclusionPreferences` inside the plugin-store
//! `settings.json` document. Service APIs run without a WebView, so they read
//! the same document through the plugin store and fail closed when a present
//! preference document is invalid instead of silently dropping exclusions.

use kmastermgr_core::{ExcludedNameKind, ScanExclusionOptions, ScanNameExclusion};
use serde_json::Value;
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const PREFERENCES_KEY: &str = "scanExclusionPreferences";
const CLEANUP_SCOPE: &str = "cleanup";
const KNOWN_SCOPES: &[&str] = &["cleanup", "largeFiles", "duplicateFiles", "analysis"];
const MAX_EXCLUDED_FOLDERS: usize = 50;
const MAX_EXCLUDED_NAMES: usize = 50;

/// Loads the `cleanup` scope exclusions from the desktop settings document.
///
/// A missing settings file or key means the user configured no exclusions.
/// Any present but invalid preference value returns an error so callers never
/// execute cleanup with silently weakened protection.
pub(crate) fn cleanup_exclusions(app: &tauri::AppHandle) -> Result<ScanExclusionOptions, String> {
    let store = app
        .store_builder(SETTINGS_FILE)
        .disable_auto_save()
        .build()
        .map_err(|error| format!("settings store unavailable: {error}"))?;
    match store.get(PREFERENCES_KEY) {
        Some(value) => parse_cleanup_exclusions(&value),
        None => Ok(ScanExclusionOptions::default()),
    }
}

fn parse_scopes(value: Option<&Value>) -> Result<Vec<&'static str>, String> {
    let array = value
        .and_then(Value::as_array)
        .ok_or_else(|| "scan exclusion scopes are missing".to_string())?;
    if array.is_empty() || array.len() > KNOWN_SCOPES.len() {
        return Err("scan exclusion scopes are invalid".to_string());
    }
    let mut scopes = Vec::with_capacity(array.len());
    for entry in array {
        let scope = entry
            .as_str()
            .filter(|scope| KNOWN_SCOPES.contains(scope))
            .ok_or_else(|| "scan exclusion scope is unknown".to_string())?;
        if scopes.contains(&scope) {
            return Err("scan exclusion scopes contain duplicates".to_string());
        }
        scopes.push(
            KNOWN_SCOPES
                .iter()
                .find(|known| **known == scope)
                .copied()
                .unwrap_or_default(),
        );
    }
    Ok(scopes)
}

fn valid_excluded_name(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name != "."
        && name != ".."
        && name.len() <= 255
        && !name
            .chars()
            .any(|character| character.is_control() || "\\/:*?\"<>|".contains(character))
}

pub(crate) fn parse_cleanup_exclusions(value: &Value) -> Result<ScanExclusionOptions, String> {
    if value.is_null() {
        return Ok(ScanExclusionOptions::default());
    }
    let object = value
        .as_object()
        .ok_or_else(|| "scan exclusion preferences are not an object".to_string())?;
    let schema_version = object
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .ok_or_else(|| "scan exclusion schema version is missing".to_string())?;
    if schema_version != 2 && schema_version != 3 {
        return Err("unsupported scan exclusion schema version".to_string());
    }

    let folders = object
        .get("folders")
        .and_then(Value::as_array)
        .ok_or_else(|| "scan exclusion folders are missing".to_string())?;
    if folders.len() > MAX_EXCLUDED_FOLDERS {
        return Err("too many scan exclusion folders".to_string());
    }
    let mut paths = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();
    for folder in folders {
        let folder = folder
            .as_object()
            .ok_or_else(|| "scan exclusion folder is not an object".to_string())?;
        let path = folder
            .get("path")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|path| !path.is_empty() && path.len() <= 32_768)
            .filter(|path| !path.chars().any(char::is_control))
            .ok_or_else(|| "scan exclusion folder path is invalid".to_string())?;
        let scopes = parse_scopes(folder.get("scopes"))?;
        if !seen_paths.insert(path.to_lowercase()) {
            return Err("scan exclusion folders contain duplicates".to_string());
        }
        if scopes.contains(&CLEANUP_SCOPE) {
            paths.push(path.to_string());
        }
    }

    let mut names = Vec::new();
    if schema_version == 3 {
        let entries = object
            .get("names")
            .and_then(Value::as_array)
            .ok_or_else(|| "scan exclusion names are missing".to_string())?;
        if entries.len() > MAX_EXCLUDED_NAMES {
            return Err("too many scan exclusion names".to_string());
        }
        let mut seen_names = std::collections::HashSet::new();
        for entry in entries {
            let entry = entry
                .as_object()
                .ok_or_else(|| "scan exclusion name is not an object".to_string())?;
            let name = entry
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| valid_excluded_name(name))
                .ok_or_else(|| "scan exclusion name is invalid".to_string())?;
            let kind = match entry.get("kind").and_then(Value::as_str) {
                Some("file") => ExcludedNameKind::File,
                Some("folder") => ExcludedNameKind::Folder,
                _ => return Err("scan exclusion name kind is invalid".to_string()),
            };
            let scopes = parse_scopes(entry.get("scopes"))?;
            let kind_key = match kind {
                ExcludedNameKind::File => "file",
                ExcludedNameKind::Folder => "folder",
            };
            if !seen_names.insert(format!("{kind_key}:{name}")) {
                return Err("scan exclusion names contain duplicates".to_string());
            }
            if scopes.contains(&CLEANUP_SCOPE) {
                names.push(ScanNameExclusion {
                    name: name.to_string(),
                    kind,
                });
            }
        }
    }

    Ok(ScanExclusionOptions { paths, names })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_or_null_preferences_mean_no_exclusions() {
        assert_eq!(
            parse_cleanup_exclusions(&Value::Null).expect("null preferences are empty"),
            ScanExclusionOptions::default()
        );
    }

    #[test]
    fn v3_preferences_keep_only_cleanup_scope_entries() {
        let value = json!({
            "schemaVersion": 3,
            "folders": [
                { "path": "C:\\Temp\\Keep", "scopes": ["cleanup", "analysis"] },
                { "path": "D:\\Other", "scopes": ["largeFiles"] }
            ],
            "names": [
                { "name": "cache.bin", "kind": "file", "scopes": ["cleanup"] },
                { "name": "node_modules", "kind": "folder", "scopes": ["duplicateFiles"] }
            ]
        });
        let options = parse_cleanup_exclusions(&value).expect("valid v3 preferences");
        assert_eq!(options.paths, vec!["C:\\Temp\\Keep".to_string()]);
        assert_eq!(
            options.names,
            vec![ScanNameExclusion {
                name: "cache.bin".to_string(),
                kind: ExcludedNameKind::File,
            }]
        );
    }

    #[test]
    fn v2_preferences_have_no_name_exclusions() {
        let value = json!({
            "schemaVersion": 2,
            "folders": [{ "path": "C:\\Temp", "scopes": ["cleanup"] }]
        });
        let options = parse_cleanup_exclusions(&value).expect("valid v2 preferences");
        assert_eq!(options.paths, vec!["C:\\Temp".to_string()]);
        assert!(options.names.is_empty());
    }

    #[test]
    fn invalid_preferences_fail_closed() {
        assert!(parse_cleanup_exclusions(&json!({
            "schemaVersion": 1,
            "folders": []
        }))
        .is_err());
        assert!(parse_cleanup_exclusions(&json!({
            "schemaVersion": 3,
            "folders": [{ "path": "C:\\Temp", "scopes": ["unknown"] }],
            "names": []
        }))
        .is_err());
        assert!(parse_cleanup_exclusions(&json!({
            "schemaVersion": 3,
            "folders": [{ "path": "C:\\Temp", "scopes": ["cleanup"] }],
            "names": [{ "name": "bad/name", "kind": "file", "scopes": ["cleanup"] }]
        }))
        .is_err());
        let too_many = (0..51)
            .map(|index| json!({ "path": format!("C:\\Temp{index}"), "scopes": ["cleanup"] }))
            .collect::<Vec<_>>();
        assert!(parse_cleanup_exclusions(&json!({
            "schemaVersion": 3,
            "folders": too_many,
            "names": []
        }))
        .is_err());
    }
}
