//! Explicit, versioned capabilities shared by ordinary clients and the Windows service.
use serde::{Deserialize, Serialize};
use std::io;

pub const SCHEMA_VERSION: u32 = 2;
pub const SERVICE_NAME: &str = "KMasterPrivileged";
pub const PIPE_NAME: &str = r"\\.\pipe\KMaster.Privileged.v1";
pub const MAX_FRAME_BYTES: usize = 64 * 1024;
pub const SAMPLE_INTERVAL_MS: u64 = 4_000;
pub const SAMPLE_FRESHNESS_MS: u64 = 10_000;
pub const IDLE_RELEASE_MS: u64 = 15_000;
pub const MAX_TASKS: usize = 64;
pub const MAX_EVENTS_PER_TASK: usize = 256;
pub const DEFAULT_TASK_PAGE: u32 = 32;
pub const MAX_TASK_PAGE: u32 = 64;
pub const MAX_EVENTS_PER_PAGE: u32 = 128;
pub const MAX_TASK_ID_LEN: usize = 64;
pub const MAX_MESSAGE_LEN: usize = 240;
pub const MAX_SELECTED_PIDS: usize = 40;
pub const MAX_PROCESS_NAME_LEN: usize = 120;
pub const MAX_OPTIMIZATION_RULES: usize = 32;
pub const MAX_RULE_ID_LEN: usize = 64;
const MAX_TASK_OFFSET: u32 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Capability {
    CpuTemperature,
    Boost,
    Optimization,
}

