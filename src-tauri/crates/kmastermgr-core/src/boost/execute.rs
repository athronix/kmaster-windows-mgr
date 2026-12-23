//! Serialized execution with observable, bounded step results.
use super::models::{
    BoostOptions, BoostOutcome, BoostOutcomeStatus, BoostStepKind, BoostStepResult, BoostStepStatus,
};
use super::plan::build_plan;
use super::policy::policy;
use crate::system_resources::release::{
    release_memory_with, MemoryReleaseResult, MemoryReleaseStatus,
};
use kmastermgr_platform::{
    system_resources::release::{
        terminate_processes_with, ProcessCleanupOptions, ProcessOwnerTarget, ReleaseOptions,
    },
    PlatformErrorCode,
};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static EXECUTION: Mutex<()> = Mutex::new(());
static LAST_RESULT: OnceLock<Mutex<Option<BoostOutcome>>> = OnceLock::new();

fn last_slot() -> &'static Mutex<Option<BoostOutcome>> {
    LAST_RESULT.get_or_init(|| Mutex::new(None))
}

pub fn last_result() -> Option<BoostOutcome> {
    last_slot().lock().ok().and_then(|value| value.clone())
}

fn record(outcome: &BoostOutcome) {
    if let Ok(mut slot) = last_slot().lock() {
        *slot = Some(outcome.clone());
    }
}

fn memory_release_options(target: Option<&ProcessOwnerTarget>) -> ReleaseOptions {
    let policy = policy();
    ReleaseOptions {
        excluded_names: policy.memory.excluded_names(),
        skip_foreground: policy.memory.skip_foreground,
        min_working_set_bytes: policy.memory.min_working_set_bytes(),
        max_processes: policy.memory.max_processes,
        timeout_seconds: policy.memory.timeout_seconds,
        target: target.cloned(),
        ..Default::default()
    }
}

fn process_cleanup_options(target: Option<&ProcessOwnerTarget>) -> ProcessCleanupOptions {
    let policy = policy();
    ProcessCleanupOptions {
        excluded_names: policy.process_cleanup.never_kill.clone(),
        skip_foreground: policy.process_cleanup.skip_foreground,
        min_working_set_bytes: policy.process_cleanup.min_working_set_bytes(),
        max_processes: policy.process_cleanup.max_processes,
        timeout_seconds: policy.process_cleanup.timeout_seconds,
        target: target.cloned(),
    }
}

/// Run one boost pass for the current process identity.
pub fn run(options: &BoostOptions) -> BoostOutcome {
    run_for(options, None)
}

/// Run one boost pass for an explicit requester identity (used by the
/// privileged service). `None` keeps the current-process-token behavior.
pub fn run_for(options: &BoostOptions, target: Option<&ProcessOwnerTarget>) -> BoostOutcome {
    let plan = build_plan(options);
    if !plan.supported {
        return BoostOutcome {
            schema_version: 1,
            status: BoostOutcomeStatus::Unsupported,
            steps: Vec::new(),
            total_observed_reduction_bytes: None,
            memory: None,
            duration_ms: 0,
        };
    }
    let guard = match EXECUTION.try_lock() {
        Ok(guard) => guard,
        Err(_) => {
            return BoostOutcome {
                schema_version: 1,
                status: BoostOutcomeStatus::Busy,
                steps: Vec::new(),
                total_observed_reduction_bytes: None,
                memory: None,
                duration_ms: 0,
            };
        }
    };
    let started = Instant::now();
    let mut steps = Vec::new();
    let mut memory_result: Option<MemoryReleaseResult> = None;
    // Reserve the guard through the whole pass; `record` runs before it is released.
    let _ = &guard;
    for step in &plan.steps {
        let step_started = Instant::now();
        match step.kind {
            BoostStepKind::MemoryRelease => {
                let result = release_memory_with(&memory_release_options(target));
                let status = match result.status {
                    MemoryReleaseStatus::Completed => BoostStepStatus::Completed,
                    MemoryReleaseStatus::Cancelled => BoostStepStatus::Cancelled,
                    MemoryReleaseStatus::Unsupported => BoostStepStatus::Unsupported,
                    MemoryReleaseStatus::Failed => BoostStepStatus::Failed,
                    MemoryReleaseStatus::Busy => BoostStepStatus::Skipped,
                };
                steps.push(BoostStepResult {
                    id: step.id.to_string(),
                    kind: step.kind,
                    status,
                    observed_reduction_bytes: result.observed_reduction_bytes,
                    processed_count: None,
                    duration_ms: step_started.elapsed().as_millis() as u64,
                });
                memory_result = Some(result);
            }
            BoostStepKind::ProcessCleanup => {
                // This step is only planned when the caller explicitly opted in.
                let (status, processed_count) = match terminate_processes_with(
                    &process_cleanup_options(target),
                ) {
                    Ok(summary) => {
                        log::info!(
                            "boost_process_cleanup_step matched={} terminated={} failed={} skipped={}",
                            summary.matched,
                            summary.terminated,
                            summary.failed,
                            summary.skipped
                        );
                        let status = if summary.terminated > 0 {
                            BoostStepStatus::Completed
                        } else if summary.matched == 0 {
                            BoostStepStatus::Skipped
                        } else {
                            BoostStepStatus::Failed
                        };
                        (status, Some(summary.terminated))
                    }
                    Err(error) => {
                        let code = error.code();
                        log::warn!("boost_process_cleanup_step_failed code={code:?}");
                        let status = if code == PlatformErrorCode::Unsupported {
                            BoostStepStatus::Unsupported
                        } else {
                            BoostStepStatus::Failed
                        };
                        (status, None)
                    }
                };
                steps.push(BoostStepResult {
                    id: step.id.to_string(),
                    kind: step.kind,
                    status,
                    observed_reduction_bytes: None,
                    processed_count,
                    duration_ms: step_started.elapsed().as_millis() as u64,
                });
            }
        }
    }
    let status = aggregate(&steps);
    let total = if steps
        .iter()
        .any(|step| step.observed_reduction_bytes.is_some())
    {
        Some(
            steps
                .iter()
                .filter_map(|step| step.observed_reduction_bytes)
                .sum(),
        )
    } else {
        None
    };
    let outcome = BoostOutcome {
        schema_version: 1,
        status,
        steps,
        total_observed_reduction_bytes: total,
        memory: memory_result,
        duration_ms: started.elapsed().as_millis() as u64,
    };
    record(&outcome);
    log::info!(
        "boost_finished status={:?} steps={} duration_ms={} observed_reduction_bytes={:?}",
        outcome.status,
        outcome.steps.len(),
        outcome.duration_ms,
        outcome.total_observed_reduction_bytes
    );
    outcome
}

