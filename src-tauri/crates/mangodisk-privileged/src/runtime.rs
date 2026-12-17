//! Bounded privileged task framework. Capabilities are registered explicitly and
//! execute through typed requests; tests use in-memory fake handlers only.
use mangodisk_privileged_protocol::{
    BoostTaskStatus, Capability, CapabilityRequest, OptimizationTaskStatus, ProtocolError,
    ProtocolErrorCode, TaskEvent,
    TaskResult, TaskSnapshot, TaskState, TaskSummary, MAX_EVENTS_PER_PAGE, MAX_EVENTS_PER_TASK,
    MAX_MESSAGE_LEN, MAX_TASKS, MAX_TASK_PAGE,
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Authenticated interactive client identity derived by the service from the
/// named pipe peer process token. Never accepted from the request payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequesterIdentity {
    pub user_sid: String,
    pub session_id: u32,
}

pub trait CapabilityHandler: Send + Sync {
    fn execute(
        &self,
        request: &CapabilityRequest,
        context: &TaskContext,
    ) -> Result<TaskResult, ProtocolError>;
}

#[derive(Clone)]
struct RegisteredCapability {
    group: &'static str,
    handler: Arc<dyn CapabilityHandler>,
}

struct TaskRecord {
    summary: TaskSummary,
    owner_sid: String,
    cancel_requested: bool,
    cancel: Arc<AtomicBool>,
    events: VecDeque<TaskEvent>,
    result: Option<TaskResult>,
    error: Option<ProtocolError>,
}

impl TaskRecord {
    fn snapshot(&self) -> TaskSnapshot {
        TaskSnapshot {
            summary: self.summary.clone(),
            cancel_requested: self.cancel_requested,
        }
    }
    fn push_event(&mut self, stage: &str, progress: Option<u8>, message: Option<String>, at: u64) {
        let seq = self.summary.event_seq.saturating_add(1).max(1);
        self.summary.event_seq = seq;
        let stage: String = stage.chars().take(64).collect();
        let message = message.map(truncate_message);
        self.events.push_back(TaskEvent {
            seq,
            at_ms: at,
            stage,
            progress: progress.map(|value| value.min(100)),
            message,
        });
        while self.events.len() > MAX_EVENTS_PER_TASK {
            self.events.pop_front();
        }
        self.summary.progress = progress.map(|value| value.min(100));
    }
}

fn truncate_message(value: String) -> String {
    if value.len() <= MAX_MESSAGE_LEN {
        return value;
    }
    let mut end = MAX_MESSAGE_LEN;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_string()
}

struct ManagerState {
    handlers: BTreeMap<Capability, RegisteredCapability>,
    tasks: VecDeque<TaskRecord>,
    next_id: u64,
}

struct ManagerShared {
    state: Mutex<ManagerState>,
    finished: Condvar,
}

