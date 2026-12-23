//! Privileged one-click boost execution. The service is a dependency leaf, so
//! it owns the native process primitives and reads the same embedded policy as
//! the user-mode fallback (compile-time shared source).
use crate::runtime::RequesterIdentity;
use kmastermgr_privileged_protocol::{BoostProcessCandidate, BoostRequest, BoostTaskStatus};
use serde::Deserialize;
use std::{
    collections::HashSet,
    mem::size_of,
    ptr::null_mut,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree, HANDLE},
    Security::{
        Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenSessionId, TokenUser,
        TOKEN_QUERY, TOKEN_USER,
    },
    System::{
        ProcessStatus::EmptyWorkingSet,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::{
            OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, TerminateProcess,
            WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
            PROCESS_TERMINATE,
        },
    },
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

const POLICY_SOURCE: &str = include_str!("../../../kmastermgr-core/rules/boost/policy.toml");

#[derive(Debug, Clone, Deserialize)]
struct MemoryPolicy {
    whitelist: Vec<String>,
    kernel_excluded: Vec<String>,
    min_working_set_mb: u64,
    max_processes: usize,
    timeout_seconds: u64,
    skip_foreground: bool,
}
#[derive(Debug, Clone, Deserialize)]
struct CleanupPolicy {
    never_kill: Vec<String>,
    min_working_set_mb: u64,
    max_processes: usize,
    timeout_seconds: u64,
    skip_foreground: bool,
}
#[derive(Debug, Deserialize)]
struct PolicySource {
    memory: MemoryPolicy,
    process_cleanup: CleanupPolicy,
}

fn policy() -> &'static PolicySource {
    static POLICY: OnceLock<PolicySource> = OnceLock::new();
    POLICY.get_or_init(|| {
        let policy: PolicySource = toml::from_str(POLICY_SOURCE)
            .unwrap_or_else(|error| panic!("embedded boost policy must be valid: {error}"));
        assert!(policy.memory.max_processes > 0 && policy.process_cleanup.max_processes > 0);
        policy
    })
}

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

struct Owner {
    sid: String,
    session: u32,
}
impl Owner {
    fn read(process: HANDLE) -> Option<Self> {
        unsafe {
            let mut token = null_mut();
            if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
                return None;
            }
            let token = Handle(token);
            let mut required = 0u32;
            GetTokenInformation(token.0, TokenUser, null_mut(), 0, &mut required);
            if !(size_of::<TOKEN_USER>() as u32..=65536).contains(&required) {
                return None;
            }
            let mut user = vec![0usize; (required as usize).div_ceil(size_of::<usize>())];
            if GetTokenInformation(
                token.0,
                TokenUser,
                user.as_mut_ptr().cast(),
                required,
                &mut required,
            ) == 0
            {
                return None;
            }
            let sid = (*(user.as_ptr().cast::<TOKEN_USER>())).User.Sid;
            let mut raw_sid = null_mut();
            if sid.is_null() || ConvertSidToStringSidW(sid, &mut raw_sid) == 0 || raw_sid.is_null()
            {
                return None;
            }
            let mut len = 0usize;
            while *raw_sid.add(len) != 0 {
                len += 1;
            }
            let sid = String::from_utf16_lossy(std::slice::from_raw_parts(raw_sid, len));
            LocalFree(raw_sid.cast());
            let mut session = 0u32;
            if GetTokenInformation(
                token.0,
                TokenSessionId,
                (&mut session as *mut u32).cast(),
                size_of::<u32>() as u32,
                &mut required,
            ) == 0
            {
                return None;
            }
            Some(Self { sid, session })
        }
    }
    fn matches(&self, target: &RequesterIdentity) -> bool {
        self.session == target.session_id && self.sid.eq_ignore_ascii_case(&target.user_sid)
    }
}

