//! Host adapter for one-click boost through the privileged Windows service.
//!
//! The shared Core path remains the fallback when the service is unavailable or
//! does not advertise the Boost capability. Once a service task is accepted it
//! is never duplicated locally, even if polling or result collection fails.

use kmastermgr_core::{BoostOptions, BoostOutcome};

pub(crate) fn run(options: &BoostOptions) -> Option<BoostOutcome> {
    #[cfg(windows)]
    {
        imp::run(options)
    }
    #[cfg(not(windows))]
    {
        let _ = options;
        None
    }
}

#[cfg(windows)]
mod imp {
    use std::time::{Duration, Instant};

    use kmastermgr_core::{
        system_resources::release::{MemoryReleaseResult, MemoryReleaseStatus},
        BoostOutcomeStatus, BoostStepKind, BoostStepResult, BoostStepStatus,
    };
    use kmastermgr_privileged::windows::client;
    use kmastermgr_privileged_protocol::{
        BoostTaskStatus, CapabilityRequest, ProtocolErrorCode, Reply, TaskResult, TaskState,
    };

    use super::*;

    const BOOST_TASK_TIMEOUT: Duration = Duration::from_secs(40);
    const BOOST_POLL_INTERVAL: Duration = Duration::from_millis(120);
    const MAX_POLL_IPC_ERRORS: u32 = 3;

    enum WaitResult {
        Result(TaskResult),
        Failed(TaskState),
        Busy,
        Unavailable,
    }

    enum PreviewResult {
        Candidates(Vec<u32>),
        Busy,
        Unavailable,
    }

    pub(super) fn run(options: &BoostOptions) -> Option<BoostOutcome> {
        let selected_pids = if options.process_cleanup {
            match preview_processes() {
                PreviewResult::Candidates(pids) if pids.is_empty() => {
                    // Preserve the local path's truthful skipped/failed result when
                    // the service has no eligible process to clean.
                    log::info!("boost_privileged_preview_empty fallback=local");
                    return None;
                }
                PreviewResult::Candidates(pids) => pids,
                PreviewResult::Busy => return Some(busy_outcome()),
                PreviewResult::Unavailable => {
                    log::warn!("boost_privileged_preview_unavailable fallback=local");
                    return None;
                }
            }
        } else {
            Vec::new()
        };

        let mut request = CapabilityRequest::boost(options.memory_release, options.process_cleanup);
        if let Some(boost) = request.boost.as_mut() {
            boost.selected_pids = selected_pids;
        }
        match submit_and_wait(request) {
            WaitResult::Result(TaskResult::Boost {
                status,
                total_observed_reduction_bytes,
                memory_trimmed_processes,
                memory_failed_processes,
                process_matched_count,
                processed_count,
                duration_ms,
                ..
            }) => {
                let outcome = map_boost_result(
                    options,
                    status,
                    total_observed_reduction_bytes,
                    memory_trimmed_processes,
                    memory_failed_processes,
                    process_matched_count,
                    processed_count,
                    duration_ms,
                );
                log::info!(
                    "boost_privileged_finished status={:?} duration_ms={}",
                    outcome.status,
                    outcome.duration_ms
                );
                Some(outcome)
            }
            WaitResult::Result(_) => {
                log::warn!("boost_privileged_unexpected_result");
                Some(failed_outcome(options, BoostStepStatus::Failed))
            }
            WaitResult::Failed(state) => {
                log::warn!("boost_privileged_task_failed state={state:?}");
                let step_status = if state == TaskState::Cancelled {
                    BoostStepStatus::Cancelled
                } else {
                    BoostStepStatus::Failed
                };
                Some(failed_outcome(options, step_status))
            }
            WaitResult::Busy => {
                log::info!("boost_privileged_busy");
                Some(busy_outcome())
            }
            WaitResult::Unavailable => {
                log::warn!("boost_privileged_unavailable fallback=local");
                None
            }
        }
    }

    fn preview_processes() -> PreviewResult {
        let mut request = CapabilityRequest::boost(false, true);
        if let Some(boost) = request.boost.as_mut() {
            boost.preview = true;
        }
        match submit_and_wait(request) {
            WaitResult::Result(TaskResult::BoostPreview { candidates }) => {
                PreviewResult::Candidates(
                    candidates
                        .into_iter()
                        .map(|candidate| candidate.pid)
                        .collect(),
                )
            }
            WaitResult::Busy => PreviewResult::Busy,
            _ => PreviewResult::Unavailable,
        }
    }