#[derive(Clone)]
pub struct TaskManager {
    shared: Arc<ManagerShared>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(ManagerShared {
                state: Mutex::new(ManagerState {
                    handlers: BTreeMap::new(),
                    tasks: VecDeque::new(),
                    next_id: 0,
                }),
                finished: Condvar::new(),
            }),
        }
    }

    pub fn register_capability(
        &self,
        capability: Capability,
        group: &'static str,
        handler: Arc<dyn CapabilityHandler>,
    ) -> Result<(), ProtocolError> {
        if group.trim().is_empty() || group.len() > 64 {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "invalid capability concurrency group",
                false,
            ));
        }
        let mut state = self.shared.state.lock().expect("task state mutex poisoned");
        if state.handlers.contains_key(&capability) {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidState,
                "capability is already registered",
                false,
            ));
        }
        state.handlers.insert(
            capability,
            RegisteredCapability {
                group,
                handler,
            },
        );
        Ok(())
    }

    pub fn registered_capabilities(&self) -> Vec<Capability> {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        state.handlers.keys().copied().collect()
    }

    pub fn is_registered(&self, capability: Capability) -> bool {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        state.handlers.contains_key(&capability)
    }

    pub fn submit_for(
        &self,
        request: CapabilityRequest,
        at_ms: u64,
        requester: RequesterIdentity,
    ) -> Result<TaskSummary, ProtocolError> {
        request.validate().map_err(|error| {
            ProtocolError::new(ProtocolErrorCode::InvalidRequest, error.to_string(), false)
        })?;
        let (task_id, summary, handler, cancel) = {
            let mut state = self.shared.state.lock().expect("task state mutex poisoned");
            let Some(registered) = state.handlers.get(&request.capability).cloned() else {
                return Err(ProtocolError::new(
                    ProtocolErrorCode::Unsupported,
                    "capability is not registered",
                    false,
                ));
            };
            if state.tasks.len() >= MAX_TASKS {
                if let Some(position) = state
                    .tasks
                    .iter()
                    .position(|record| record.summary.state.is_terminal())
                {
                    state.tasks.remove(position);
                } else {
                    return Err(ProtocolError::new(
                        ProtocolErrorCode::Busy,
                        "task cache is full of active tasks",
                        true,
                    ));
                }
            }
            if state.tasks.iter().any(|record| {
                !record.summary.state.is_terminal()
                    && record.summary.capability == request.capability
                    && registered.group == group_for(&state.handlers, record.summary.capability)
            }) {
                return Err(ProtocolError::new(
                    ProtocolErrorCode::Busy,
                    "capability concurrency group is busy",
                    true,
                ));
            }
            state.next_id += 1;
            let task_id = format!("task-{}", state.next_id);
            let summary = TaskSummary {
                task_id: task_id.clone(),
                capability: request.capability,
                state: TaskState::Queued,
                progress: None,
                created_at_ms: at_ms,
                started_at_ms: None,
                finished_at_ms: None,
                event_seq: 0,
            };
            let cancel = Arc::new(AtomicBool::new(false));
            state.tasks.push_back(TaskRecord {
                summary: summary.clone(),
                owner_sid: requester.user_sid.clone(),
                cancel_requested: false,
                cancel: cancel.clone(),
                events: VecDeque::new(),
                result: None,
                error: None,
            });
            (task_id, summary, registered.handler, cancel)
        };
        let shared = self.shared.clone();
        let worker_id = task_id.clone();
        let spawn = std::thread::Builder::new()
            .name(format!("kmaster-{worker_id}"))
            .spawn(move || {
                run_worker(
                    shared, worker_id, handler, request, cancel, requester, at_ms,
                );
            });
        if let Err(error) = spawn {
            let message = format!("task worker failed to start: {error}");
            let mut state = self.shared.state.lock().expect("task state mutex poisoned");
            if let Some(record) = state
                .tasks
                .iter_mut()
                .find(|record| record.summary.task_id == task_id)
            {
                record.summary.state = TaskState::Failed;
                record.summary.finished_at_ms = Some(at_ms);
                record.push_event("failed", None, Some(message.clone()), at_ms);
                record.error = Some(ProtocolError::new(
                    ProtocolErrorCode::Internal,
                    message,
                    true,
                ));
            }
            self.shared.finished.notify_all();
            return Err(ProtocolError::new(
                ProtocolErrorCode::Internal,
                "task worker failed to start",
                true,
            ));
        }
        Ok(summary)
    }

    pub fn list_tasks_for(
        &self,
        offset: u32,
        limit: u32,
        requester: &RequesterIdentity,
    ) -> (Vec<TaskSummary>, u32) {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        let owned: Vec<&TaskRecord> = state
            .tasks
            .iter()
            .filter(|record| record.owner_sid.eq_ignore_ascii_case(&requester.user_sid))
            .collect();
        let total = owned.len() as u32;
        let tasks = owned
            .into_iter()
            .rev()
            .skip(offset as usize)
            .take(limit.min(MAX_TASK_PAGE) as usize)
            .map(|record| record.summary.clone())
            .collect();
        (tasks, total)
    }

    pub fn task_status_for(
        &self,
        task_id: &str,
        since_seq: u32,
        requester: &RequesterIdentity,
    ) -> Result<(TaskSnapshot, Vec<TaskEvent>), ProtocolError> {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        let record = find_owned_task(&state, task_id, requester)?;
        let events = record
            .events
            .iter()
            .filter(|event| event.seq > since_seq)
            .take(MAX_EVENTS_PER_PAGE as usize)
            .cloned()
            .collect();
        Ok((record.snapshot(), events))
    }

    pub fn task_result_for(
        &self,
        task_id: &str,
        requester: &RequesterIdentity,
    ) -> Result<(TaskSnapshot, Option<TaskResult>), ProtocolError> {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        let record = find_owned_task(&state, task_id, requester)?;
        Ok((record.snapshot(), record.result.clone()))
    }

    pub fn task_error_for(
        &self,
        task_id: &str,
        requester: &RequesterIdentity,
    ) -> Result<Option<ProtocolError>, ProtocolError> {
        let state = self.shared.state.lock().expect("task state mutex poisoned");
        Ok(find_owned_task(&state, task_id, requester)?.error.clone())
    }

    pub fn cancel_for(
        &self,
        task_id: &str,
        at_ms: u64,
        requester: &RequesterIdentity,
    ) -> Result<TaskSnapshot, ProtocolError> {
        let mut state = self.shared.state.lock().expect("task state mutex poisoned");
        let record = state
            .tasks
            .iter_mut()
            .find(|record| {
                record.summary.task_id == task_id
                    && record.owner_sid.eq_ignore_ascii_case(&requester.user_sid)
            })
            .ok_or_else(not_found)?;
        if record.summary.state.is_terminal() || record.cancel_requested {
            return Ok(record.snapshot());
        }
        record.cancel_requested = true;
        record.cancel.store(true, Ordering::Release);
        record.push_event("cancelRequested", record.summary.progress, None, at_ms);
        Ok(record.snapshot())
    }

    pub fn wait_for_terminal(&self, task_id: &str, timeout: Duration) -> Option<TaskSnapshot> {
        let deadline = std::time::Instant::now() + timeout;
        let mut state = self.shared.state.lock().expect("task state mutex poisoned");
        loop {
            let record = state
                .tasks
                .iter()
                .find(|record| record.summary.task_id == task_id)?;
            if record.summary.state.is_terminal() {
                return Some(record.snapshot());
            }
            let remaining = deadline.checked_duration_since(std::time::Instant::now())?;
            let (next, wait) = self
                .shared
                .finished
                .wait_timeout(state, remaining)
                .expect("task state mutex poisoned");
            state = next;
            if wait.timed_out() {
                return state
                    .tasks
                    .iter()
                    .find(|record| record.summary.task_id == task_id)
                    .filter(|record| record.summary.state.is_terminal())
                    .map(TaskRecord::snapshot);
            }
        }
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

fn group_for<'a>(
    handlers: &'a BTreeMap<Capability, RegisteredCapability>,
    capability: Capability,
) -> &'a str {
    handlers
        .get(&capability)
        .map(|entry| entry.group)
        .unwrap_or("")
}

