//! Serializable contract shared by GUI and web adapters.
pub use super::thresholds::BoostThresholdLevel;
use crate::system_resources::release::MemoryReleaseResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BoostStepKind {
    MemoryRelease,
    ProcessCleanup,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostStep {
    pub id: &'static str,
    pub kind: BoostStepKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoostOptions {
    #[serde(default = "default_true")]
    pub memory_release: bool,
    #[serde(default)]
    pub process_cleanup: bool,
}

impl Default for BoostOptions {
    fn default() -> Self {
        Self {
            memory_release: true,
            process_cleanup: false,
        }
    }
}

fn default_true() -> bool {
    true
}

impl BoostOptions {
    pub fn conservative() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostPlan {
    pub schema_version: u32,
    pub supported: bool,
    pub steps: Vec<BoostStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BoostStepStatus {
    Completed,
    Skipped,
    Unsupported,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostStepResult {
    pub id: String,
    pub kind: BoostStepKind,
    pub status: BoostStepStatus,
    pub observed_reduction_bytes: Option<u64>,
    pub processed_count: Option<u32>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BoostOutcomeStatus {
    Completed,
    Partial,
    Failed,
    Busy,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostOutcome {
    pub schema_version: u32,
    pub status: BoostOutcomeStatus,
    pub steps: Vec<BoostStepResult>,
    pub total_observed_reduction_bytes: Option<u64>,
    pub memory: Option<MemoryReleaseResult>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostMonitorSnapshot {
    pub schema_version: u32,
    pub observed_at_ms: u64,
    pub cpu_percent: Option<f64>,
    pub memory_percent: Option<f64>,
    pub memory_total_bytes: Option<u64>,
    pub memory_used_bytes: Option<u64>,
    pub memory_free_bytes: Option<u64>,
    pub system_disk_percent: Option<f64>,
    pub system_disk_total_bytes: Option<u64>,
    pub system_disk_used_bytes: Option<u64>,
    pub system_disk_available_bytes: Option<u64>,
    pub network_received_bytes_per_second: Option<f64>,
    pub network_transmitted_bytes_per_second: Option<f64>,
    pub network_interface_name: Option<String>,
    pub cpu_level: BoostThresholdLevel,
    pub memory_level: BoostThresholdLevel,
    pub system_disk_level: BoostThresholdLevel,
}