fn aggregate(steps: &[BoostStepResult]) -> BoostOutcomeStatus {
    if steps.is_empty() {
        return BoostOutcomeStatus::Unsupported;
    }
    let completed = steps
        .iter()
        .filter(|step| step.status == BoostStepStatus::Completed)
        .count();
    if completed == steps.len() {
        BoostOutcomeStatus::Completed
    } else if completed > 0 {
        BoostOutcomeStatus::Partial
    } else if steps
        .iter()
        .all(|step| step.status == BoostStepStatus::Unsupported)
    {
        BoostOutcomeStatus::Unsupported
    } else {
        BoostOutcomeStatus::Failed
    }
}

/// Exposed for tests; production callers use `run`.
#[cfg(test)]
pub(crate) fn try_lock_available() -> bool {
    EXECUTION.try_lock().is_ok()
}

#[cfg(test)]
mod tests {
    use super::super::models::BoostStepKind;
    use super::*;

    #[test]
    fn aggregates_partial_and_failed_results() {
        let step = |status| BoostStepResult {
            id: "s".into(),
            kind: BoostStepKind::MemoryRelease,
            status,
            observed_reduction_bytes: None,
            processed_count: None,
            duration_ms: 0,
        };
        assert_eq!(
            aggregate(&[step(BoostStepStatus::Completed)]),
            BoostOutcomeStatus::Completed
        );
        assert_eq!(
            aggregate(&[
                step(BoostStepStatus::Completed),
                step(BoostStepStatus::Failed)
            ]),
            BoostOutcomeStatus::Partial
        );
        assert_eq!(
            aggregate(&[step(BoostStepStatus::Unsupported)]),
            BoostOutcomeStatus::Unsupported
        );
        assert_eq!(
            aggregate(&[step(BoostStepStatus::Failed)]),
            BoostOutcomeStatus::Failed
        );
        assert_eq!(aggregate(&[]), BoostOutcomeStatus::Unsupported);
    }

    #[test]
    fn busy_guard_is_released_between_runs() {
        assert!(try_lock_available());
        let empty = BoostOptions {
            memory_release: false,
            process_cleanup: false,
        };
        assert_eq!(run(&empty).status, BoostOutcomeStatus::Unsupported);
        assert!(try_lock_available());
    }

    #[test]
    fn memory_options_follow_embedded_policy() {
        let options = memory_release_options(None);
        assert!(options.excluded_names.contains(&"lsass.exe".to_string()));
        assert!(options.excluded_names.contains(&"system".to_string()));
        assert_eq!(options.min_working_set_bytes, 20 * 1024 * 1024);
        assert_eq!(options.max_processes, 200);
        assert_eq!(options.timeout_seconds, 10);
        assert!(!options.skip_foreground);
        assert!(options.target.is_none());
    }

    #[test]
    fn process_cleanup_options_protect_critical_processes() {
        let options = process_cleanup_options(None);
        assert!(options.excluded_names.contains(&"winlogon.exe".to_string()));
        assert_eq!(options.min_working_set_bytes, 100 * 1024 * 1024);
        assert_eq!(options.max_processes, 40);
        assert!(options.skip_foreground);
    }

    #[test]
    fn explicit_target_identity_is_forwarded_to_process_operations() {
        let target = ProcessOwnerTarget {
            user_sid: "S-1-5-21-1000".into(),
            session_id: 2,
        };
        let memory = memory_release_options(Some(&target));
        let cleanup = process_cleanup_options(Some(&target));
        assert_eq!(memory.target, Some(target.clone()));
        assert_eq!(cleanup.target, Some(target));
    }
}
