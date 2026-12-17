use crate::{PlatformError, PlatformResult};
use std::{
    collections::{BTreeMap, HashSet},
    mem::{size_of, size_of_val},
    ptr::null_mut,
    time::{Duration, Instant},
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, LocalFree, WAIT_OBJECT_0, HANDLE},
    Security::{
        Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenSessionId, TokenUser,
        TOKEN_QUERY, TOKEN_USER,
    },
    System::{
        ProcessStatus::EmptyWorkingSet,
        Threading::{
            GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW,
            TerminateProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SET_QUOTA, PROCESS_TERMINATE,
        },
    },
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

// TOKEN_USER contains a pointer into this aligned allocation. Keep the allocation
// alive while comparing SIDs; reading the opened handle also closes the PID-reuse race.
#[derive(Debug)]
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
            let mut required = 0;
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
            let mut sid_len = 0;
            while *raw_sid.add(sid_len) != 0 {
                sid_len += 1;
            }
            let sid = String::from_utf16_lossy(std::slice::from_raw_parts(raw_sid, sid_len));
            LocalFree(raw_sid.cast());
            let mut session = 0u32;
            if GetTokenInformation(
                token.0,
                TokenSessionId,
                (&mut session as *mut u32).cast(),
                size_of_val(&session) as u32,
                &mut required,
            ) == 0
            {
                return None;
            }
            Some(Self { sid, session })
        }
    }
    fn matches(&self, other: &Self) -> bool {
        self.session == other.session && self.sid.eq_ignore_ascii_case(&other.sid)
    }
    fn matches_target(&self, target: &super::ProcessOwnerTarget) -> bool {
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
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    }
    (pid != 0).then_some(pid)
}

fn foreground_path() -> Option<String> {
    let pid = foreground_pid()?;
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    image_path(Handle(handle).0).map(|path| normalized_path(&path))
}

fn lowered_names(names: &[String]) -> HashSet<String> {
    names.iter().map(|name| name.to_lowercase()).collect()
}

fn sorted_pids_by_working_set(system: &System) -> Vec<sysinfo::Pid> {
    let mut processes: Vec<(sysinfo::Pid, u64)> = system
        .processes()
        .iter()
        .map(|(pid, process)| (*pid, process.memory()))
        .collect();
    processes.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    processes.into_iter().map(|(pid, _)| pid).collect()
}

fn timeout_seconds(value: u64) -> u64 {
    if value == 0 {
        10
    } else {
        value
    }
}