fn find_owned_task<'a>(
    state: &'a ManagerState,
    task_id: &str,
    requester: &RequesterIdentity,
) -> Result<&'a TaskRecord, ProtocolError> {
    state
        .tasks
        .iter()
        .find(|record| {
            record.summary.task_id == task_id
                && record.owner_sid.eq_ignore_ascii_case(&requester.user_sid)
        })
        .ok_or_else(not_found)
}

fn not_found() -> ProtocolError {
    ProtocolError::new(ProtocolErrorCode::TaskNotFound, "task was not found", false)
}

fn run_worker(
    shared: Arc<ManagerShared>,
    task_id: String,
    handler: Arc<dyn CapabilityHandler>,
    request: CapabilityRequest,
    cancel: Arc<AtomicBool>,
    requester: RequesterIdentity,
    at_ms: u64,
) {
    let started = now_ms().max(at_ms);
    {
        let mut state = shared.state.lock().expect("task state mutex poisoned");
        if let Some(record) = state
            .tasks
            .iter_mut()
            .find(|record| record.summary.task_id == task_id)
        {
            record.summary.state = TaskState::Running;
            record.summary.started_at_ms = Some(started);
            record.push_event("running", Some(0), None, started);
        }
    }
    let context = TaskContext {
        shared: shared.clone(),
        task_id: task_id.clone(),
        cancel: cancel.clone(),
        requester,
    };
    let execution = handler.execute(&request, &context);
    let finished = now_ms().max(started);
    let mut state = shared.state.lock().expect("task state mutex poisoned");
    if let Some(record) = state
        .tasks
        .iter_mut()
        .find(|record| record.summary.task_id == task_id)
    {
        let was_cancelled = record.cancel_requested || cancel.load(Ordering::Acquire);
        match execution {
            Ok(result) if !was_cancelled => {
                let state = result_state(&result);
                record.summary.state = state;
                record.summary.progress = Some(100);
                record.summary.finished_at_ms = Some(finished);
                record.result = Some(result);
                record.error = None;
                let stage = match state {
                    TaskState::Partial => "partial",
                    TaskState::Failed => "failed",
                    _ => "completed",
                };
                record.push_event(stage, Some(100), None, finished);
            }
            Ok(_) => {
                record.summary.state = TaskState::Cancelled;
                record.summary.finished_at_ms = Some(finished);
                record.error = Some(ProtocolError::new(
                    ProtocolErrorCode::Cancelled,
                    "task was cancelled",
                    false,
                ));
                record.push_event("cancelled", record.summary.progress, None, finished);
            }
            Err(error) if was_cancelled || error.code == ProtocolErrorCode::Cancelled => {
                record.summary.state = TaskState::Cancelled;
                record.summary.finished_at_ms = Some(finished);
                record.error = Some(if error.code == ProtocolErrorCode::Cancelled {
                    error
                } else {
                    ProtocolError::new(ProtocolErrorCode::Cancelled, "task was cancelled", false)
                });
                record.push_event("cancelled", record.summary.progress, None, finished);
            }
            Err(error) => {
                record.summary.state = TaskState::Failed;
                record.summary.finished_at_ms = Some(finished);
                record.error = Some(error.clone());
                record.result = None;
                record.push_event(
                    "failed",
                    record.summary.progress,
                    Some(error.message),
                    finished,
                );
            }
        }
    }
    shared.finished.notify_all();
}

