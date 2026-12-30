//! Resident service orchestration for the "My Computer / One-click boost" API.
//!
//! The existing desktop workflow coordinates memory release, smart C-drive
//! cleanup and smart startup cleanup from the WebView. This service owns the
//! same safe workflow in the resident process so Tauri commands and the
//! embedded HTTP server share one implementation, progress state and
//! cancellation path.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kmastermgr_core::{
    recommended_cleanup_rule_ids, recommended_startup_disable_item_ids,
    system_resources::release::MemoryReleaseStatus, CleanupRequest, CleanupScanService,
    CleanupService, CoreError, CoreErrorCode, CoreResult, StartupChangeSelection,
    StartupDesiredState, StartupService,
};
use serde::Serialize;

use super::scan_exclusions;
use crate::commands::system_overview::record_cleanup_scan;
use crate::resident::{memory_release, runtime::ResidentState};

pub const SMART_BOOST_SCHEMA_VERSION: u32 = 1;
const STARTUP_SCAN_BUSY_RETRIES: u32 = 60;
const STARTUP_SCAN_RETRY_INTERVAL: Duration = Duration::from_millis(250);
const CLEANUP_SCAN_BUSY_RETRIES: u32 = 80;
const CLEANUP_SCAN_RETRY_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SmartBoostRunStatus {
    Idle,
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SmartBoostStepStatus {
    Pending,
    Running,
    Completed,
    Cancelled,
    Unsupported,
    Failed,
    Busy,
}

impl SmartBoostStepStatus {
    fn is_terminal(self) -> bool {
        !matches!(self, Self::Pending | Self::Running)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostStepStates {
    pub memory: SmartBoostStepStatus,
    pub deep_cleanup: SmartBoostStepStatus,
    pub startup: SmartBoostStepStatus,
}

impl Default for SmartBoostStepStates {
    fn default() -> Self {
        Self {
            memory: SmartBoostStepStatus::Pending,
            deep_cleanup: SmartBoostStepStatus::Pending,
            startup: SmartBoostStepStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Memory,
    DeepCleanup,
    Startup,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostMemoryResult {
    pub status: SmartBoostStepStatus,
    pub items: u64,
    pub observed_reduction_bytes: Option<u64>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostDeepCleanupResult {
    pub status: SmartBoostStepStatus,
    pub items: u64,
    pub released_bytes: u64,
    pub failed_items: u64,
    pub rule_ids: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostStartupResult {
    pub status: SmartBoostStepStatus,
    pub items: u64,
    pub planned_items: u64,
    pub failed_items: u64,
    pub item_ids: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostResult {
    pub schema_version: u32,
    pub status: SmartBoostRunStatus,
    pub memory_freed_bytes: Option<u64>,
    pub memory_items: u64,
    pub deep_freed_bytes: u64,
    pub deep_items: u64,
    pub startup_items: u64,
    pub total_items: u64,
    pub duration_ms: u64,
    pub memory: SmartBoostMemoryResult,
    pub deep_cleanup: SmartBoostDeepCleanupResult,
    pub startup: SmartBoostStartupResult,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartBoostSnapshot {
    pub schema_version: u32,
    pub job_id: Option<String>,
    pub status: SmartBoostRunStatus,
    pub progress: u8,
    pub cancel_requested: bool,
    pub started_at_ms: Option<u64>,
    pub finished_at_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    pub steps: SmartBoostStepStates,
    pub result: Option<SmartBoostResult>,
}

#[derive(Clone)]
struct JobState {
    job_id: Option<String>,
    status: SmartBoostRunStatus,
    cancel_requested: bool,
    started_at_ms: Option<u64>,
    finished_at_ms: Option<u64>,
    duration_ms: Option<u64>,
    steps: SmartBoostStepStates,
    result: Option<SmartBoostResult>,
}

impl Default for JobState {
    fn default() -> Self {
        Self {
            job_id: None,
            status: SmartBoostRunStatus::Idle,
            cancel_requested: false,
            started_at_ms: None,
            finished_at_ms: None,
            duration_ms: None,
            steps: SmartBoostStepStates::default(),
            result: None,
        }
    }
}

struct DeepCleanupSuccess {
    items: u64,
    released_bytes: u64,
    failed_items: u64,
    rule_ids: Vec<String>,
}

struct StartupSuccess {
    items: u64,
    planned_items: u64,
    failed_items: u64,
    item_ids: Vec<String>,
}

static JOB_STATE: OnceLock<Mutex<JobState>> = OnceLock::new();
static RUNNING: AtomicBool = AtomicBool::new(false);

fn state_slot() -> &'static Mutex<JobState> {
    JOB_STATE.get_or_init(|| Mutex::new(JobState::default()))
}

fn lock_state() -> std::sync::MutexGuard<'static, JobState> {
    state_slot()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn progress_for(status: SmartBoostRunStatus, steps: SmartBoostStepStates) -> u8 {
    match status {
        SmartBoostRunStatus::Idle => 0,
        SmartBoostRunStatus::Running => {
            let mut progress = 5u16;
            if steps.memory.is_terminal() {
                progress += 25;
            }
            if steps.deep_cleanup.is_terminal() {
                progress += 40;
            }
            if steps.startup.is_terminal() {
                progress += 25;
            }
            progress.min(95) as u8
        }
        SmartBoostRunStatus::Completed
        | SmartBoostRunStatus::Cancelled
        | SmartBoostRunStatus::Failed => 100,
    }
}

fn overall_status(
    cancel_requested: bool,
    memory: SmartBoostStepStatus,
    deep_cleanup: SmartBoostStepStatus,
    startup: SmartBoostStepStatus,
) -> SmartBoostRunStatus {
    if cancel_requested {
        SmartBoostRunStatus::Cancelled
    } else if [memory, deep_cleanup, startup].contains(&SmartBoostStepStatus::Completed) {
        SmartBoostRunStatus::Completed
    } else {
        SmartBoostRunStatus::Failed
    }
}

fn assemble_result(
    status: SmartBoostRunStatus,
    memory: SmartBoostMemoryResult,
    deep_cleanup: SmartBoostDeepCleanupResult,
    startup: SmartBoostStartupResult,
    duration_ms: u64,
) -> SmartBoostResult {
    SmartBoostResult {
        schema_version: SMART_BOOST_SCHEMA_VERSION,
        status,
        memory_freed_bytes: memory.observed_reduction_bytes,
        memory_items: memory.items,
        deep_freed_bytes: deep_cleanup.released_bytes,
        deep_items: deep_cleanup.items,
        startup_items: startup.items,
        total_items: memory.items + deep_cleanup.items + startup.items,
        duration_ms,
        memory,
        deep_cleanup,
        startup,
    }
}

fn snapshot_from_state(state: &JobState) -> SmartBoostSnapshot {
    SmartBoostSnapshot {
        schema_version: SMART_BOOST_SCHEMA_VERSION,
        job_id: state.job_id.clone(),
        status: state.status,
        progress: progress_for(state.status, state.steps),
        cancel_requested: state.cancel_requested,
        started_at_ms: state.started_at_ms,
        finished_at_ms: state.finished_at_ms,
        duration_ms: state.duration_ms,
        steps: state.steps,
        result: state.result.clone(),
    }
}

fn update_step(step: Step, status: SmartBoostStepStatus) {
    let mut state = lock_state();
    match step {
        Step::Memory => state.steps.memory = status,
        Step::DeepCleanup => state.steps.deep_cleanup = status,
        Step::Startup => state.steps.startup = status,
    }
}

fn cancel_requested() -> bool {
    lock_state().cancel_requested
}

pub(crate) fn status_snapshot() -> SmartBoostSnapshot {
    snapshot_from_state(&lock_state())
}

/// Signals cancellation to all running steps and returns the current snapshot.
pub(crate) fn cancel() -> SmartBoostSnapshot {
    if RUNNING.load(Ordering::Acquire) {
        let job_id = {
            let mut state = lock_state();
            if state.status == SmartBoostRunStatus::Running && !state.cancel_requested {
                state.cancel_requested = true;
                log::info!(
                    "smart_boost_cancel_requested job_id={}",
                    state.job_id.as_deref().unwrap_or("unknown")
                );
            }
            state.job_id.clone()
        };
        log::info!(
            "smart_boost_cancel_propagated job_id={}",
            job_id.as_deref().unwrap_or("unknown")
        );
        CleanupScanService::cancel();
        CleanupService::cancel();
        #[cfg(windows)]
        super::cleanup_helper::cancel();
        StartupService::cancel_scan();
        StartupService::cancel_change();
    }
    status_snapshot()
}

struct RunningFlag;

impl Drop for RunningFlag {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

/// Runs the fixed smart recommendation workflow and blocks until it finishes.
///
/// Callers that need progress or cancellation poll [`status_snapshot`] or call
/// [`cancel`] from another thread/request while this function is running.
pub(crate) fn run(
    app: tauri::AppHandle,
    resident: Arc<ResidentState>,
) -> CoreResult<SmartBoostSnapshot> {
    if RUNNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err(CoreError::operation_busy("smart boost is already running"));
    }
    let _running = RunningFlag;
    let job_id = format!("smart-boost-{}-{}", now_ms(), uuid::Uuid::new_v4().simple());
    let started_at_ms = now_ms();
    {
        let mut state = lock_state();
        *state = JobState {
            job_id: Some(job_id.clone()),
            status: SmartBoostRunStatus::Running,
            cancel_requested: false,
            started_at_ms: Some(started_at_ms),
            finished_at_ms: None,
            duration_ms: None,
            steps: SmartBoostStepStates::default(),
            result: None,
        };
    }
    log::info!("smart_boost_started job_id={job_id}");
    let started = Instant::now();

    let (memory, deep, startup) = std::thread::scope(|scope| {
        let memory = scope.spawn(|| run_memory_task(&app, &resident));
        let deep = scope.spawn(|| run_deep_cleanup_task(&app));
        let startup = scope.spawn(run_startup_task);
        (
            join_memory_task(memory.join()),
            join_deep_cleanup_task(deep.join()),
            join_startup_task(startup.join()),
        )
    });
    let duration_ms = started.elapsed().as_millis() as u64;
    let cancelled = cancel_requested();
    let status = overall_status(cancelled, memory.status, deep.status, startup.status);
    let result = assemble_result(status, memory, deep, startup, duration_ms);
    {
        let mut state = lock_state();
        state.status = status;
        state.steps = SmartBoostStepStates {
            memory: result.memory.status,
            deep_cleanup: result.deep_cleanup.status,
            startup: result.startup.status,
        };
        state.finished_at_ms = Some(now_ms());
        state.duration_ms = Some(duration_ms);
        state.result = Some(result);
    }
    let (
        memory_status,
        deep_status,
        startup_status,
        memory_bytes,
        deep_items,
        deep_bytes,
        startup_items,
        startup_failed,
        total_items,
    ) = {
        let state = lock_state();
        let result = state.result.as_ref();
        (
            state.steps.memory,
            state.steps.deep_cleanup,
            state.steps.startup,
            result.and_then(|value| value.memory_freed_bytes),
            result.map(|value| value.deep_items).unwrap_or(0),
            result.map(|value| value.deep_freed_bytes).unwrap_or(0),
            result.map(|value| value.startup_items).unwrap_or(0),
            result.map(|value| value.startup.failed_items).unwrap_or(0),
            result.map(|value| value.total_items).unwrap_or(0),
        )
    };
    log::info!(
        "smart_boost_finished job_id={job_id} status={status:?} memory_status={memory_status:?} memory_bytes={memory_bytes:?} deep_status={deep_status:?} deep_items={deep_items} deep_bytes={deep_bytes} startup_status={startup_status:?} startup_items={startup_items} startup_failed={startup_failed} total_items={total_items} duration_ms={duration_ms}"
    );
    Ok(status_snapshot())
}

fn run_memory_task(app: &tauri::AppHandle, resident: &ResidentState) -> SmartBoostMemoryResult {
    update_step(Step::Memory, SmartBoostStepStatus::Running);
    let started = Instant::now();
    let outcome = memory_release::execute_configured(app, false, None);
    resident.wake();
    let status = match outcome.status {
        MemoryReleaseStatus::Completed => SmartBoostStepStatus::Completed,
        MemoryReleaseStatus::Cancelled => SmartBoostStepStatus::Cancelled,
        MemoryReleaseStatus::Unsupported => SmartBoostStepStatus::Unsupported,
        MemoryReleaseStatus::Busy => SmartBoostStepStatus::Busy,
        MemoryReleaseStatus::Failed => SmartBoostStepStatus::Failed,
    };
    let result = SmartBoostMemoryResult {
        status,
        items: u64::from(status == SmartBoostStepStatus::Completed),
        observed_reduction_bytes: outcome.observed_reduction_bytes,
        duration_ms: started.elapsed().as_millis() as u64,
    };
    update_step(Step::Memory, status);
    log::info!(
        "smart_boost_memory_finished status={:?} items={} observed_reduction_bytes={:?} duration_ms={}",
        result.status,
        result.items,
        result.observed_reduction_bytes,
        result.duration_ms
    );
    result
}

fn run_deep_cleanup_task(app: &tauri::AppHandle) -> SmartBoostDeepCleanupResult {
    update_step(Step::DeepCleanup, SmartBoostStepStatus::Running);
    let started = Instant::now();
    let task = execute_deep_cleanup(app);
    let result = match task {
        Ok(Some(success)) => SmartBoostDeepCleanupResult {
            status: if cancel_requested() {
                SmartBoostStepStatus::Cancelled
            } else {
                SmartBoostStepStatus::Completed
            },
            items: success.items,
            released_bytes: success.released_bytes,
            failed_items: success.failed_items,
            rule_ids: success.rule_ids,
            duration_ms: started.elapsed().as_millis() as u64,
        },
        Ok(None) => SmartBoostDeepCleanupResult {
            status: SmartBoostStepStatus::Cancelled,
            items: 0,
            released_bytes: 0,
            failed_items: 0,
            rule_ids: Vec::new(),
            duration_ms: started.elapsed().as_millis() as u64,
        },
        Err(error) if error.code() == CoreErrorCode::OperationCancelled || cancel_requested() => {
            SmartBoostDeepCleanupResult {
                status: SmartBoostStepStatus::Cancelled,
                items: 0,
                released_bytes: 0,
                failed_items: 0,
                rule_ids: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
            }
        }
        Err(error) => {
            log::warn!(
                "smart_boost_deep_cleanup_failed code={:?} error={}",
                error.code(),
                kmastermgr_platform::diagnostics::text(&error)
            );
            SmartBoostDeepCleanupResult {
                status: SmartBoostStepStatus::Failed,
                items: 0,
                released_bytes: 0,
                failed_items: 0,
                rule_ids: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
            }
        }
    };
    update_step(Step::DeepCleanup, result.status);
    log::info!(
        "smart_boost_deep_cleanup_finished status={:?} items={} released_bytes={} failed_items={} duration_ms={}",
        result.status,
        result.items,
        result.released_bytes,
        result.failed_items,
        result.duration_ms
    );
    result
}

fn should_retry_cleanup_scan(error: &CoreError, attempts: u32) -> bool {
    error.code() == CoreErrorCode::OperationBusy && attempts < CLEANUP_SCAN_BUSY_RETRIES
}

fn scan_cleanup_for_boost(
    exclusions: &kmastermgr_core::ScanExclusionOptions,
) -> CoreResult<kmastermgr_core::CleanupScanResult> {
    let mut attempts = 0u32;
    loop {
        if cancel_requested() {
            return Err(CoreError::operation_cancelled());
        }
        match CleanupScanService::scan_with_exclusions(
            exclusions.clone(),
            |_: kmastermgr_core::TraversalProgress| {},
        ) {
            Ok(scan) => return Ok(scan),
            Err(error) if should_retry_cleanup_scan(&error, attempts) => {
                attempts += 1;
                std::thread::sleep(CLEANUP_SCAN_RETRY_INTERVAL);
            }
            Err(error) => return Err(error),
        }
    }
}

fn execute_deep_cleanup(app: &tauri::AppHandle) -> CoreResult<Option<DeepCleanupSuccess>> {
    if cancel_requested() {
        return Ok(None);
    }
    let exclusions = scan_exclusions::cleanup_exclusions(app).map_err(|message| {
        log::warn!(
            "smart_boost_scan_exclusions_invalid error={}",
            kmastermgr_platform::diagnostics::text(&message)
        );
        CoreError::operation_failed("cleanup scan exclusions are unavailable")
    })?;
    log::info!(
        "smart_boost_deep_cleanup_scan_started excluded_paths={} excluded_names={}",
        exclusions.paths.len(),
        exclusions.names.len()
    );
    let scan = scan_cleanup_for_boost(&exclusions)?;
    record_cleanup_scan(&scan);
    if cancel_requested() {
        return Ok(None);
    }
    let rule_ids = recommended_cleanup_rule_ids(&scan.rules);
    if rule_ids.is_empty() {
        return Ok(Some(DeepCleanupSuccess {
            items: 0,
            released_bytes: 0,
            failed_items: 0,
            rule_ids,
        }));
    }
    let request = CleanupRequest {
        rule_ids: rule_ids.clone(),
        dry_run: false,
        project_roots: Vec::new(),
        source_selections: Vec::new(),
    };
    let operation_id = format!("smart-boost-{}", uuid::Uuid::new_v4());
    #[cfg(windows)]
    if !kmastermgr_platform::windows_process_is_elevated().unwrap_or(false) {
        match super::cleanup_helper::execute_with_privileges(
            &rule_ids,
            &request.source_selections,
            &exclusions.paths,
            &exclusions.names,
            &operation_id,
            &app.config().identifier,
        )? {
            super::cleanup_helper::CleanupHelperOutcome::Completed(result) => {
                return Ok(Some(DeepCleanupSuccess {
                    items: rule_ids.len() as u64,
                    released_bytes: result.released_bytes,
                    failed_items: result.failed_item_count,
                    rule_ids,
                }));
            }
            super::cleanup_helper::CleanupHelperOutcome::Cancelled => return Ok(None),
            super::cleanup_helper::CleanupHelperOutcome::Fallback => {}
        }
    }
    let result = CleanupService::execute_deep_cleanup_step_with_exclusions_and_progress(
        request,
        operation_id,
        exclusions,
        |_: kmastermgr_core::CleanupExecutionProgress| {},
    )?;
    Ok(Some(DeepCleanupSuccess {
        items: rule_ids.len() as u64,
        released_bytes: result.released_bytes,
        failed_items: result.failed_item_count,
        rule_ids,
    }))
}

fn run_startup_task() -> SmartBoostStartupResult {
    update_step(Step::Startup, SmartBoostStepStatus::Running);
    let started = Instant::now();
    let task = execute_startup_change();
    let result = match task {
        Ok(Some(success)) => SmartBoostStartupResult {
            status: if cancel_requested() {
                SmartBoostStepStatus::Cancelled
            } else {
                SmartBoostStepStatus::Completed
            },
            items: success.items,
            planned_items: success.planned_items,
            failed_items: success.failed_items,
            item_ids: success.item_ids,
            duration_ms: started.elapsed().as_millis() as u64,
        },
        Ok(None) => SmartBoostStartupResult {
            status: SmartBoostStepStatus::Cancelled,
            items: 0,
            planned_items: 0,
            failed_items: 0,
            item_ids: Vec::new(),
            duration_ms: started.elapsed().as_millis() as u64,
        },
        Err(error) if error.code() == CoreErrorCode::OperationCancelled || cancel_requested() => {
            SmartBoostStartupResult {
                status: SmartBoostStepStatus::Cancelled,
                items: 0,
                planned_items: 0,
                failed_items: 0,
                item_ids: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
            }
        }
        Err(error) => {
            log::warn!(
                "smart_boost_startup_failed code={:?} error={}",
                error.code(),
                kmastermgr_platform::diagnostics::text(&error)
            );
            SmartBoostStartupResult {
                status: SmartBoostStepStatus::Failed,
                items: 0,
                planned_items: 0,
                failed_items: 0,
                item_ids: Vec::new(),
                duration_ms: started.elapsed().as_millis() as u64,
            }
        }
    };
    update_step(Step::Startup, result.status);
    log::info!(
        "smart_boost_startup_finished status={:?} items={} planned_items={} failed_items={} duration_ms={}",
        result.status,
        result.items,
        result.planned_items,
        result.failed_items,
        result.duration_ms
    );
    result
}

fn scan_startup_catalog_for_boost() -> CoreResult<kmastermgr_core::StartupCatalog> {
    let mut attempts = 0u32;
    loop {
        if cancel_requested() {
            return Err(CoreError::operation_cancelled());
        }
        match StartupService::scan() {
            Ok(catalog) => return Ok(catalog),
            Err(error)
                if error.code() == CoreErrorCode::OperationBusy
                    && attempts < STARTUP_SCAN_BUSY_RETRIES =>
            {
                attempts += 1;
                std::thread::sleep(STARTUP_SCAN_RETRY_INTERVAL);
            }
            Err(error) => return Err(error),
        }
    }
}

fn execute_startup_change() -> CoreResult<Option<StartupSuccess>> {
    if cancel_requested() {
        return Ok(None);
    }
    let catalog = scan_startup_catalog_for_boost()?;
    if cancel_requested() {
        return Ok(None);
    }
    let item_ids = recommended_startup_disable_item_ids(&catalog);
    if item_ids.is_empty() {
        return Ok(Some(StartupSuccess {
            items: 0,
            planned_items: 0,
            failed_items: 0,
            item_ids,
        }));
    }
    log::info!(
        "smart_boost_startup_change_prepare scan_id={} recommended_count={}",
        catalog.scan_id,
        item_ids.len()
    );
    let plan = StartupService::prepare_change(StartupChangeSelection {
        scan_id: catalog.scan_id,
        item_ids,
        desired_state: StartupDesiredState::Disabled,
    })?;
    if cancel_requested() {
        return Ok(None);
    }
    let planned_item_ids = plan
        .items
        .iter()
        .map(|item| item.item_id.clone())
        .collect::<Vec<_>>();
    if planned_item_ids.is_empty() {
        return Ok(Some(StartupSuccess {
            items: 0,
            planned_items: 0,
            failed_items: 0,
            item_ids: planned_item_ids,
        }));
    }
    let plan_id = plan.plan_id;
    let planned_items = planned_item_ids.len() as u64;
    let result = StartupService::execute_change(
        plan_id,
        Some("KmasterMgr requires administrator permission to change startup items"),
    )?;
    Ok(Some(StartupSuccess {
        items: result.changed_count,
        planned_items,
        failed_items: result.failed_count,
        item_ids: planned_item_ids,
    }))
}

fn join_memory_task(
    outcome: Result<SmartBoostMemoryResult, Box<dyn std::any::Any + Send>>,
) -> SmartBoostMemoryResult {
    outcome.unwrap_or_else(|_| {
        log::warn!("smart_boost_task_panicked step=memory");
        update_step(Step::Memory, SmartBoostStepStatus::Failed);
        SmartBoostMemoryResult {
            status: SmartBoostStepStatus::Failed,
            items: 0,
            observed_reduction_bytes: None,
            duration_ms: 0,
        }
    })
}

fn join_deep_cleanup_task(
    outcome: Result<SmartBoostDeepCleanupResult, Box<dyn std::any::Any + Send>>,
) -> SmartBoostDeepCleanupResult {
    outcome.unwrap_or_else(|_| {
        log::warn!("smart_boost_task_panicked step=deep_cleanup");
        update_step(Step::DeepCleanup, SmartBoostStepStatus::Failed);
        SmartBoostDeepCleanupResult {
            status: SmartBoostStepStatus::Failed,
            items: 0,
            released_bytes: 0,
            failed_items: 0,
            rule_ids: Vec::new(),
            duration_ms: 0,
        }
    })
}

fn join_startup_task(
    outcome: Result<SmartBoostStartupResult, Box<dyn std::any::Any + Send>>,
) -> SmartBoostStartupResult {
    outcome.unwrap_or_else(|_| {
        log::warn!("smart_boost_task_panicked step=startup");
        update_step(Step::Startup, SmartBoostStepStatus::Failed);
        SmartBoostStartupResult {
            status: SmartBoostStepStatus::Failed,
            items: 0,
            planned_items: 0,
            failed_items: 0,
            item_ids: Vec::new(),
            duration_ms: 0,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_result(
        status: SmartBoostStepStatus,
        items: u64,
        bytes: Option<u64>,
    ) -> SmartBoostMemoryResult {
        SmartBoostMemoryResult {
            status,
            items,
            observed_reduction_bytes: bytes,
            duration_ms: 10,
        }
    }

    fn deep_result(
        status: SmartBoostStepStatus,
        items: u64,
        bytes: u64,
    ) -> SmartBoostDeepCleanupResult {
        SmartBoostDeepCleanupResult {
            status,
            items,
            released_bytes: bytes,
            failed_items: 0,
            rule_ids: vec!["rule".to_string()],
            duration_ms: 20,
        }
    }

    fn startup_result(status: SmartBoostStepStatus, items: u64) -> SmartBoostStartupResult {
        SmartBoostStartupResult {
            status,
            items,
            planned_items: items,
            failed_items: 0,
            item_ids: vec!["item".to_string()],
            duration_ms: 30,
        }
    }

    #[test]
    fn deep_cleanup_scan_retries_only_busy_errors_until_the_retry_budget_is_spent() {
        let busy = CoreError::operation_busy("cleanup scan is running");
        let failed = CoreError::operation_failed("scan failed");
        assert!(should_retry_cleanup_scan(&busy, 0));
        assert!(should_retry_cleanup_scan(
            &busy,
            CLEANUP_SCAN_BUSY_RETRIES - 1
        ));
        assert!(!should_retry_cleanup_scan(&busy, CLEANUP_SCAN_BUSY_RETRIES));
        assert!(!should_retry_cleanup_scan(&failed, 0));
    }

    #[test]
    fn progress_tracks_terminal_steps_and_reaches_full_on_completion() {
        let initial = SmartBoostStepStates::default();
        assert_eq!(progress_for(SmartBoostRunStatus::Idle, initial), 0);
        assert_eq!(progress_for(SmartBoostRunStatus::Running, initial), 5);
        let memory_done = SmartBoostStepStates {
            memory: SmartBoostStepStatus::Completed,
            ..initial
        };
        assert_eq!(progress_for(SmartBoostRunStatus::Running, memory_done), 30);
        let deep_done = SmartBoostStepStates {
            memory: SmartBoostStepStatus::Completed,
            deep_cleanup: SmartBoostStepStatus::Completed,
            startup: SmartBoostStepStatus::Running,
        };
        assert_eq!(progress_for(SmartBoostRunStatus::Running, deep_done), 70);
        let all_done = SmartBoostStepStates {
            memory: SmartBoostStepStatus::Completed,
            deep_cleanup: SmartBoostStepStatus::Completed,
            startup: SmartBoostStepStatus::Completed,
        };
        assert_eq!(progress_for(SmartBoostRunStatus::Running, all_done), 95);
        for status in [
            SmartBoostRunStatus::Completed,
            SmartBoostRunStatus::Cancelled,
            SmartBoostRunStatus::Failed,
        ] {
            assert_eq!(progress_for(status, all_done), 100);
        }
    }

    #[test]
    fn overall_status_matches_the_desktop_workflow_semantics() {
        assert_eq!(
            overall_status(
                false,
                SmartBoostStepStatus::Completed,
                SmartBoostStepStatus::Failed,
                SmartBoostStepStatus::Failed
            ),
            SmartBoostRunStatus::Completed
        );
        assert_eq!(
            overall_status(
                false,
                SmartBoostStepStatus::Failed,
                SmartBoostStepStatus::Failed,
                SmartBoostStepStatus::Busy
            ),
            SmartBoostRunStatus::Failed
        );
        assert_eq!(
            overall_status(
                true,
                SmartBoostStepStatus::Completed,
                SmartBoostStepStatus::Completed,
                SmartBoostStepStatus::Completed
            ),
            SmartBoostRunStatus::Cancelled
        );
    }

    #[test]
    fn result_aggregates_step_summaries_and_serializes_camel_case() {
        let result = assemble_result(
            SmartBoostRunStatus::Completed,
            memory_result(SmartBoostStepStatus::Completed, 1, Some(1024)),
            deep_result(SmartBoostStepStatus::Completed, 3, 2048),
            startup_result(SmartBoostStepStatus::Completed, 2),
            42,
        );
        assert_eq!(result.total_items, 6);
        assert_eq!(result.memory_freed_bytes, Some(1024));
        assert_eq!(result.deep_freed_bytes, 2048);
        assert_eq!(result.startup_items, 2);
        let value = serde_json::to_value(&result).expect("result serializes");
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["memoryFreedBytes"], 1024);
        assert_eq!(value["deepCleanup"]["releasedBytes"], 2048);
        assert_eq!(value["deepCleanup"]["ruleIds"][0], "rule");
        assert_eq!(value["startup"]["itemIds"][0], "item");
        assert_eq!(value["totalItems"], 6);
    }

    #[test]
    fn idle_snapshot_uses_the_documented_shape() {
        let snapshot = snapshot_from_state(&JobState::default());
        let value = serde_json::to_value(&snapshot).expect("snapshot serializes");
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["status"], "idle");
        assert_eq!(value["progress"], 0);
        assert_eq!(value["cancelRequested"], false);
        assert!(value["result"].is_null());
        assert_eq!(value["steps"]["deepCleanup"], "pending");
    }
}
