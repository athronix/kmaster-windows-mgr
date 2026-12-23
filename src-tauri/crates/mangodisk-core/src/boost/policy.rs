use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

use super::thresholds::level_for;

const POLICY_SOURCE: &str = include_str!("../../rules/boost/policy.toml");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct BoostThresholds {
    pub cpu_yellow: f64,
    pub cpu_red: f64,
    pub memory_yellow: f64,
    pub memory_red: f64,
    pub disk_yellow: f64,
    pub disk_red: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct MemoryReclaimPolicy {
    pub whitelist: Vec<String>,
    pub kernel_excluded: Vec<String>,
    pub min_working_set_mb: u64,
    pub max_processes: usize,
    pub timeout_seconds: u64,
    pub skip_foreground: bool,
}

impl MemoryReclaimPolicy {
    pub fn excluded_names(&self) -> Vec<String> {
        let mut names = self.whitelist.clone();
        names.extend(self.kernel_excluded.iter().cloned());
        names
    }

    pub fn min_working_set_bytes(&self) -> u64 {
        self.min_working_set_mb.saturating_mul(1024 * 1024)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct ProcessCleanupPolicy {
    pub never_kill: Vec<String>,
    pub min_working_set_mb: u64,
    pub max_processes: usize,
    pub timeout_seconds: u64,
    pub skip_foreground: bool,
}

impl ProcessCleanupPolicy {
    pub fn min_working_set_bytes(&self) -> u64 {
        self.min_working_set_mb.saturating_mul(1024 * 1024)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct BoostPolicy {
    pub schema_version: u32,
    pub thresholds: BoostThresholds,
    pub memory: MemoryReclaimPolicy,
    pub process_cleanup: ProcessCleanupPolicy,
}

impl BoostPolicy {
    pub fn parse(source: &str) -> Result<Self, String> {
        let policy: BoostPolicy = toml::from_str(source)
            .map_err(|error| format!("invalid boost policy TOML: {error}"))?;
        policy.validate()?;
        Ok(policy)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported boost policy schema version {}",
                self.schema_version
            ));
        }
        validate_threshold("cpu", self.thresholds.cpu_yellow, self.thresholds.cpu_red)?;
        validate_threshold(
            "memory",
            self.thresholds.memory_yellow,
            self.thresholds.memory_red,
        )?;
        validate_threshold(
            "disk",
            self.thresholds.disk_yellow,
            self.thresholds.disk_red,
        )?;
        validate_name_list("memory.whitelist", &self.memory.whitelist, false)?;
        validate_name_list("memory.kernel_excluded", &self.memory.kernel_excluded, true)?;
        validate_bounds(
            "memory.min_working_set_mb",
            self.memory.min_working_set_mb,
            0,
            1024,
        )?;
        validate_bounds(
            "memory.max_processes",
            self.memory.max_processes as u64,
            1,
            1024,
        )?;
        validate_bounds("memory.timeout_seconds", self.memory.timeout_seconds, 1, 60)?;

        validate_name_list(
            "process_cleanup.never_kill",
            &self.process_cleanup.never_kill,
            true,
        )?;
        validate_bounds(
            "process_cleanup.min_working_set_mb",
            self.process_cleanup.min_working_set_mb,
            1,
            1024,
        )?;
        validate_bounds(
            "process_cleanup.max_processes",
            self.process_cleanup.max_processes as u64,
            1,
            1024,
        )?;
        validate_bounds(
            "process_cleanup.timeout_seconds",
            self.process_cleanup.timeout_seconds,
            1,
            60,
        )?;

        for required in ["lsass.exe", "svchost.exe", "explorer.exe", "winlogon.exe"] {
            if !self
                .process_cleanup
                .never_kill
                .iter()
                .any(|name| name == required)
            {
                return Err(format!(
                    "process_cleanup.never_kill must include protected process {required}"
                ));
            }
        }
        for required in &self.memory.kernel_excluded {
            if !self
                .process_cleanup
                .never_kill
                .iter()
                .any(|name| name == required)
            {
                return Err(format!(
                    "process_cleanup.never_kill must include kernel process {required}"
                ));
            }
        }
        Ok(())
    }

    pub fn cpu_level(&self, percent: Option<f64>) -> super::thresholds::BoostThresholdLevel {
        level_for(percent, self.thresholds.cpu_yellow, self.thresholds.cpu_red)
    }

    pub fn memory_level(&self, percent: Option<f64>) -> super::thresholds::BoostThresholdLevel {
        level_for(
            percent,
            self.thresholds.memory_yellow,
            self.thresholds.memory_red,
        )
    }

    pub fn disk_level(&self, percent: Option<f64>) -> super::thresholds::BoostThresholdLevel {
        level_for(
            percent,
            self.thresholds.disk_yellow,
            self.thresholds.disk_red,
        )
    }
}

fn validate_threshold(label: &str, yellow: f64, red: f64) -> Result<(), String> {
    if !yellow.is_finite() || !red.is_finite() {
        return Err(format!("threshold {label} must be finite"));
    }
    if yellow < 0.0 || red > 100.0 || yellow >= red {
        return Err(format!(
            "threshold {label} must satisfy 0 <= yellow < red <= 100 (got {yellow}, {red})"
        ));
    }
    Ok(())
}

fn validate_bounds(label: &str, value: u64, min: u64, max: u64) -> Result<(), String> {
    if value < min || value > max {
        return Err(format!(
            "{label} must be between {min} and {max} (got {value})"
        ));
    }
    Ok(())
}

fn validate_name_list(label: &str, names: &[String], required: bool) -> Result<(), String> {
    if required && names.is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    let mut seen = HashSet::new();
    for name in names {
        if name.is_empty()
            || name.len() > 128
            || name != name.trim()
            || *name != name.to_lowercase()
        {
            return Err(format!(
                "{label} contains an invalid process name: '{name}' (must be non-empty lowercase)"
            ));
        }
        if !seen.insert(name.as_str()) {
            return Err(format!("{label} contains duplicate process name '{name}'"));
        }
    }
    Ok(())
}

pub fn policy() -> &'static BoostPolicy {
    static POLICY: OnceLock<BoostPolicy> = OnceLock::new();
    POLICY.get_or_init(BuildPolicy::load)
}

struct BuildPolicy;

impl BuildPolicy {
    fn load() -> BoostPolicy {
        match BoostPolicy::parse(POLICY_SOURCE) {
            Ok(policy) => policy,
            Err(error) => panic!("embedded boost policy must be valid: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_policy_matches_tencent_baseline() {
        let policy = policy();
        assert_eq!(policy.thresholds.cpu_yellow, 70.0);
        assert_eq!(policy.thresholds.cpu_red, 85.0);
        assert_eq!(policy.memory.whitelist.len(), 5);
        assert!(policy.memory.whitelist.contains(&"lsass.exe".to_string()));
        assert!(policy
            .memory
            .excluded_names()
            .contains(&"system".to_string()));
        assert_eq!(policy.memory.min_working_set_mb, 20);
        assert_eq!(policy.memory.max_processes, 200);
        assert!(!policy.memory.skip_foreground);
        assert_eq!(policy.process_cleanup.min_working_set_mb, 100);
        assert_eq!(policy.process_cleanup.max_processes, 40);
        assert!(policy.process_cleanup.skip_foreground);
        assert!(policy
            .process_cleanup
            .never_kill
            .contains(&"winlogon.exe".to_string()));
        assert!(policy
            .process_cleanup
            .never_kill
            .contains(&"memory compression".to_string()));
    }

    #[test]
    fn invalid_thresholds_and_duplicate_names_are_rejected() {
        let source = POLICY_SOURCE.replace("cpu_yellow = 70", "cpu_yellow = 90");
        assert!(BoostPolicy::parse(&source).is_err());

        let source = POLICY_SOURCE.replace("\"lsass.exe\",\n", "\"LSASS.EXE\",\n");
        assert!(BoostPolicy::parse(&source).is_err());

        let source = POLICY_SOURCE.replace("\"lsass.exe\",\n", "");
        assert!(BoostPolicy::parse(&source).is_err());
    }
}