fn result_state(result: &TaskResult) -> TaskState {
    match result {
        TaskResult::CpuTemperature { status, .. } => {
            if *status == mangodisk_privileged_protocol::CapabilityStatus::Ready {
                TaskState::Completed
            } else {
                TaskState::Failed
            }
        }
        TaskResult::Boost { status, .. } => match status {
            BoostTaskStatus::Completed => TaskState::Completed,
            BoostTaskStatus::Partial => TaskState::Partial,
            BoostTaskStatus::Failed | BoostTaskStatus::Busy | BoostTaskStatus::Unsupported => {
                TaskState::Failed
            }
        },
        TaskResult::BoostPreview { .. } => TaskState::Completed,
        TaskResult::Optimization { status, .. } => match status {
            OptimizationTaskStatus::Completed => TaskState::Completed,
            OptimizationTaskStatus::Partial => TaskState::Partial,
            OptimizationTaskStatus::Failed
            | OptimizationTaskStatus::Busy
            | OptimizationTaskStatus::Unsupported => TaskState::Failed,
        },
        TaskResult::Operation { .. } => TaskState::Completed,
    }
}

pub struct TaskContext {
    shared: Arc<ManagerShared>,
    task_id: String,
    cancel: Arc<AtomicBool>,
    requester: RequesterIdentity,
}

