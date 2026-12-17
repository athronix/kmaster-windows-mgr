//! Privileged one-click boost execution. The service is a dependency leaf, so
//! it owns the native process primitives and reads the same embedded policy as
//! the user-mode fallback (compile-time shared source).
use crate::runtime::RequesterIdentity;
use mangodisk_privileged_protocol::{BoostRequest, BoostTaskStatus};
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

const POLICY_SOURCE: &str = include_str!("../../../mangodisk-core/rules/boost/policy.toml");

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
            let sid =
                String::from_utf16_lossy(std::slice::from_raw_parts(raw_sid, len));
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
fn available_physical_bytes() -> Option<u64> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        None
    } else {
        Some(status.ullAvailPhys)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BoostRunSummary {
    pub status: BoostTaskStatus,
    pub total_observed_reduction_bytes: Option<u64>,
    pub processed_count: u32,
}

fn trim_memory(target: &RequesterIdentity, policy: &MemoryPolicy) -> Result<(), String> {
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
    let mut completed = 0u32;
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
        if completed >= policy.max_processes as u32 {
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
        if unsafe { EmptyWorkingSet(process.0) } != 0 {
            completed += 1;
        }
    }
    if completed == 0 && excluded == 0 {
        return Err("no working sets could be reclaimed".into());
    }
    Ok(())
}

fn terminate_background(
    target: &RequesterIdentity,
    policy: &CleanupPolicy,
) -> Result<u32, String> {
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
    let mut matched = 0u32;
    let mut terminated = 0u32;
    for pid in sorted_pids(&system) {
        if started.elapsed() > timeout {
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
        if matched >= policy.max_processes as u32 {
            break;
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
        if name.is_empty() || excluded_names.contains(&name) {
            continue;
        }
        matched += 1;
        if unsafe { TerminateProcess(process.0, 1) } != 0 {
            unsafe { WaitForSingleObject(process.0, 3000) };
            terminated += 1;
        }
    }
    Ok(terminated)
}

pub(crate) fn run(request: &BoostRequest, target: &RequesterIdentity) -> BoostRunSummary {
    static EXECUTION: Mutex<()> = Mutex::new(());
    if !request.memory_release && !request.process_cleanup {
        return BoostRunSummary {
            status: BoostTaskStatus::Unsupported,
            total_observed_reduction_bytes: None,
            processed_count: 0,
        };
    }
    let Ok(_guard) = EXECUTION.try_lock() else {
        return BoostRunSummary {
            status: BoostTaskStatus::Busy,
            total_observed_reduction_bytes: None,
            processed_count: 0,
        };
    };
    let policy = policy();
    let before = available_physical_bytes();
    let mut statuses = Vec::new();
    if request.memory_release {
        let result = trim_memory(target, &policy.memory);
        super::diagnostics::info(format!(
            "boost_memory_release success={}",
            result.is_ok()
        ));
        statuses.push(result.is_ok());
        if result.is_ok() {
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    let mut processed_count = 0u32;
    if request.process_cleanup {
        match terminate_background(target, &policy.process_cleanup) {
            Ok(count) => {
                processed_count = count;
                super::diagnostics::info(format!("boost_process_cleanup terminated={count}"));
                statuses.push(true);
            }
            Err(_) => statuses.push(false),
        }
    }
    let after = available_physical_bytes();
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
            .map(|(before, after)| after.saturating_sub(before))
    } else {
        None
    };
    BoostRunSummary {
        status,
        total_observed_reduction_bytes: observed,
        processed_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_policy_matches_critical_protections() {
        let policy = policy();
        assert!(policy.memory.whitelist.contains(&"lsass.exe".to_string()));
        assert!(policy.process_cleanup.never_kill.contains(&"winlogon.exe".to_string()));
        assert_eq!(policy.memory.min_working_set_mb, 20);
        assert_eq!(policy.process_cleanup.max_processes, 40);
    }

    #[test]
    fn empty_request_is_unsupported_without_touching_processes() {
        let summary = run(
            &BoostRequest {
                memory_release: false,
                process_cleanup: false,
            },
            &RequesterIdentity {
                user_sid: "S-1-5-21-1".into(),
                session_id: 1,
            },
        );
        assert_eq!(summary.status, BoostTaskStatus::Unsupported);
        assert_eq!(summary.processed_count, 0);
    }
}