impl Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CpuTemperature => "cpuTemperature",
            Self::Boost => "boost",
            Self::Optimization => "optimization",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Operation {
    Health,
    CpuTemperature,
    TaskList,
    TaskStatus,
    TaskResult,
    TaskCancel,
    TaskSubmit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityStatus {
    Ready,
    UnsupportedHardware,
    DriverMissing,
    DriverAccessDenied,
    SensorUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtocolErrorCode {
    InvalidRequest,
    Unsupported,
    TaskNotFound,
    Busy,
    InvalidState,
    Cancelled,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProtocolError {
    pub code: ProtocolErrorCode,
    pub message: String,
    pub retryable: bool,
}

impl ProtocolError {
    pub fn new(code: ProtocolErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        let mut message = message.into();
        if message.len() > MAX_MESSAGE_LEN {
            message.truncate(MAX_MESSAGE_LEN);
        }
        Self {
            code,
            message,
            retryable,
        }
    }
    pub fn validate(&self) -> io::Result<()> {
        if self.message.trim().is_empty() || self.message.len() > MAX_MESSAGE_LEN {
            return Err(invalid("protocol error message is invalid"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskState {
    Queued,
    Running,
    Completed,
    Partial,
    Failed,
    Cancelled,
}

impl TaskState {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Partial | Self::Failed | Self::Cancelled
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskEvent {
    pub seq: u32,
    pub at_ms: u64,
    pub stage: String,
    pub progress: Option<u8>,
    pub message: Option<String>,
}

impl TaskEvent {
    pub fn validate(&self) -> io::Result<()> {
        if self.seq == 0
            || self.stage.trim().is_empty()
            || self.stage.len() > 64
            || self.progress.is_some_and(|value| value > 100)
            || self
                .message
                .as_ref()
                .is_some_and(|value| value.len() > MAX_MESSAGE_LEN)
        {
            return Err(invalid("invalid task event"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskSummary {
    pub task_id: String,
    pub capability: Capability,
    pub state: TaskState,
    pub progress: Option<u8>,
    pub created_at_ms: u64,
    pub started_at_ms: Option<u64>,
    pub finished_at_ms: Option<u64>,
    pub event_seq: u32,
}

impl TaskSummary {
    pub fn validate(&self) -> io::Result<()> {
        validate_task_id(&self.task_id)?;
        if self.progress.is_some_and(|value| value > 100) {
            return Err(invalid("invalid task progress"));
        }
        if self.state.is_terminal() != self.finished_at_ms.is_some() {
            return Err(invalid(
                "task terminal state disagrees with finish timestamp",
            ));
        }
        if matches!(self.state, TaskState::Queued) && self.started_at_ms.is_some() {
            return Err(invalid("queued task has a start timestamp"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskSnapshot {
    #[serde(flatten)]
    pub summary: TaskSummary,
    pub cancel_requested: bool,
}

impl TaskSnapshot {
    pub fn validate(&self) -> io::Result<()> {
        self.summary.validate()?;
        if !self.summary.state.is_terminal() && self.summary.finished_at_ms.is_some() {
            return Err(invalid("active task has a finish timestamp"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BoostTaskStatus {
    Completed,
    Partial,
    Failed,
    Busy,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum TaskResult {
    #[serde(rename_all = "camelCase")]
    CpuTemperature {
        status: CapabilityStatus,
        reading: Option<TemperatureReading>,
    },
    #[serde(rename_all = "camelCase")]
    Boost {
        status: BoostTaskStatus,
        before_memory_load_percent: Option<u8>,
        after_memory_load_percent: Option<u8>,
        before_available_bytes: Option<u64>,
        after_available_bytes: Option<u64>,
        total_observed_reduction_bytes: Option<u64>,
        memory_trimmed_processes: u32,
        memory_failed_processes: u32,
        process_matched_count: u32,
        processed_count: u32,
        duration_ms: u64,
        verified: bool,
        message: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    BoostPreview {
        candidates: Vec<BoostProcessCandidate>,
    },
    #[serde(rename_all = "camelCase")]
    Operation {
        affected_count: u32,
        freed_bytes: Option<u64>,
        message: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Optimization {
        status: OptimizationTaskStatus,
        backup_id: Option<String>,
        rules: Vec<OptimizationRuleResult>,
        verified: bool,
        message: Option<String>,
    },
}

impl TaskResult {
    pub fn validate(&self) -> io::Result<()> {
        match self {
            Self::CpuTemperature { status, reading }
                if (*status == CapabilityStatus::Ready) != reading.is_some() =>
            {
                Err(invalid("task result status and reading disagree"))
            }
            Self::Boost {
                before_memory_load_percent,
                after_memory_load_percent,
                ..
            } if before_memory_load_percent.is_some_and(|value| value > 100)
                || after_memory_load_percent.is_some_and(|value| value > 100) =>
            {
                Err(invalid("task result memory load percent exceeds bounds"))
            }
            Self::BoostPreview { candidates } if candidates.len() > MAX_SELECTED_PIDS => {
                Err(invalid("boost preview exceeds candidate bounds"))
            }
            Self::BoostPreview { candidates } => {
                let mut seen = std::collections::HashSet::new();
                for candidate in candidates {
                    if candidate.pid == 0
                        || !seen.insert(candidate.pid)
                        || candidate.name.trim().is_empty()
                        || candidate.name.len() > MAX_PROCESS_NAME_LEN
                    {
                        return Err(invalid("boost preview contains invalid candidate"));
                    }
                }
                Ok(())
            }
            Self::Optimization {
                backup_id,
                rules,
                message,
                ..
            } => {
                if rules.len() > MAX_OPTIMIZATION_RULES
                    || backup_id
                        .as_ref()
                        .is_some_and(|value| value.len() > MAX_TASK_ID_LEN)
                    || message
                        .as_ref()
                        .is_some_and(|value| value.len() > MAX_MESSAGE_LEN)
                {
                    return Err(invalid("optimization task result exceeds bounds"));
                }
                let mut seen = std::collections::HashSet::new();
                for rule in rules {
                    if rule.rule_id.trim().is_empty()
                        || rule.rule_id.len() > MAX_RULE_ID_LEN
                        || !seen.insert(rule.rule_id.as_str())
                        || rule
                            .before_value
                            .as_ref()
                            .is_some_and(|value| value.len() > MAX_MESSAGE_LEN)
                        || rule
                            .after_value
                            .as_ref()
                            .is_some_and(|value| value.len() > MAX_MESSAGE_LEN)
                        || rule
                            .message
                            .as_ref()
                            .is_some_and(|value| value.len() > MAX_MESSAGE_LEN)
                    {
                        return Err(invalid("optimization task result contains invalid rule"));
                    }
                }
                Ok(())
            }
            Self::Boost { message, .. } | Self::Operation { message, .. }
                if message
                    .as_ref()
                    .is_some_and(|value| value.len() > MAX_MESSAGE_LEN) =>
            {
                Err(invalid("task result message exceeds bounds"))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub schema_version: u32,
    pub request_id: u64,
    pub operation: Operation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<RequestParams>,
}

impl Request {
    pub fn new(operation: Operation) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            request_id: 1,
            operation,
            params: None,
        }
    }
    pub fn with_params(operation: Operation, params: RequestParams) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            request_id: 1,
            operation,
            params: Some(params),
        }
    }
    pub fn task_list(offset: u32, limit: u32) -> Self {
        Self::with_params(
            Operation::TaskList,
            RequestParams::TaskList { offset, limit },
        )
    }
    pub fn task_status(task_id: impl Into<String>, since_seq: u32) -> Self {
        Self::with_params(
            Operation::TaskStatus,
            RequestParams::TaskStatus {
                task_id: task_id.into(),
                since_seq,
            },
        )
    }
    pub fn task_result(task_id: impl Into<String>) -> Self {
        Self::with_params(
            Operation::TaskResult,
            RequestParams::TaskResult {
                task_id: task_id.into(),
            },
        )
    }
    pub fn task_cancel(task_id: impl Into<String>) -> Self {
        Self::with_params(
            Operation::TaskCancel,
            RequestParams::TaskCancel {
                task_id: task_id.into(),
            },
        )
    }
    pub fn task_submit(request: CapabilityRequest) -> Self {
        Self::with_params(Operation::TaskSubmit, RequestParams::TaskSubmit { request })
    }
    pub fn validate(&self) -> io::Result<()> {
        if self.schema_version != SCHEMA_VERSION || self.request_id == 0 {
            return Err(invalid("unsupported request schema or identifier"));
        }
        match (&self.operation, &self.params) {
            (Operation::Health | Operation::CpuTemperature, None) => Ok(()),
            (Operation::TaskList, Some(RequestParams::TaskList { offset, limit })) => {
                if *offset > MAX_TASK_OFFSET || !(1..=MAX_TASK_PAGE).contains(limit) {
                    return Err(invalid("task list pagination is out of bounds"));
                }
                Ok(())
            }
            (Operation::TaskStatus, Some(RequestParams::TaskStatus { task_id, .. })) => {
                validate_task_id(task_id)
            }
            (Operation::TaskResult, Some(RequestParams::TaskResult { task_id }))
            | (Operation::TaskCancel, Some(RequestParams::TaskCancel { task_id })) => {
                validate_task_id(task_id)
            }
            (Operation::TaskSubmit, Some(RequestParams::TaskSubmit { request })) => {
                request.validate()
            }
            _ => Err(invalid("operation does not match request parameters")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum RequestParams {
    #[serde(rename_all = "camelCase")]
    TaskList {
        #[serde(default)]
        offset: u32,
        #[serde(default = "default_task_page")]
        limit: u32,
    },
    #[serde(rename_all = "camelCase")]
    TaskStatus {
        task_id: String,
        #[serde(default)]
        since_seq: u32,
    },
    #[serde(rename_all = "camelCase")]
    TaskResult { task_id: String },
    #[serde(rename_all = "camelCase")]
    TaskCancel { task_id: String },
    #[serde(rename_all = "camelCase")]
    TaskSubmit { request: CapabilityRequest },
}

fn default_task_page() -> u32 {
    DEFAULT_TASK_PAGE
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoostRequest {
    #[serde(default = "default_true")]
    pub memory_release: bool,
    #[serde(default)]
    pub process_cleanup: bool,
    #[serde(default)]
    pub preview: bool,
    #[serde(default)]
    pub selected_pids: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoostProcessCandidate {
    pub pid: u32,
    pub name: String,
    pub working_set_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OptimizationAction {
    Preview,
    Apply,
    Verify,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OptimizationTaskStatus {
    Completed,
    Partial,
    Failed,
    Busy,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OptimizationRuleState {
    AlreadyOptimized,
    Pending,
    Applied,
    Verified,
    Drifted,
    Restored,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OptimizationRequest {
    pub action: OptimizationAction,
    #[serde(default)]
    pub selected_rule_ids: Vec<String>,
}

impl OptimizationRequest {
    pub fn validate(&self) -> io::Result<()> {
        if self.selected_rule_ids.len() > MAX_OPTIMIZATION_RULES {
            return Err(invalid("optimization rule selection exceeds bounds"));
        }
        let mut seen = std::collections::HashSet::new();
        for rule_id in &self.selected_rule_ids {
            if rule_id.trim().is_empty()
                || rule_id.len() > MAX_RULE_ID_LEN
                || !seen.insert(rule_id.as_str())
            {
                return Err(invalid("optimization rule selection is invalid"));
            }
        }
        if !matches!(self.action, OptimizationAction::Preview) && self.selected_rule_ids.is_empty()
        {
            return Err(invalid("optimization action requires selected rules"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OptimizationRuleResult {
    pub rule_id: String,
    pub state: OptimizationRuleState,
    pub before_value: Option<String>,
    pub after_value: Option<String>,
    pub message: Option<String>,
}

impl BoostRequest {
    pub fn validate(&self) -> io::Result<()> {
        if self.selected_pids.len() > MAX_SELECTED_PIDS {
            return Err(invalid("boost selected process list exceeds bounds"));
        }
        let mut seen = std::collections::HashSet::new();
        for pid in &self.selected_pids {
            if *pid == 0 || !seen.insert(*pid) {
                return Err(invalid(
                    "boost selected process list must contain unique non-zero pids",
                ));
            }
        }
        if self.preview {
            if !self.process_cleanup || self.memory_release || !self.selected_pids.is_empty() {
                return Err(invalid(
                    "boost preview requires cleanup only and an empty process selection",
                ));
            }
        } else if self.process_cleanup && self.selected_pids.is_empty() {
            return Err(invalid(
                "boost process cleanup requires explicit selected pids",
            ));
        } else if !self.process_cleanup && !self.selected_pids.is_empty() {
            return Err(invalid("boost selected pids require process cleanup"));
        }
        Ok(())
    }
}

fn default_true() -> bool {
    true
}

impl Default for BoostRequest {
    fn default() -> Self {
        Self {
            memory_release: true,
            process_cleanup: false,
            preview: false,
            selected_pids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CapabilityRequest {
    pub capability: Capability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost: Option<BoostRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimization: Option<OptimizationRequest>,
}

impl CapabilityRequest {
    pub fn boost(memory_release: bool, process_cleanup: bool) -> Self {
        Self {
            capability: Capability::Boost,
            boost: Some(BoostRequest {
                memory_release,
                process_cleanup,
                preview: false,
                selected_pids: Vec::new(),
            }),
            optimization: None,
        }
    }
    pub fn cpu_temperature() -> Self {
        Self {
            capability: Capability::CpuTemperature,
            boost: None,
            optimization: None,
        }
    }
    pub fn optimization(action: OptimizationAction, selected_rule_ids: Vec<String>) -> Self {
        Self {
            capability: Capability::Optimization,
            boost: None,
            optimization: Some(OptimizationRequest {
                action,
                selected_rule_ids,
            }),
        }
    }
    pub fn validate(&self) -> io::Result<()> {
        match self.capability {
            Capability::CpuTemperature if self.boost.is_none() && self.optimization.is_none() => {
                Ok(())
            }
            Capability::Boost if self.boost.is_some() && self.optimization.is_none() => {
                self.boost.as_ref().expect("checked").validate()
            }
            Capability::Optimization if self.boost.is_none() && self.optimization.is_some() => {
                self.optimization.as_ref().expect("checked").validate()
            }
            _ => Err(invalid(
                "capability request payload does not match capability",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TemperatureReading {
    pub celsius: f64,
    pub sampled_at_ms: u64,
}
impl TemperatureReading {
    pub fn validate(&self, now_ms: u64) -> io::Result<()> {
        if !self.celsius.is_finite()
            || !(0.0..=150.0).contains(&self.celsius)
            || self.celsius == 0.0
            || self.sampled_at_ms > now_ms
            || now_ms - self.sampled_at_ms > SAMPLE_FRESHNESS_MS
        {
            return Err(invalid("invalid or expired CPU temperature"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Reply {
    #[serde(rename_all = "camelCase")]
    Health {
        service_version: String,
        protocol_version: u32,
        capabilities: Vec<Capability>,
        cpu_temperature: CapabilityStatus,
    },
    #[serde(rename_all = "camelCase")]
    CpuTemperature {
        status: CapabilityStatus,
        reading: Option<TemperatureReading>,
    },
    #[serde(rename_all = "camelCase")]
    TaskAccepted { task: TaskSummary },
    #[serde(rename_all = "camelCase")]
    TaskList { tasks: Vec<TaskSummary>, total: u32 },
    #[serde(rename_all = "camelCase")]
    TaskStatus {
        task: TaskSnapshot,
        events: Vec<TaskEvent>,
    },
    #[serde(rename_all = "camelCase")]
    TaskResult {
        task: TaskSnapshot,
        result: Option<TaskResult>,
    },
    #[serde(rename_all = "camelCase")]
    Rejected { error: ProtocolError },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Response {
    pub schema_version: u32,
    pub request_id: u64,
    pub reply: Reply,
}
impl Response {
    pub fn new(request: &Request, reply: Reply) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            request_id: request.request_id,
            reply,
        }
    }
    pub fn rejected(request: &Request, error: ProtocolError) -> Self {
        Self::new(request, Reply::Rejected { error })
    }
    pub fn validate(&self, request: &Request) -> io::Result<()> {
        request.validate()?;
        if self.schema_version != SCHEMA_VERSION || self.request_id != request.request_id {
            return Err(invalid("unexpected response schema or identifier"));
        }
        if let Reply::Rejected { error } = &self.reply {
            return error.validate();
        }
        match (&request.operation, &self.reply) {
            (
                Operation::Health,
                Reply::Health {
                    protocol_version,
                    capabilities,
                    ..
                },
            ) => {
                if *protocol_version != SCHEMA_VERSION {
                    return Err(invalid("unexpected protocol version"));
                }
                if capabilities.len() > 16 {
                    return Err(invalid("health capability list exceeds bounds"));
                }
                Ok(())
            }
            (Operation::CpuTemperature, Reply::CpuTemperature { status, reading })
                if (*status == CapabilityStatus::Ready) == reading.is_some() =>
            {
                Ok(())
            }
            (Operation::TaskSubmit, Reply::TaskAccepted { task }) => task.validate(),
            (Operation::TaskList, Reply::TaskList { tasks, total }) => {
                if tasks.len() > MAX_TASK_PAGE as usize || *total < tasks.len() as u32 {
                    return Err(invalid("task list exceeds bounds"));
                }
                for task in tasks {
                    task.validate()?;
                }
                Ok(())
            }
            (Operation::TaskStatus | Operation::TaskCancel, Reply::TaskStatus { task, events }) => {
                validate_status(task, events)
            }
            (Operation::TaskResult, Reply::TaskResult { task, result }) => {
                task.validate()?;
                if let Some(result) = result {
                    result.validate()?;
                }
                if matches!(
                    task.summary.state,
                    TaskState::Completed | TaskState::Partial
                ) && result.is_none()
                {
                    return Err(invalid("completed task is missing its result"));
                }
                Ok(())
            }
            _ => Err(invalid("unexpected capability response")),
        }
    }
}

fn validate_status(task: &TaskSnapshot, events: &[TaskEvent]) -> io::Result<()> {
    task.validate()?;
    if events.len() > MAX_EVENTS_PER_PAGE as usize {
        return Err(invalid("task event page exceeds bounds"));
    }
    let mut previous = 0;
    for event in events {
        event.validate()?;
        if event.seq <= previous {
            return Err(invalid("task event sequence is not strictly increasing"));
        }
        previous = event.seq;
    }
    Ok(())
}

pub fn validate_task_id(task_id: &str) -> io::Result<()> {
    if task_id.is_empty()
        || task_id.len() > MAX_TASK_ID_LEN
        || !task_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(invalid("invalid task identifier"));
    }
    Ok(())
}

pub fn encode<T: Serialize>(value: &T) -> io::Result<Vec<u8>> {
    let body = serde_json::to_vec(value).map_err(|error| invalid(&error.to_string()))?;
    let length = frame_length(body.len())?;
    let mut frame = Vec::with_capacity(4 + body.len());
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&body);
    Ok(frame)
}

pub fn frame_length(length: usize) -> io::Result<u32> {
    if length == 0 || length > MAX_FRAME_BYTES {
        return Err(invalid("privileged IPC frame exceeds bounds"));
    }
    Ok(length as u32)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Intel's package DTS reports a distance below TjMax, not absolute Celsius.
pub fn intel_package_celsius(target: u64, thermal_status: u64) -> Option<f64> {
    let tj_max = (target >> 16) & 0xff;
    let delta = (thermal_status >> 16) & 0x7f;
    if !(50..=125).contains(&tj_max) || thermal_status & (1 << 31) == 0 || delta >= tj_max {
        return None;
    }
    Some((tj_max - delta) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_reject_unknown_capabilities_paths_and_protocols() {
        for text in [
            r#"{"schemaVersion":2,"requestId":1,"operation":"execute"}"#,
            r#"{"schemaVersion":2,"requestId":1,"operation":"cpuTemperature","msr":412}"#,
            r#"{"schemaVersion":2,"requestId":1,"operation":"health","path":"file"}"#,
        ] {
            assert!(serde_json::from_str::<Request>(text).is_err());
        }
        for version in [0, 1, 3, u32::MAX] {
            let mut request = Request::new(Operation::Health);
            request.schema_version = version;
            assert!(request.validate().is_err());
        }
        let mut request = Request::new(Operation::Health);
        request.request_id = 0;
        assert!(request.validate().is_err());
    }

    #[test]
    fn operations_require_matching_typed_parameters() {
        assert!(Request::new(Operation::Health).validate().is_ok());
        assert!(Request::new(Operation::TaskSubmit).validate().is_err());
        let submit = Request::task_submit(CapabilityRequest::boost(true, false));
        assert!(submit.validate().is_ok());
        let mismatch = Request::with_params(
            Operation::TaskResult,
            RequestParams::TaskList {
                offset: 0,
                limit: DEFAULT_TASK_PAGE,
            },
        );
        assert!(mismatch.validate().is_err());
        assert!(Request::task_list(0, 0).validate().is_err());
        assert!(Request::task_list(0, MAX_TASK_PAGE + 1).validate().is_err());
        assert!(Request::task_status("bad/id", 0).validate().is_err());
    }

    #[test]
    fn capability_payloads_are_strict_and_validated() {
        assert!(CapabilityRequest::boost(false, true).validate().is_err());
        let mut request = CapabilityRequest::boost(false, true);
        request.boost.as_mut().unwrap().selected_pids = vec![101];
        assert!(request.validate().is_ok());
        let missing = CapabilityRequest {
            capability: Capability::Boost,
            boost: None,
            optimization: None,
        };
        assert!(missing.validate().is_err());
        let extra = CapabilityRequest {
            capability: Capability::CpuTemperature,
            boost: Some(BoostRequest::default()),
            optimization: None,
        };
        assert!(extra.validate().is_err());
        assert!(
            serde_json::from_str::<CapabilityRequest>(
                r#"{"capability":"boost","boost":{"memoryRelease":true,"processCleanup":false,"extra":1}}"#
            )
            .is_err()
        );
    }

    #[test]
    fn frames_are_bounded_before_allocation() {
        for length in [0, MAX_FRAME_BYTES + 1, usize::MAX] {
            assert!(frame_length(length).is_err());
        }
        assert_eq!(
            frame_length(MAX_FRAME_BYTES).unwrap(),
            MAX_FRAME_BYTES as u32
        );
        assert!(encode(&"x".repeat(MAX_FRAME_BYTES)).is_err());
        assert!(encode(&"x".repeat(MAX_FRAME_BYTES - 2)).is_ok());
    }

    #[test]
    fn responses_reject_mismatched_identifiers_operations_and_versions() {
        let request = Request::new(Operation::CpuTemperature);
        let mut response = Response::new(
            &request,
            Reply::CpuTemperature {
                status: CapabilityStatus::SensorUnavailable,
                reading: None,
            },
        );
        assert!(response.validate(&request).is_ok());
        response.request_id = 2;
        assert!(response.validate(&request).is_err());
        response.request_id = 1;
        response.schema_version = 1;
        assert!(response.validate(&request).is_err());
        response.schema_version = SCHEMA_VERSION;
        response.reply = Reply::Rejected {
            error: ProtocolError::new(ProtocolErrorCode::InvalidRequest, "bad", false),
        };
        assert!(response.validate(&request).is_ok());
        response.reply = Reply::TaskList {
            tasks: vec![],
            total: 0,
        };
        assert!(response.validate(&request).is_err());
    }

    #[test]
    fn task_replies_validate_state_results_and_event_order() {
        let request = Request::task_result("task-1");
        let task = TaskSummary {
            task_id: "task-1".into(),
            capability: Capability::Boost,
            state: TaskState::Completed,
            progress: Some(100),
            created_at_ms: 1,
            started_at_ms: Some(2),
            finished_at_ms: Some(3),
            event_seq: 1,
        };
        let reply = Reply::TaskResult {
            task: TaskSnapshot {
                summary: task.clone(),
                cancel_requested: false,
            },
            result: Some(TaskResult::Operation {
                affected_count: 1,
                freed_bytes: Some(1024),
                message: Some("done".into()),
            }),
        };
        let response = Response::new(&request, reply);
        assert!(response.validate(&request).is_ok());
        let missing = Response::new(
            &request,
            Reply::TaskResult {
                task: TaskSnapshot {
                    summary: task.clone(),
                    cancel_requested: false,
                },
                result: None,
            },
        );
        assert!(missing.validate(&request).is_err());
        let status_request = Request::task_status("task-1", 0);
        let event = |seq| TaskEvent {
            seq,
            at_ms: 1,
            stage: "running".into(),
            progress: Some(10),
            message: None,
        };
        let valid = Response::new(
            &status_request,
            Reply::TaskStatus {
                task: TaskSnapshot {
                    summary: TaskSummary {
                        state: TaskState::Running,
                        finished_at_ms: None,
                        ..task.clone()
                    },
                    cancel_requested: false,
                },
                events: vec![event(1), event(2)],
            },
        );
        assert!(valid.validate(&status_request).is_ok());
        let unordered = Response::new(
            &status_request,
            Reply::TaskStatus {
                task: TaskSnapshot {
                    summary: TaskSummary {
                        state: TaskState::Running,
                        finished_at_ms: None,
                        ..task
                    },
                    cancel_requested: false,
                },
                events: vec![event(2), event(1)],
            },
        );
        assert!(unordered.validate(&status_request).is_err());
    }

    #[test]
    fn boost_task_result_validates_memory_details_and_bounds() {
        let request = Request::task_result("task-boost");
        let summary = TaskSummary {
            task_id: "task-boost".into(),
            capability: Capability::Boost,
            state: TaskState::Completed,
            progress: Some(100),
            created_at_ms: 1,
            started_at_ms: Some(2),
            finished_at_ms: Some(3),
            event_seq: 1,
        };
        let boost = |before: Option<u8>, after: Option<u8>| Reply::TaskResult {
            task: TaskSnapshot {
                summary: summary.clone(),
                cancel_requested: false,
            },
            result: Some(TaskResult::Boost {
                status: BoostTaskStatus::Completed,
                before_memory_load_percent: before,
                after_memory_load_percent: after,
                before_available_bytes: Some(1000),
                after_available_bytes: Some(1400),
                total_observed_reduction_bytes: Some(400),
                memory_trimmed_processes: 2,
                memory_failed_processes: 1,
                process_matched_count: 3,
                processed_count: 1,
                duration_ms: 25,
                verified: true,
                message: Some("done".into()),
            }),
        };
        assert!(Response::new(&request, boost(Some(70), Some(62)))
            .validate(&request)
            .is_ok());
        assert!(Response::new(&request, boost(Some(101), None))
            .validate(&request)
            .is_err());
        assert!(Response::new(&request, boost(None, Some(101)))
            .validate(&request)
            .is_err());
    }

    #[test]
    fn transport_rejects_invalid_future_and_stale_readings() {
        let mut reading = TemperatureReading {
            celsius: 45.0,
            sampled_at_ms: 20_000,
        };
        assert!(reading.validate(20_000).is_ok());
        assert!(reading.validate(30_000).is_ok());
        assert!(reading.validate(30_001).is_err());
        assert!(reading.validate(19_999).is_err());
        for value in [f64::NAN, f64::INFINITY, 0.0, -1.0, 150.1] {
            reading.celsius = value;
            assert!(reading.validate(20_000).is_err());
        }
    }

    #[test]
    fn response_status_and_reading_must_agree() {
        let request = Request::new(Operation::CpuTemperature);
        for (status, reading) in [
            (CapabilityStatus::Ready, None),
            (
                CapabilityStatus::DriverMissing,
                Some(TemperatureReading {
                    celsius: 45.0,
                    sampled_at_ms: 1,
                }),
            ),
        ] {
            assert!(
                Response::new(&request, Reply::CpuTemperature { status, reading })
                    .validate(&request)
                    .is_err()
            );
        }
    }

    #[test]
    fn protocol_casing_and_frame_are_stable() {
        let request = Request::new(Operation::CpuTemperature);
        let frame = encode(&request).unwrap();
        let expected = br#"{"schemaVersion":2,"requestId":1,"operation":"cpuTemperature"}"#;
        assert_eq!(&frame[4..], expected);
        assert_eq!(
            u32::from_le_bytes(frame[..4].try_into().unwrap()) as usize,
            expected.len()
        );
        let submit = Request::task_submit(CapabilityRequest::boost(true, false));
        assert_eq!(
            String::from_utf8(encode(&submit).unwrap()[4..].to_vec()).unwrap(),
            r#"{"schemaVersion":2,"requestId":1,"operation":"taskSubmit","params":{"kind":"taskSubmit","request":{"capability":"boost","boost":{"memoryRelease":true,"processCleanup":false,"preview":false,"selectedPids":[]}}}}"#
        );
    }

    #[test]
    fn boost_preview_requires_bounded_unique_named_candidates() {
        let candidate = |pid, name: &str| BoostProcessCandidate {
            pid,
            name: name.into(),
            working_set_bytes: 256 * 1024 * 1024,
        };
        assert!(TaskResult::BoostPreview {
            candidates: vec![candidate(42, "worker.exe")]
        }
        .validate()
        .is_ok());
        for invalid in [
            TaskResult::BoostPreview {
                candidates: vec![candidate(0, "worker.exe")],
            },
            TaskResult::BoostPreview {
                candidates: vec![candidate(42, "worker.exe"), candidate(42, "other.exe")],
            },
            TaskResult::BoostPreview {
                candidates: vec![candidate(42, " ")],
            },
            TaskResult::BoostPreview {
                candidates: vec![candidate(42, &"a".repeat(MAX_PROCESS_NAME_LEN + 1))],
            },
            TaskResult::BoostPreview {
                candidates: (1..=41).map(|pid| candidate(pid, "worker.exe")).collect(),
            },
        ] {
            assert!(invalid.validate().is_err());
        }
    }

    #[test]
    fn boost_request_enforces_preview_and_selection_constraints() {
        let mut request = BoostRequest::default();
        assert!(request.validate().is_ok());
        request.process_cleanup = true;
        assert!(request.validate().is_err());
        request.selected_pids = vec![10];
        assert!(request.validate().is_ok());
        request.selected_pids = vec![10, 10];
        assert!(request.validate().is_err());
        request.selected_pids = vec![0];
        assert!(request.validate().is_err());
        request.selected_pids = (1..=41).collect();
        assert!(request.validate().is_err());
        let preview = BoostRequest {
            memory_release: false,
            process_cleanup: true,
            preview: true,
            selected_pids: Vec::new(),
        };
        assert!(preview.validate().is_ok());
        assert!(BoostRequest {
            memory_release: true,
            ..preview.clone()
        }
        .validate()
        .is_err());
        assert!(BoostRequest {
            selected_pids: vec![10],
            ..preview
        }
        .validate()
        .is_err());
    }

    #[test]
    fn package_dts_checks_validity_target_and_delta_without_guessing() {
        assert_eq!(
            intel_package_celsius(100 << 16, (1 << 31) | (54 << 16)),
            Some(46.0)
        );
        assert_eq!(intel_package_celsius(100 << 16, 54 << 16), None);
        for target in [0, 49, 126, 255] {
            assert_eq!(intel_package_celsius(target << 16, 1 << 31), None);
        }
        for delta in [100, 127] {
            assert_eq!(
                intel_package_celsius(100 << 16, (1 << 31) | (delta << 16)),
                None
            );
        }
        assert_eq!(intel_package_celsius(125 << 16, 1 << 31), Some(125.0));
    }
}