    fn submit_and_wait(request: CapabilityRequest) -> WaitResult {
        let response = match client::task_submit(request) {
            Ok(response) => response,
            Err(error) => {
                log::warn!("boost_privileged_submit_failed error={error}");
                return WaitResult::Unavailable;
            }
        };
        let task_id = match response.reply {
            Reply::TaskAccepted { task } => task.task_id,
            Reply::Rejected { error } => {
                log::warn!(
                    "boost_privileged_rejected code={:?} retryable={}",
                    error.code,
                    error.retryable
                );
                return if error.code == ProtocolErrorCode::Busy {
                    WaitResult::Busy
                } else {
                    WaitResult::Unavailable
                };
            }
            _ => {
                log::warn!("boost_privileged_unexpected_submit_reply");
                return WaitResult::Unavailable;
            }
        };
        wait_for_task(&task_id)
    }

    fn wait_for_task(task_id: &str) -> WaitResult {
        let deadline = Instant::now() + BOOST_TASK_TIMEOUT;
        let mut ipc_errors = 0u32;
        loop {
            match client::task_status(task_id, 0) {
                Ok(response) => match response.reply {
                    Reply::TaskStatus { task, .. } => {
                        ipc_errors = 0;
                        if task.summary.state.is_terminal() {
                            return fetch_result(task_id, task.summary.state);
                        }
                    }
                    Reply::Rejected { error } => {
                        log::warn!(
                            "boost_privileged_status_rejected code={:?} retryable={}",
                            error.code,
                            error.retryable
                        );
                        return WaitResult::Failed(TaskState::Failed);
                    }
                    _ => {
                        log::warn!("boost_privileged_unexpected_status_reply");
                        return WaitResult::Failed(TaskState::Failed);
                    }
                },
                Err(error) => {
                    ipc_errors += 1;
                    log::warn!("boost_privileged_status_failed attempt={ipc_errors} error={error}");
                    if ipc_errors >= MAX_POLL_IPC_ERRORS {
                        return WaitResult::Failed(TaskState::Failed);
                    }
                }
            }
            if Instant::now() >= deadline {
                let _ = client::task_cancel(task_id);
                log::warn!("boost_privileged_timeout task_id={task_id}");
                return WaitResult::Failed(TaskState::Failed);
            }
            std::thread::sleep(BOOST_POLL_INTERVAL);
        }
    }

    fn fetch_result(task_id: &str, state: TaskState) -> WaitResult {
        match client::task_result(task_id) {
            Ok(response) => match response.reply {
                Reply::TaskResult { result, .. } => match result {
                    Some(result) => WaitResult::Result(result),
                    None => WaitResult::Failed(state),
                },
                Reply::Rejected { error } => {
                    log::warn!(
                        "boost_privileged_result_rejected code={:?} retryable={}",
                        error.code,
                        error.retryable
                    );
                    WaitResult::Failed(state)
                }
                _ => {
                    log::warn!("boost_privileged_unexpected_result_reply");
                    WaitResult::Failed(state)
                }
            },
            Err(error) => {
                log::warn!("boost_privileged_result_failed error={error}");
                WaitResult::Failed(state)
            }
        }
    }