fn image_path(process: HANDLE) -> Option<String> {
    let mut buffer = vec![0u16; 32768];
    let mut length = buffer.len() as u32;
    if unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) } == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(&buffer[..length as usize]))
}
fn normalized_path(path: &str) -> String {
    path.strip_prefix(r"\\?\")
        .unwrap_or(path)
        .replace('/', r"\")
        .to_lowercase()
}
fn image_name(path: &str) -> String {
    normalized_path(path)
        .rsplit('\\')
        .next()
        .unwrap_or_default()
        .to_string()
}
fn foreground_pid() -> Option<u32> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    (pid != 0).then_some(pid)
}
fn lowered_names(names: &[String]) -> HashSet<String> {
    names.iter().map(|name| name.to_lowercase()).collect()
}
fn sorted_pids(system: &System) -> Vec<sysinfo::Pid> {
    let mut rows: Vec<(sysinfo::Pid, u64)> = system
        .processes()
        .iter()
        .map(|(pid, process)| (*pid, process.memory()))
        .collect();
    rows.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    rows.into_iter().map(|(pid, _)| pid).collect()
}
fn timeout_seconds(value: u64) -> u64 {
    if value == 0 {
        10
    } else {
        value
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MemoryStatus {
    load_percent: u8,
    available_bytes: u64,
}

fn memory_status() -> Option<MemoryStatus> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return None;
    }
    Some(MemoryStatus {
        load_percent: status.dwMemoryLoad.min(100) as u8,
        available_bytes: status.ullAvailPhys,
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct MemoryTrimStats {
    trimmed: u32,
    failed: u32,
    matched: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ProcessCleanupStats {
    matched: u32,
    terminated: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BoostRunSummary {
    pub status: BoostTaskStatus,
    pub before_memory_load_percent: Option<u8>,
    pub after_memory_load_percent: Option<u8>,
    pub before_available_bytes: Option<u64>,
    pub after_available_bytes: Option<u64>,
    pub total_observed_reduction_bytes: Option<u64>,
    pub memory_trimmed_processes: u32,
    pub memory_failed_processes: u32,
    pub process_matched_count: u32,
    pub processed_count: u32,
    pub duration_ms: u64,
    pub verified: bool,
    pub message: Option<String>,
}

fn trim_memory(
    target: &RequesterIdentity,
    policy: &MemoryPolicy,
) -> Result<MemoryTrimStats, String> {
    let excluded_names = lowered_names(&policy.whitelist)
        .into_iter()
        .chain(lowered_names(&policy.kernel_excluded))
        .collect::<HashSet<_>>();
    let foreground = if policy.skip_foreground {
        foreground_pid()
    } else {
        None
    };
    let started = Instant::now();
    let timeout = Duration::from_secs(timeout_seconds(policy.timeout_seconds));
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let min_bytes = policy.min_working_set_mb.saturating_mul(1024 * 1024);
    let current_pid = std::process::id();
    let mut stats = MemoryTrimStats::default();
    let mut excluded = 0u32;
    for pid in sorted_pids(&system) {
        if started.elapsed() > timeout {
            break;
        }
        let pid_value = pid.as_u32();
        if pid_value == current_pid || foreground == Some(pid_value) {
            excluded += 1;
            continue;
        }
        let working_set = system.process(pid).map(|p| p.memory()).unwrap_or(0);
        if working_set < min_bytes {
            continue;
        }
        if stats.trimmed >= policy.max_processes as u32 {
            break;
        }
        let handle = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                0,
                pid_value,
            )
        };
        if handle.is_null() {
            continue;
        }
        let process = Handle(handle);
        let Some(owner) = Owner::read(process.0) else {
            continue;
        };
        if !owner.matches(target) {
            continue;
        }
        let Some(path) = image_path(process.0) else {
            continue;
        };
        if excluded_names.contains(&image_name(&path)) {
            excluded += 1;
            continue;
        }
        stats.matched += 1;
        if unsafe { EmptyWorkingSet(process.0) } != 0 {
            stats.trimmed += 1;
        } else {
            stats.failed += 1;
        }
    }
    if stats.trimmed == 0 && excluded == 0 {
        return Err("no working sets could be reclaimed".into());
    }
    Ok(stats)
}

#[allow(clippy::too_many_arguments)]
fn candidate_is_eligible(
    pid: u32,
    name: &str,
    working_set_bytes: u64,
    excluded_names: &HashSet<String>,
    min_bytes: u64,
    current_pid: u32,
    foreground: Option<u32>,
    accepted: usize,
    max_processes: usize,
) -> bool {
    pid > 4
        && pid != current_pid
        && foreground != Some(pid)
        && working_set_bytes >= min_bytes
        && accepted < max_processes
        && !name.is_empty()
        && !excluded_names.contains(name)
}

fn collect_candidates(
    target: &RequesterIdentity,
    policy: &CleanupPolicy,
) -> Vec<BoostProcessCandidate> {
    let excluded_names = lowered_names(&policy.never_kill);
    let foreground = if policy.skip_foreground {
        foreground_pid()
    } else {
        None
    };
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let min_bytes = policy.min_working_set_mb.saturating_mul(1024 * 1024);
    let current_pid = std::process::id();
    let mut candidates = Vec::new();
    for pid in sorted_pids(&system) {
        if candidates.len() >= policy.max_processes {
            break;
        }
        let pid_value = pid.as_u32();
        if pid_value <= 4 || pid_value == current_pid || foreground == Some(pid_value) {
            continue;
        }
        let working_set = system.process(pid).map(|p| p.memory()).unwrap_or(0);
        if working_set < min_bytes {
            continue;
        }
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid_value) };
        if handle.is_null() {
            continue;
        }
        let process = Handle(handle);
        let Some(owner) = Owner::read(process.0) else {
            continue;
        };
        if !owner.matches(target) {
            continue;
        }
        let Some(path) = image_path(process.0) else {
            continue;
        };
        let name = image_name(&path);
        if !candidate_is_eligible(
            pid_value,
            &name,
            working_set,
            &excluded_names,
            min_bytes,
            current_pid,
            foreground,
            candidates.len(),
            policy.max_processes,
        ) {
            continue;
        }
        candidates.push(BoostProcessCandidate {
            pid: pid_value,
            name,
            working_set_bytes: working_set,
        });
    }
    candidates
}

pub(crate) fn preview(
    request: &BoostRequest,
    target: &RequesterIdentity,
) -> Vec<BoostProcessCandidate> {
    let policy = policy();
    if !request.preview || !request.process_cleanup || request.memory_release {
        return Vec::new();
    }
    collect_candidates(target, &policy.process_cleanup)
}

fn terminate_background(
    target: &RequesterIdentity,
    policy: &CleanupPolicy,
    selected_pids: &[u32],
) -> Result<ProcessCleanupStats, String> {
    let excluded_names = lowered_names(&policy.never_kill);
    let foreground = if policy.skip_foreground {
        foreground_pid()
    } else {
        None
    };
    let started = Instant::now();
    let timeout = Duration::from_secs(timeout_seconds(policy.timeout_seconds));
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let min_bytes = policy.min_working_set_mb.saturating_mul(1024 * 1024);
    let current_pid = std::process::id();
    let selected = selected_pids.iter().copied().collect::<HashSet<u32>>();
    let mut stats = ProcessCleanupStats::default();
    for pid in sorted_pids(&system) {
        if started.elapsed() > timeout {
            break;
        }
        let pid_value = pid.as_u32();
        if !selected.contains(&pid_value) {
            continue;
        }
        let working_set = system.process(pid).map(|p| p.memory()).unwrap_or(0);
        if !candidate_is_eligible(
            pid_value,
            "",
            working_set,
            &excluded_names,
            min_bytes,
            current_pid,
            foreground,
            stats.matched as usize,
            policy.max_processes,
        ) {
            continue;
        }
        let handle = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                0,
                pid_value,
            )
        };
        if handle.is_null() {
            continue;
        }
        let process = Handle(handle);
        let Some(owner) = Owner::read(process.0) else {
            continue;
        };
        if !owner.matches(target) {
            continue;
        }
        let Some(path) = image_path(process.0) else {
            continue;
        };
        let name = image_name(&path);
        if !candidate_is_eligible(
            pid_value,
            &name,
            working_set,
            &excluded_names,
            min_bytes,
            current_pid,
            foreground,
            stats.matched as usize,
            policy.max_processes,
        ) {
            continue;
        }
        stats.matched += 1;
        if unsafe { TerminateProcess(process.0, 1) } != 0 {
            unsafe { WaitForSingleObject(process.0, 3000) };
            stats.terminated += 1;
        }
    }
    Ok(stats)
}

