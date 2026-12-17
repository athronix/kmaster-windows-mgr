//! One-click acceleration orchestration built on existing release and sampling primitives.
pub mod execute;
pub mod models;
pub mod plan;
pub mod policy;
pub mod thresholds;

pub use execute::{last_result, run, run_for};
pub use models::{
    BoostMonitorSnapshot, BoostOptions, BoostOutcome, BoostOutcomeStatus, BoostPlan, BoostStep,
    BoostStepKind, BoostStepResult, BoostStepStatus,
};
pub use plan::build_plan;
pub use policy::{
    policy, BoostPolicy, BoostThresholds, MemoryReclaimPolicy, ProcessCleanupPolicy,
};
pub use thresholds::{level_for, BoostThresholdLevel};