pub(super) fn release(options: &super::ReleaseOptions) -> PlatformResult<()> {
    let mut excluded: HashSet<String> = options
        .excluded_paths
        .iter()
        .map(|p| normalized_path(p))
        .collect();
    let excluded_names = lowered_names(&options.excluded_names);
    let foreground_pid = if options.skip_foreground {
        let path = foreground_path().ok_or_else(|| {
            PlatformError::operation_failed(
                "foreground application identity unavailable; automatic release skipped",
            )
        })?;
        log::info!(
            "memory_release_foreground_excluded path={}",
            crate::diagnostics::text(&path)
        );
        excluded.insert(path);
        foreground_pid()
    } else {
        None
    };
    let owner = Owner::read(unsafe { GetCurrentProcess() }).ok_or_else(|| {
        PlatformError::operation_failed("memory reclamation identity is unavailable")
    })?;
    let started = Instant::now();
    let timeout = Duration::from_secs(timeout_seconds(options.timeout_seconds));
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let total = system.processes().len();
    let ordered = if options.min_working_set_bytes > 0 || options.max_processes > 0 {
        sorted_pids_by_working_set(&system)
    } else {
        system.processes().keys().copied().collect()
    };
    let mut completed = 0u32;
    let mut excluded_count = 0u32;
    let mut excluded_images = BTreeMap::<String, u32>::new();
    let mut identity_unavailable = 0u32;
    let mut open_failed = 0u32;
    let mut owner_unavailable = 0u32;
    let mut owner_mismatch = 0u32;
    let mut trim_failed = 0u32;
    let mut below_threshold = 0u32;
    let mut limit_reached = false;
    let mut last_error = 0u32;
    let mut timed_out = false;
    let current_pid = std::process::id();
    for pid in ordered {
        if started.elapsed() > timeout {
            timed_out = true;
            break;
        }
        if pid.as_u32() == current_pid {
            continue;
        }
        if options.max_processes > 0 && (completed + trim_failed) as usize >= options.max_processes
        {
            limit_reached = true;
            break;
        }
        if options.min_working_set_bytes > 0 {
            let working_set = system
                .process(pid)
                .map(|process| process.memory())
                .unwrap_or(0);
            if working_set < options.min_working_set_bytes {
                below_threshold += 1;
                continue;
            }
        }
        let handle = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                0,
                pid.as_u32(),
            )
        };
        if handle.is_null() {
            open_failed += 1;
            last_error = unsafe { GetLastError() };
            continue;
        }
        let process = Handle(handle);
        // Never elevate, alter quotas, or terminate processes. Other users and sessions
        // are excluded even when KMaster itself happens to run with administrator rights.
        let Some(other) = Owner::read(process.0) else {
            owner_unavailable += 1;
            continue;
        };
        let authorized = match &options.target {
            Some(target) => other.matches_target(target),
            None => owner.matches(&other),
        };
        if !authorized {
            owner_mismatch += 1;
            continue;
        }
        // Query the opened handle instead of trusting a potentially stale PID snapshot.
        // Exclude every process using the same image; PID changes do not invalidate a rule.
        let path = image_path(process.0);
        if (!excluded.is_empty() || !excluded_names.is_empty()) && path.is_none() {
            identity_unavailable += 1;
            log::debug!(
                "memory_release_skipped pid={} reason=image_unavailable code={}",
                pid.as_u32(),
                unsafe { GetLastError() }
            );
            continue;
        }
        if let Some(path) = &path {
            let normalized = normalized_path(path);
            if excluded.contains(&normalized)
                || excluded_names.contains(&image_name(&normalized))
                || foreground_pid == Some(pid.as_u32())
            {
                excluded_count += 1;
                *excluded_images.entry(path.clone()).or_default() += 1;
                continue;
            }
        }
        if unsafe { EmptyWorkingSet(process.0) } != 0 {
            completed += 1;
        } else {
            trim_failed += 1;
            last_error = unsafe { GetLastError() };
            if trim_failed <= 8 {
                log::warn!(
                    "memory_release_process_failed stage=trim pid={} path={} code={last_error}",
                    pid.as_u32(),
                    crate::diagnostics::text(&path.as_deref().unwrap_or_default())
                );
            }
        }
    }
    for (path, count) in excluded_images {
        log::info!(
            "memory_release_excluded path={} process_count={count}",
            crate::diagnostics::text(&path)
        );
    }
    log::info!(
        "memory_native_reclaim method=working_sets total={total} completed={completed} excluded={excluded_count} below_threshold={below_threshold} identity_unavailable={identity_unavailable} open_failed={open_failed} owner_unavailable={owner_unavailable} owner_mismatch={owner_mismatch} trim_failed={trim_failed} limit_reached={limit_reached} timed_out={timed_out} last_error={last_error} elapsed_ms={}",
        started.elapsed().as_millis()
    );
    if completed == 0 && excluded_count == 0 {
        return Err(PlatformError::operation_failed(
            "no working sets could be reclaimed",
        ));
    }
    Ok(())
}