fn empty_summary(status: BoostTaskStatus, message: &str, duration_ms: u64) -> BoostRunSummary {
    BoostRunSummary {
        status,
        before_memory_load_percent: None,
        after_memory_load_percent: None,
        before_available_bytes: None,
        after_available_bytes: None,
        total_observed_reduction_bytes: None,
        memory_trimmed_processes: 0,
        memory_failed_processes: 0,
        process_matched_count: 0,
        processed_count: 0,
        duration_ms,
        verified: false,
        message: Some(message.to_string()),
    }
}

pub(crate) fn run(request: &BoostRequest, target: &RequesterIdentity) -> BoostRunSummary {
    static EXECUTION: Mutex<()> = Mutex::new(());
    let started = Instant::now();
    if !request.memory_release && !request.process_cleanup {
        return empty_summary(
            BoostTaskStatus::Unsupported,
            "no boost step was requested",
            started.elapsed().as_millis() as u64,
        );
    }
    if request.preview {
        return empty_summary(
            BoostTaskStatus::Unsupported,
            "preview requests are handled before execution",
            started.elapsed().as_millis() as u64,
        );
    }
    let Ok(_guard) = EXECUTION.try_lock() else {
        return empty_summary(
            BoostTaskStatus::Busy,
            "another boost task is already running",
            started.elapsed().as_millis() as u64,
        );
    };
    let policy = policy();
    let before = request.memory_release.then(memory_status).flatten();
    let mut statuses = Vec::new();
    let mut memory_trimmed_processes = 0u32;
    let mut memory_failed_processes = 0u32;
    let mut message = None;
    if request.memory_release {
        match trim_memory(target, &policy.memory) {
            Ok(stats) => {
                memory_trimmed_processes = stats.trimmed;
                memory_failed_processes = stats.failed;
                super::diagnostics::info(format!(
                    "boost_memory_release matched={} trimmed={} failed={}",
                    stats.matched, stats.trimmed, stats.failed
                ));
                statuses.push(true);
                std::thread::sleep(Duration::from_millis(300));
            }
            Err(error) => {
                super::diagnostics::info(format!(
                    "boost_memory_release success=false error={error}"
                ));
                message = Some(error);
                statuses.push(false);
            }
        }
    }
    let mut process_matched_count = 0u32;
    let mut processed_count = 0u32;
    if request.process_cleanup {
        match terminate_background(target, &policy.process_cleanup, &request.selected_pids) {
            Ok(stats) => {
                process_matched_count = stats.matched;
                processed_count = stats.terminated;
                super::diagnostics::info(format!(
                    "boost_process_cleanup matched={} terminated={}",
                    stats.matched, stats.terminated
                ));
                if stats.matched == 0 {
                    message =
                        Some("process cleanup skipped: no matching background processes".into());
                    statuses.push(true);
                } else if stats.terminated == 0 {
                    message =
                        Some("process cleanup failed: no selected process was terminated".into());
                    statuses.push(false);
                } else {
                    statuses.push(true);
                }
            }
            Err(error) => {
                message = Some(error);
                statuses.push(false);
            }
        }
    }
    let after = request.memory_release.then(memory_status).flatten();
    let completed = statuses.iter().filter(|ok| **ok).count();
    let status = if statuses.is_empty() {
        BoostTaskStatus::Unsupported
    } else if completed == statuses.len() {
        BoostTaskStatus::Completed
    } else if completed > 0 {
        BoostTaskStatus::Partial
    } else {
        BoostTaskStatus::Failed
    };
    let observed = if request.memory_release {
        before
            .zip(after)
            .map(|(before, after)| after.available_bytes.saturating_sub(before.available_bytes))
    } else {
        None
    };
    let verified = if request.memory_release {
        before.is_some()
            && after.is_some()
            && matches!(
                status,
                BoostTaskStatus::Completed | BoostTaskStatus::Partial | BoostTaskStatus::Failed
            )
    } else {
        status == BoostTaskStatus::Completed
    };
    BoostRunSummary {
        status,
        before_memory_load_percent: before.map(|value| value.load_percent),
        after_memory_load_percent: after.map(|value| value.load_percent),
        before_available_bytes: before.map(|value| value.available_bytes),
        after_available_bytes: after.map(|value| value.available_bytes),
        total_observed_reduction_bytes: observed,
        memory_trimmed_processes,
        memory_failed_processes,
        process_matched_count,
        processed_count,
        duration_ms: started.elapsed().as_millis() as u64,
        verified,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_policy_matches_critical_protections() {
        let policy = policy();
        assert!(policy.memory.whitelist.contains(&"lsass.exe".to_string()));
        assert!(policy
            .process_cleanup
            .never_kill
            .contains(&"winlogon.exe".to_string()));
        assert_eq!(policy.memory.min_working_set_mb, 20);
        assert_eq!(policy.process_cleanup.max_processes, 40);
    }

    #[test]
    fn empty_request_is_unsupported_without_touching_processes() {
        let summary = run(
            &BoostRequest {
                memory_release: false,
                process_cleanup: false,
                preview: false,
                selected_pids: Vec::new(),
            },
            &RequesterIdentity {
                user_sid: "S-1-5-21-1".into(),
                session_id: 1,
            },
        );
        assert_eq!(summary.status, BoostTaskStatus::Unsupported);
        assert_eq!(summary.processed_count, 0);
        assert_eq!(summary.total_observed_reduction_bytes, None);
        assert_eq!(summary.before_memory_load_percent, None);
        assert_eq!(summary.after_memory_load_percent, None);
        assert_eq!(summary.memory_trimmed_processes, 0);
        assert_eq!(summary.memory_failed_processes, 0);
        assert_eq!(summary.process_matched_count, 0);
        assert!(!summary.verified);
        assert!(summary.message.is_some());
    }

    #[test]
    fn candidate_filter_rejects_protected_small_and_unselected_processes() {
        let excluded = lowered_names(&["lsass.exe".to_string(), "system".to_string()]);
        let min_bytes = 20 * 1024 * 1024;
        assert!(candidate_is_eligible(
            100,
            "demo.exe",
            min_bytes,
            &excluded,
            min_bytes,
            10,
            Some(99),
            0,
            40,
        ));
        for (pid, name, working_set, accepted) in [
            (4, "demo.exe", min_bytes, 0),
            (10, "demo.exe", min_bytes, 0),
            (100, "demo.exe", min_bytes, 0),
            (100, "lsass.exe", min_bytes, 0),
            (100, "", min_bytes, 0),
            (100, "demo.exe", min_bytes - 1, 0),
            (100, "demo.exe", min_bytes, 40),
        ] {
            let foreground =
                if pid == 100 && accepted == 0 && working_set == min_bytes && name == "demo.exe" {
                    Some(100)
                } else {
                    Some(99)
                };
            assert!(!candidate_is_eligible(
                pid,
                name,
                working_set,
                &excluded,
                min_bytes,
                10,
                foreground,
                accepted,
                40,
            ));
        }
    }

    #[test]
    fn invalid_preview_requests_return_no_candidates_without_scanning() {
        let target = RequesterIdentity {
            user_sid: "S-1-5-21-1".into(),
            session_id: 1,
        };
        for request in [
            BoostRequest {
                memory_release: false,
                process_cleanup: false,
                preview: true,
                selected_pids: Vec::new(),
            },
            BoostRequest {
                memory_release: true,
                process_cleanup: true,
                preview: true,
                selected_pids: Vec::new(),
            },
            BoostRequest {
                memory_release: false,
                process_cleanup: true,
                preview: false,
                selected_pids: Vec::new(),
            },
        ] {
            assert!(preview(&request, &target).is_empty());
        }
    }
}