    fn map_status(status: BoostTaskStatus) -> BoostOutcomeStatus {
        match status {
            BoostTaskStatus::Completed => BoostOutcomeStatus::Completed,
            BoostTaskStatus::Partial => BoostOutcomeStatus::Partial,
            BoostTaskStatus::Failed => BoostOutcomeStatus::Failed,
            BoostTaskStatus::Busy => BoostOutcomeStatus::Busy,
            BoostTaskStatus::Unsupported => BoostOutcomeStatus::Unsupported,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_boost_result(
        options: &BoostOptions,
        status: BoostTaskStatus,
        total_observed_reduction_bytes: Option<u64>,
        memory_trimmed_processes: u32,
        memory_failed_processes: u32,
        process_matched_count: u32,
        processed_count: u32,
        duration_ms: u64,
    ) -> BoostOutcome {
        let outcome_status = map_status(status);
        let mut steps = Vec::new();
        let mut memory_step_status = None;
        if options.memory_release {
            let step_status = match outcome_status {
                BoostOutcomeStatus::Unsupported => BoostStepStatus::Unsupported,
                BoostOutcomeStatus::Busy => BoostStepStatus::Skipped,
                BoostOutcomeStatus::Completed => BoostStepStatus::Completed,
                BoostOutcomeStatus::Partial => {
                    if memory_trimmed_processes > 0 || memory_failed_processes == 0 {
                        BoostStepStatus::Completed
                    } else {
                        BoostStepStatus::Failed
                    }
                }
                BoostOutcomeStatus::Failed => {
                    if memory_trimmed_processes > 0 {
                        BoostStepStatus::Completed
                    } else {
                        BoostStepStatus::Failed
                    }
                }
            };
            memory_step_status = Some(step_status);
            steps.push(BoostStepResult {
                id: "memory_release".to_string(),
                kind: BoostStepKind::MemoryRelease,
                status: step_status,
                observed_reduction_bytes: total_observed_reduction_bytes,
                processed_count: None,
                duration_ms,
            });
        }
        if options.process_cleanup {
            let step_status = match outcome_status {
                BoostOutcomeStatus::Unsupported => BoostStepStatus::Unsupported,
                BoostOutcomeStatus::Busy => BoostStepStatus::Skipped,
                _ if processed_count > 0 => BoostStepStatus::Completed,
                _ if process_matched_count == 0 => BoostStepStatus::Skipped,
                _ => BoostStepStatus::Failed,
            };
            steps.push(BoostStepResult {
                id: "process_cleanup".to_string(),
                kind: BoostStepKind::ProcessCleanup,
                status: step_status,
                observed_reduction_bytes: None,
                processed_count: Some(processed_count),
                duration_ms: 0,
            });
        }
        let memory = memory_step_status.map(|status| MemoryReleaseResult {
            schema_version: 1,
            status: match status {
                BoostStepStatus::Completed => MemoryReleaseStatus::Completed,
                BoostStepStatus::Unsupported => MemoryReleaseStatus::Unsupported,
                _ => MemoryReleaseStatus::Failed,
            },
            observed_reduction_bytes: total_observed_reduction_bytes,
        });
        BoostOutcome {
            schema_version: 1,
            status: outcome_status,
            steps,
            total_observed_reduction_bytes,
            memory,
            duration_ms,
        }
    }

    fn failed_outcome(options: &BoostOptions, status: BoostStepStatus) -> BoostOutcome {
        let mut steps = Vec::new();
        if options.memory_release {
            steps.push(BoostStepResult {
                id: "memory_release".to_string(),
                kind: BoostStepKind::MemoryRelease,
                status,
                observed_reduction_bytes: None,
                processed_count: None,
                duration_ms: 0,
            });
        }
        if options.process_cleanup {
            steps.push(BoostStepResult {
                id: "process_cleanup".to_string(),
                kind: BoostStepKind::ProcessCleanup,
                status,
                observed_reduction_bytes: None,
                processed_count: Some(0),
                duration_ms: 0,
            });
        }
        BoostOutcome {
            schema_version: 1,
            status: BoostOutcomeStatus::Failed,
            steps,
            total_observed_reduction_bytes: None,
            memory: None,
            duration_ms: 0,
        }
    }

    fn busy_outcome() -> BoostOutcome {
        BoostOutcome {
            schema_version: 1,
            status: BoostOutcomeStatus::Busy,
            steps: Vec::new(),
            total_observed_reduction_bytes: None,
            memory: None,
            duration_ms: 0,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn maps_service_memory_result_to_outcome_and_monitor_contract() {
            let outcome = map_boost_result(
                &BoostOptions::default(),
                BoostTaskStatus::Completed,
                Some(1024),
                3,
                0,
                0,
                0,
                420,
            );
            assert_eq!(outcome.status, BoostOutcomeStatus::Completed);
            assert_eq!(outcome.total_observed_reduction_bytes, Some(1024));
            assert_eq!(outcome.duration_ms, 420);
            assert_eq!(outcome.steps.len(), 1);
            assert_eq!(outcome.steps[0].kind, BoostStepKind::MemoryRelease);
            assert_eq!(outcome.steps[0].status, BoostStepStatus::Completed);
            assert_eq!(
                outcome.memory.as_ref().map(|memory| memory.status),
                Some(MemoryReleaseStatus::Completed)
            );
        }

        #[test]
        fn maps_preview_failure_to_failed_outcome_without_claiming_savings() {
            let outcome = failed_outcome(&BoostOptions::default(), BoostStepStatus::Failed);
            assert_eq!(outcome.status, BoostOutcomeStatus::Failed);
            assert_eq!(outcome.total_observed_reduction_bytes, None);
            assert!(outcome.memory.is_none());
            assert_eq!(outcome.steps.len(), 1);
        }
    }
}