impl TaskContext {
    pub fn task_id(&self) -> &str {
        &self.task_id
    }
    pub fn requester(&self) -> &RequesterIdentity {
        &self.requester
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
    pub fn stage(&self, stage: &str, progress: Option<u8>) {
        self.stage_message(stage, progress, None);
    }
    pub fn stage_message(&self, stage: &str, progress: Option<u8>, message: Option<String>) {
        let at = now_ms();
        let mut state = self.shared.state.lock().expect("task state mutex poisoned");
        if let Some(record) = state
            .tasks
            .iter_mut()
            .find(|record| record.summary.task_id == self.task_id)
        {
            if !record.summary.state.is_terminal() {
                record.push_event(stage, progress, message, at);
            }
        }
    }
}

#[cfg(test)]
impl TaskManager {
    fn test_requester() -> RequesterIdentity {
        RequesterIdentity {
            user_sid: "S-1-5-18".into(),
            session_id: 0,
        }
    }
    pub fn submit(
        &self,
        request: CapabilityRequest,
        at_ms: u64,
    ) -> Result<TaskSummary, ProtocolError> {
        self.submit_for(request, at_ms, Self::test_requester())
    }
    pub fn list_tasks(&self, offset: u32, limit: u32) -> (Vec<TaskSummary>, u32) {
        self.list_tasks_for(offset, limit, &Self::test_requester())
    }
    pub fn task_status(
        &self,
        task_id: &str,
        since_seq: u32,
    ) -> Result<(TaskSnapshot, Vec<TaskEvent>), ProtocolError> {
        self.task_status_for(task_id, since_seq, &Self::test_requester())
    }
    pub fn task_result(
        &self,
        task_id: &str,
    ) -> Result<(TaskSnapshot, Option<TaskResult>), ProtocolError> {
        self.task_result_for(task_id, &Self::test_requester())
    }
    pub fn task_error(&self, task_id: &str) -> Result<Option<ProtocolError>, ProtocolError> {
        self.task_error_for(task_id, &Self::test_requester())
    }
    pub fn cancel(&self, task_id: &str, at_ms: u64) -> Result<TaskSnapshot, ProtocolError> {
        self.cancel_for(task_id, at_ms, &Self::test_requester())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mangodisk_privileged_protocol::CapabilityStatus;
    use std::{sync::Barrier, thread};

    struct SuccessHandler {
        stages: u32,
        barrier: Option<(Arc<Barrier>, Arc<Barrier>)>,
    }
    impl CapabilityHandler for SuccessHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            if let Some((reached, release)) = &self.barrier {
                context.stage("waiting", Some(10));
                reached.wait();
                release.wait();
            }
            for index in 0..self.stages {
                context.stage("working", Some((index % 100) as u8));
            }
            Ok(TaskResult::Operation {
                affected_count: 3,
                freed_bytes: Some(4096),
                message: Some("fake done".into()),
            })
        }
    }
    struct PartialHandler;
    impl CapabilityHandler for PartialHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            _context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            Ok(TaskResult::Boost {
                status: BoostTaskStatus::Partial,
                before_memory_load_percent: Some(70),
                after_memory_load_percent: Some(62),
                before_available_bytes: Some(1000),
                after_available_bytes: Some(1400),
                total_observed_reduction_bytes: Some(400),
                memory_trimmed_processes: 2,
                memory_failed_processes: 1,
                process_matched_count: 3,
                processed_count: 1,
                duration_ms: 25,
                verified: true,
                message: None,
            })
        }
    }
    struct FailureHandler;
    impl CapabilityHandler for FailureHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            _context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            Err(ProtocolError::new(
                ProtocolErrorCode::Internal,
                "fake failure",
                false,
            ))
        }
    }
    struct WaitCancelHandler {
        looped: Arc<AtomicBool>,
    }
    impl CapabilityHandler for WaitCancelHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            while !context.is_cancelled() {
                thread::sleep(Duration::from_millis(2));
            }
            self.looped.store(true, Ordering::Release);
            Err(ProtocolError::new(
                ProtocolErrorCode::Cancelled,
                "cancelled by fake",
                false,
            ))
        }
    }
    struct TemperatureHandler;
    impl CapabilityHandler for TemperatureHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            _context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            Ok(TaskResult::CpuTemperature {
                status: CapabilityStatus::UnsupportedHardware,
                reading: None,
            })
        }
    }

    fn manager_with(handler: Arc<dyn CapabilityHandler>) -> TaskManager {
        let manager = TaskManager::new();
        manager
            .register_capability(Capability::Boost, "boost", handler)
            .unwrap();
        manager
    }

    #[test]
    fn completed_task_persists_result_and_incremental_events() {
        let manager = manager_with(Arc::new(SuccessHandler {
            stages: 2,
            barrier: None,
        }));
        let summary = manager
            .submit(CapabilityRequest::boost(true, false), 10)
            .unwrap();
        let snapshot = manager
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Completed);
        let (status, events) = manager.task_status(&summary.task_id, 0).unwrap();
        assert_eq!(status.summary.state, TaskState::Completed);
        assert!(events.windows(2).all(|pair| pair[0].seq < pair[1].seq));
        let (_, result) = manager.task_result(&summary.task_id).unwrap();
        assert_eq!(
            result,
            Some(TaskResult::Operation {
                affected_count: 3,
                freed_bytes: Some(4096),
                message: Some("fake done".into()),
            })
        );
        let (_, later) = manager
            .task_status(&summary.task_id, status.summary.event_seq)
            .unwrap();
        assert!(later.is_empty());
    }

    #[test]
    fn result_and_error_mapping_covers_partial_failed_and_unsupported() {
        let partial = manager_with(Arc::new(PartialHandler));
        let mut request = CapabilityRequest::boost(true, true);
        request.boost.as_mut().unwrap().selected_pids = vec![101];
        let summary = partial.submit(request, 1).unwrap();
        let snapshot = partial
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Partial);

        let failed = manager_with(Arc::new(FailureHandler));
        let summary = failed
            .submit(CapabilityRequest::boost(true, false), 1)
            .unwrap();
        let snapshot = failed
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Failed);
        assert_eq!(
            failed.task_error(&summary.task_id).unwrap().unwrap().code,
            ProtocolErrorCode::Internal
        );

        let unsupported = TaskManager::new();
        let error = unsupported
            .submit(CapabilityRequest::boost(true, false), 1)
            .unwrap_err();
        assert_eq!(error.code, ProtocolErrorCode::Unsupported);

        let temperature = TaskManager::new();
        temperature
            .register_capability(
                Capability::CpuTemperature,
                "temperature",
                Arc::new(TemperatureHandler),
            )
            .unwrap();
        let summary = temperature
            .submit(CapabilityRequest::cpu_temperature(), 1)
            .unwrap();
        let snapshot = temperature
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Failed);
    }

    #[test]
    fn concurrency_group_rejects_parallel_task_and_cooperative_cancel_releases_it() {
        let looped = Arc::new(AtomicBool::new(false));
        let manager = manager_with(Arc::new(WaitCancelHandler {
            looped: looped.clone(),
        }));
        let first = manager
            .submit(CapabilityRequest::boost(true, false), 5)
            .unwrap();
        let busy = manager
            .submit(CapabilityRequest::boost(true, false), 6)
            .unwrap_err();
        assert_eq!(busy.code, ProtocolErrorCode::Busy);
        assert!(busy.retryable);
        let cancelled = manager.cancel(&first.task_id, 7).unwrap();
        assert!(cancelled.cancel_requested);
        let snapshot = manager
            .wait_for_terminal(&first.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Cancelled);
        assert!(looped.load(Ordering::Acquire));
        // Terminal cancel is a no-op and a new task can run in the group.
        assert!(manager.cancel(&first.task_id, 8).unwrap().cancel_requested);
        let second = manager
            .submit(CapabilityRequest::boost(true, false), 9)
            .unwrap();
        manager.cancel(&second.task_id, 10).unwrap();
        manager
            .wait_for_terminal(&second.task_id, Duration::from_secs(2))
            .unwrap();
    }

    #[test]
    fn task_cache_is_bounded_to_recent_entries() {
        let manager = manager_with(Arc::new(SuccessHandler {
            stages: 0,
            barrier: None,
        }));
        let mut first = None;
        for index in 0..MAX_TASKS + 6 {
            let summary = manager
                .submit(CapabilityRequest::boost(true, false), index as u64 + 1)
                .unwrap();
            if first.is_none() {
                first = Some(summary.task_id.clone());
            }
            manager
                .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
                .unwrap();
        }
        let (tasks, total) = manager.list_tasks(0, MAX_TASK_PAGE);
        assert_eq!(total as usize, MAX_TASKS);
        assert_eq!(tasks.len(), MAX_TASK_PAGE as usize);
        assert_eq!(tasks[0].state, TaskState::Completed);
        assert_eq!(
            manager.task_status(first.as_ref().unwrap(), 0).unwrap_err().code,
            ProtocolErrorCode::TaskNotFound
        );
        let (page, _) = manager.list_tasks(MAX_TASK_PAGE, MAX_TASK_PAGE);
        assert_eq!(page.len(), MAX_TASKS - MAX_TASK_PAGE as usize);
    }

    #[test]
    fn event_history_is_bounded_and_paged() {
        let manager = manager_with(Arc::new(SuccessHandler {
            stages: 300,
            barrier: None,
        }));
        let summary = manager
            .submit(CapabilityRequest::boost(true, false), 1)
            .unwrap();
        let snapshot = manager
            .wait_for_terminal(&summary.task_id, Duration::from_secs(3))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Completed);
        assert!(snapshot.summary.event_seq <= 302);
        let (_, events) = manager.task_status(&summary.task_id, 0).unwrap();
        assert_eq!(events.len(), MAX_EVENTS_PER_PAGE as usize);
        let (_, tail) = manager
            .task_status(&summary.task_id, 200)
            .unwrap();
        assert!(tail.len() <= MAX_EVENTS_PER_PAGE as usize);
        assert!(tail.iter().all(|event| event.seq > 200));
        assert!(tail.windows(2).all(|pair| pair[0].seq < pair[1].seq));
    }

    #[test]
    fn queued_task_exposes_running_state_while_blocked() {
        let reached = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let manager = manager_with(Arc::new(SuccessHandler {
            stages: 1,
            barrier: Some((reached.clone(), release.clone())),
        }));
        let summary = manager
            .submit(CapabilityRequest::boost(true, false), 1)
            .unwrap();
        reached.wait();
        let (status, events) = manager.task_status(&summary.task_id, 0).unwrap();
        assert_eq!(status.summary.state, TaskState::Running);
        assert!(events.iter().any(|event| event.stage == "waiting"));
        release.wait();
        let snapshot = manager
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(snapshot.summary.state, TaskState::Completed);
    }

    struct IdentityHandler {
        seen: Arc<Mutex<Option<RequesterIdentity>>>,
    }
    impl CapabilityHandler for IdentityHandler {
        fn execute(
            &self,
            _request: &CapabilityRequest,
            context: &TaskContext,
        ) -> Result<TaskResult, ProtocolError> {
            *self.seen.lock().unwrap() = Some(context.requester().clone());
            Ok(TaskResult::Operation {
                affected_count: 1,
                freed_bytes: None,
                message: None,
            })
        }
    }

    #[test]
    fn handlers_receive_authenticated_requester_and_tasks_are_owner_isolated() {
        let seen = Arc::new(Mutex::new(None));
        let manager = manager_with(Arc::new(IdentityHandler { seen: seen.clone() }));
        let alice = RequesterIdentity {
            user_sid: "S-1-5-21-1000".into(),
            session_id: 1,
        };
        let bob = RequesterIdentity {
            user_sid: "S-1-5-21-2000".into(),
            session_id: 2,
        };
        let summary = manager
            .submit_for(CapabilityRequest::boost(true, false), 10, alice.clone())
            .unwrap();
        manager
            .wait_for_terminal(&summary.task_id, Duration::from_secs(2))
            .unwrap();
        assert_eq!(seen.lock().unwrap().as_ref(), Some(&alice));
        let (alice_tasks, total) = manager.list_tasks_for(0, MAX_TASK_PAGE, &alice);
        assert_eq!((alice_tasks.len(), total), (1, 1));
        let (bob_tasks, bob_total) = manager.list_tasks_for(0, MAX_TASK_PAGE, &bob);
        assert!(bob_tasks.is_empty());
        assert_eq!(bob_total, 0);
        assert_eq!(
            manager
                .task_status_for(&summary.task_id, 0, &bob)
                .unwrap_err()
                .code,
            ProtocolErrorCode::TaskNotFound
        );
        assert_eq!(
            manager
                .task_result_for(&summary.task_id, &bob)
                .unwrap_err()
                .code,
            ProtocolErrorCode::TaskNotFound
        );
        assert_eq!(
            manager
                .cancel_for(&summary.task_id, 11, &bob)
                .unwrap_err()
                .code,
            ProtocolErrorCode::TaskNotFound
        );
        assert!(manager
            .task_result_for(&summary.task_id, &alice)
            .unwrap()
            .1
            .is_some());
    }
}