pub(super) fn terminate_processes(
    options: &super::ProcessCleanupOptions,
) -> PlatformResult<super::ProcessCleanupSummary> {
    let excluded_names = lowered_names(&options.excluded_names);
    let current_pid = std::process::id();
    let foreground_pid = if options.skip_foreground {
        let pid = foreground_pid().ok_or_else(|| {
            PlatformError::operation_failed(
                "foreground application identity unavailable; process cleanup skipped",
            )
        })?;
        Some(pid)
    } else {
        None
    };
    let owner = Owner::read(unsafe { GetCurrentProcess() }).ok_or_else(|| {
        PlatformError::operation_failed("process cleanup identity is unavailable")
    })?;
    let started = Instant::now();
    let timeout = Duration::from_secs(options.timeout());
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let ordered = sorted_pids_by_working_set(&system);
    let total = ordered.len();
    let mut summary = super::ProcessCleanupSummary::default();
    let mut timed_out = false;
    let mut skipped_foreground = 0u32;
    let mut skipped_protected = 0u32;
    let mut skipped_system = 0u32;
    let mut owner_mismatch = 0u32;
    let mut identity_unavailable = 0u32;
    let mut open_failed = 0u32;
    let mut below_threshold = 0u32;
    let mut last_error = 0u32;
    for pid in ordered {
        if started.elapsed() > timeout {
            timed_out = true;
            break;
        }
        let pid_value = pid.as_u32();
        if pid_value <= 4 || pid_value == current_pid {
            summary.skipped += 1;
            skipped_system += 1;
            continue;
        }
        if foreground_pid == Some(pid_value) {
            summary.skipped += 1;
            skipped_foreground += 1;
            continue;
        }
        if options.min_working_set_bytes > 0 {
            let working_set = system
                .process(pid)
                .map(|process| process.memory())
                .unwrap_or(0);
            if working_set < options.min_working_set_bytes {
                below_threshold += 1;
                continue;
            }
        }
        if options.max_processes > 0 && summary.matched as usize >= options.max_processes {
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
            open_failed += 1;
            last_error = unsafe { GetLastError() };
            continue;
        }
        let process = Handle(handle);
        let Some(other) = Owner::read(process.0) else {
            identity_unavailable += 1;
            continue;
        };
        let authorized = match &options.target {
            Some(target) => other.matches_target(target),
            None => owner.matches(&other),
        };
        if !authorized {
            owner_mismatch += 1;
            continue;
        }
        // Never terminate an image that cannot be identified reliably.
        let Some(path) = image_path(process.0) else {
            identity_unavailable += 1;
            continue;
        };
        let name = image_name(&path);
        if excluded_names.contains(&name) || name.is_empty() {
            summary.skipped += 1;
            skipped_protected += 1;
            continue;
        }
        summary.matched += 1;
        let terminated = unsafe { TerminateProcess(process.0, 1) } != 0;
        if terminated {
            // Wait briefly so the caller observes the freed working set reproducibly.
            let wait = unsafe { WaitForSingleObject(process.0, 3000) };
            if wait != WAIT_OBJECT_0 {
                log::debug!(
                    "boost_process_wait_incomplete pid={} name={} wait={wait}",
                    pid_value,
                    crate::diagnostics::text(&name)
                );
            }
            summary.terminated += 1;
            log::info!(
                "boost_process_terminated pid={} name={}",
                pid_value,
                crate::diagnostics::text(&name)
            );
        } else {
            summary.failed += 1;
            last_error = unsafe { GetLastError() };
            log::warn!(
                "boost_process_cleanup_failed pid={} name={} code={last_error}",
                pid_value,
                crate::diagnostics::text(&name)
            );
        }
    }
    log::info!(
        "boost_process_cleanup total={total} matched={} terminated={} failed={} skipped={} below_threshold={below_threshold} skipped_protected={skipped_protected} skipped_foreground={skipped_foreground} skipped_system={skipped_system} owner_mismatch={owner_mismatch} identity_unavailable={identity_unavailable} open_failed={open_failed} timed_out={timed_out} last_error={last_error} elapsed_ms={}",
        summary.matched,
        summary.terminated,
        summary.failed,
        summary.skipped,
        started.elapsed().as_millis()
    );
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_process_identity_matches_only_the_same_session() {
        let owner =
            Owner::read(unsafe { GetCurrentProcess() }).expect("current token must be readable");
        let mut other = Owner::read(unsafe { GetCurrentProcess() }).unwrap();
        assert!(owner.matches(&other));
        other.session = other.session.wrapping_add(1);
        assert!(!owner.matches(&other));
        assert!(Owner::read(null_mut()).is_none());
    }
    #[test]
    fn different_user_sids_are_excluded_even_in_the_same_session() {
        let owner = Owner {
            sid: "S-1-5-18".into(),
            session: 1,
        };
        let service = Owner {
            sid: "S-1-5-19".into(),
            session: 1,
        };
        assert!(owner.matches(&owner));
        assert!(!owner.matches(&service));
        assert!(owner.matches_target(&super::super::ProcessOwnerTarget {
            user_sid: "s-1-5-18".into(),
            session_id: 1,
        }));
    }

    #[test]
    fn opened_process_image_matches_exclusion_across_case_and_prefix() {
        let path = image_path(unsafe { GetCurrentProcess() }).expect("image path available");
        assert_eq!(
            normalized_path(&path),
            normalized_path(&path.to_uppercase())
        );
        assert_eq!(
            normalized_path(r"\\?\C:\Apps\Code.exe"),
            normalized_path(r"c:\apps\code.exe")
        );
        assert_ne!(
            normalized_path(r"C:\App1\Code.exe"),
            normalized_path(r"C:\App2\Code.exe")
        );
        assert_eq!(image_name(r"\\?\C:\Apps\Code.exe"), "code.exe");
    }

    #[test]
    fn policy_names_are_matched_case_insensitively() {
        let names = lowered_names(&["LSASS.EXE".to_string(), "svchost.exe".to_string()]);
        assert!(names.contains(&image_name(r"C:\Windows\System32\lsass.exe")));
        assert!(!names.contains(&image_name(r"C:\Windows\System32\cmd.exe")));
    }

    #[test]
    fn native_working_set_api_can_trim_this_test_process() {
        assert_ne!(unsafe { EmptyWorkingSet(GetCurrentProcess()) }, 0);
    }
}
