//! One-shot elevated deep-cleanup execution through the authenticated elevation broker.
//!
//! The helper accepts only typed cleanup requests (rule IDs, source selections and
//! exclusions) and re-validates every path inside Core. It never accepts arbitrary
//! deletion paths from the WebView or runs as a persistent service.
#![cfg(windows)]

use kmastermgr_core::{
    configure_application_paths, ApplicationPaths, CleanupRequest, CleanupResult, CleanupService,
    CleanupSourceSelection, CoreError, CoreErrorCode, CoreResult, ScanExclusionOptions,
    ScanNameExclusion,
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    ptr,
    sync::{Mutex, OnceLock},
};
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{CreateEventW, OpenEventW, OpenProcess, SetEvent, WaitForSingleObject},
};

pub const PROTOCOL: &str = "kmastermgr-cleanup-helper-v1";
const FLAG: &str = "--kmastermgr-cleanup-helper-v1";
const MAX_MESSAGE_BYTES: u64 = 8 * 1024 * 1024;
const HELPER_SUCCESS_EXIT_CODE: i32 = 0;
const HELPER_FAILURE_EXIT_CODE: i32 = 70;
const SYNCHRONIZE_ACCESS: u32 = 0x0010_0000;

static ACTIVE_CANCEL_EVENT: OnceLock<Mutex<Option<usize>>> = OnceLock::new();

struct CancelEventGuard;
impl Drop for CancelEventGuard {
    fn drop(&mut self) {
        let slot = ACTIVE_CANCEL_EVENT.get_or_init(|| Mutex::new(None));
        if let Ok(mut current) = slot.lock() {
            if let Some(raw) = current.take() {
                unsafe { CloseHandle(raw as HANDLE) };
            }
        }
    }
}

struct CancellationHandle(HANDLE);
impl Drop for CancellationHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum HelperErrorCode {
    Cancelled,
    InvalidInput,
    OperationFailed,
}

impl From<CoreErrorCode> for HelperErrorCode {
    fn from(code: CoreErrorCode) -> Self {
        match code {
            CoreErrorCode::OperationCancelled => Self::Cancelled,
            CoreErrorCode::InvalidInput => Self::InvalidInput,
            _ => Self::OperationFailed,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HelperRequest {
    protocol: String,
    nonce: String,
    rule_ids: Vec<String>,
    #[serde(default)]
    source_selections: Vec<CleanupSourceSelection>,
    #[serde(default)]
    excluded_paths: Vec<String>,
    #[serde(default)]
    excluded_names: Vec<ScanNameExclusion>,
    operation_id: String,
    application_identifier: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HelperResponse {
    protocol: String,
    nonce: String,
    result: Option<CleanupResult>,
    error_code: Option<HelperErrorCode>,
}

pub enum CleanupHelperOutcome {
    Completed(Box<CleanupResult>),
    Fallback,
    Cancelled,
}

/// Runs the elevated cleanup helper before Tauri initializes.
pub fn run_cleanup_helper_mode<I>(arguments: I) -> Option<i32>
where
    I: IntoIterator<Item = OsString>,
{
    let arguments = arguments.into_iter().collect::<Vec<_>>();
    if arguments.get(1).and_then(|value| value.to_str()) != Some(FLAG) {
        return None;
    }
    let code = match execute_helper(&arguments) {
        Ok(()) => HELPER_SUCCESS_EXIT_CODE,
        Err(_) => HELPER_FAILURE_EXIT_CODE,
    };
    Some(code)
}

/// Signals the active elevated cleanup helper, if any, to cancel its Core execution.
pub fn cancel() {
    if let Some(slot) = ACTIVE_CANCEL_EVENT.get() {
        if let Ok(current) = slot.lock() {
            if let Some(raw) = *current {
                unsafe { SetEvent(raw as HANDLE) };
            }
        }
    }
}

/// Executes a standard deep-cleanup request with elevated permissions while preserving
/// the existing Core validation, protected paths, exclusions and verification.
pub fn execute_with_privileges(
    rule_ids: &[String],
    source_selections: &[CleanupSourceSelection],
    excluded_paths: &[String],
    excluded_names: &[ScanNameExclusion],
    operation_id: &str,
    application_identifier: &str,
) -> CoreResult<CleanupHelperOutcome> {
    let nonce = Uuid::new_v4().simple().to_string();
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let directory = std::env::temp_dir();
    if !directory.is_absolute() {
        return Ok(CleanupHelperOutcome::Fallback);
    }
    let request_path = directory.join(format!("kmastermgr-cleanup-{nonce}.request.json"));
    let response_path = directory.join(format!("kmastermgr-cleanup-{nonce}.response.json"));
    let request = HelperRequest {
        protocol: PROTOCOL.to_owned(),
        nonce: nonce.clone(),
        rule_ids: rule_ids.to_vec(),
        source_selections: source_selections.to_vec(),
        excluded_paths: excluded_paths.to_vec(),
        excluded_names: excluded_names.to_vec(),
        operation_id: operation_id.to_owned(),
        application_identifier: application_identifier.to_owned(),
    };
    let (digest, event) = match prepare_request(&request_path, &request, &token) {
        Ok(value) => value,
        Err(_) => return Ok(CleanupHelperOutcome::Fallback),
    };
    let _guard = CancelEventGuard;
    {
        let slot = ACTIVE_CANCEL_EVENT.get_or_init(|| Mutex::new(None));
        if let Ok(mut current) = slot.lock() {
            *current = Some(event.0 as usize);
        }
    }
    let launch = kmastermgr_platform::launch_cleanup_helper(
        request_path.clone(),
        response_path.clone(),
        digest,
        token,
        std::process::id(),
    );
    let response = match launch {
        Ok(()) => read_response(&response_path, &nonce),
        Err(error) => {
            let _ = fs::remove_file(&request_path);
            let _ = fs::remove_file(&response_path);
            if error.mutation_state() == kmastermgr_platform::PlatformMutationState::NotAttempted {
                log::info!(
                    "cleanup_helper_unavailable reason={:?} falling_back_to_local=true",
                    error.code()
                );
                return Ok(CleanupHelperOutcome::Fallback);
            }
            return Err(CoreError::operation_failed(
                "elevated cleanup helper did not report a confirmed result",
            )
            .with_possible_side_effects());
        }
    };
    let _ = fs::remove_file(&request_path);
    let _ = fs::remove_file(&response_path);
    match response {
        Ok(HelperResponse {
            result: Some(result),
            error_code: None,
            ..
        }) => Ok(CleanupHelperOutcome::Completed(Box::new(result))),
        Ok(HelperResponse {
            error_code: Some(HelperErrorCode::Cancelled),
            ..
        }) => Ok(CleanupHelperOutcome::Cancelled),
        _ => Err(CoreError::operation_failed(
            "elevated cleanup helper failed to execute the cleanup plan",
        )
        .with_possible_side_effects()),
    }
}

fn execute_helper(arguments: &[OsString]) -> Result<(), String> {
    if arguments.len() != 7 {
        return Err("cleanup helper argument count is invalid".into());
    }
    let request_path = PathBuf::from(&arguments[2]);
    let response_path = PathBuf::from(&arguments[3]);
    let digest = arguments[4]
        .to_str()
        .filter(|value| valid_hex(value, 64))
        .ok_or_else(|| "cleanup helper digest is invalid".to_string())?;
    let token = arguments[5]
        .to_str()
        .filter(|value| valid_hex(value, 64))
        .ok_or_else(|| "cleanup helper token is invalid".to_string())?;
    let parent_pid = arguments[6]
        .to_str()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value != 0)
        .ok_or_else(|| "cleanup helper parent process is invalid".to_string())?;
    if !request_path.is_absolute()
        || !response_path.is_absolute()
        || request_path == response_path
        || request_path.parent() != response_path.parent()
    {
        return Err("cleanup helper paths are invalid".into());
    }
    let bytes = read_bounded(&request_path, MAX_MESSAGE_BYTES)?;
    if blake3::hash(&bytes).to_hex().as_str() != digest {
        return Err("cleanup helper request integrity check failed".into());
    }
    let request: HelperRequest = serde_json::from_slice(&bytes)
        .map_err(|_| "cleanup helper request is invalid".to_string())?;
    if request.protocol != PROTOCOL
        || request.nonce.is_empty()
        || request.nonce.len() > 64
        || request.operation_id.trim().is_empty()
        || request.application_identifier.is_empty()
        || request.application_identifier.len() > 128
        || request.application_identifier.contains(['/', '\\'])
        || matches!(request.application_identifier.as_str(), "." | "..")
    {
        return Err("cleanup helper request header is invalid".into());
    }
    let expected_request = request_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == format!("kmastermgr-cleanup-{}.request.json", request.nonce));
    let expected_response = response_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == format!("kmastermgr-cleanup-{}.response.json", request.nonce));
    if !expected_request || !expected_response {
        return Err("cleanup helper message paths do not match the request nonce".into());
    }
    let event = open_cancel_event(token)?;
    let parent = unsafe { OpenProcess(SYNCHRONIZE_ACCESS, 0, parent_pid) };
    let parent = (!parent.is_null()).then(|| CancellationHandle(parent));
    let response = run_helper_request(request, &event, parent.as_ref());
    let bytes = serde_json::to_vec(&response).map_err(|_| "serialize cleanup response failed")?;
    write_bounded(&response_path, &bytes)?;
    Ok(())
}

fn run_helper_request(
    request: HelperRequest,
    event: &CancellationHandle,
    parent: Option<&CancellationHandle>,
) -> HelperResponse {
    let cancelled = || -> bool {
        let event_signalled = unsafe { WaitForSingleObject(event.0, 0) } == WAIT_OBJECT_0;
        let parent_exited = parent.is_some_and(|parent| {
            let status = unsafe { WaitForSingleObject(parent.0, 0) };
            status != WAIT_TIMEOUT
        });
        event_signalled || parent_exited
    };
    if let Ok(directories) =
        kmastermgr_platform::application_directories(&request.application_identifier)
    {
        if let Ok(paths) = ApplicationPaths::from_base_directories(
            directories.local_data_directory,
            directories.cache_directory,
        ) {
            let _ = configure_application_paths(paths);
        }
    }
    let cleanup = CleanupRequest {
        rule_ids: request.rule_ids,
        dry_run: false,
        project_roots: Vec::new(),
        source_selections: request.source_selections,
    };
    let excluded = ScanExclusionOptions {
        paths: request.excluded_paths,
        names: request.excluded_names,
    };
    let result = CleanupService::execute_deep_cleanup_step_with_exclusions_and_progress(
        cleanup,
        request.operation_id,
        excluded,
        |_| {
            if cancelled() {
                CleanupService::cancel();
            }
        },
    );
    match result {
        Ok(result) => HelperResponse {
            protocol: PROTOCOL.to_owned(),
            nonce: request.nonce,
            result: Some(result),
            error_code: None,
        },
        Err(error) => {
            CleanupService::cancel();
            HelperResponse {
                protocol: PROTOCOL.to_owned(),
                nonce: request.nonce,
                result: None,
                error_code: Some(error.code().into()),
            }
        }
    }
}

fn prepare_request(
    path: &Path,
    request: &HelperRequest,
    token: &str,
) -> Result<(String, CancellationHandle), String> {
    let bytes = serde_json::to_vec(request).map_err(|_| "serialize cleanup request failed")?;
    let digest = blake3::hash(&bytes).to_hex().to_string();
    write_bounded(path, &bytes)?;
    let name = format!("Local\\KMaster-Cleanup-{token}");
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let event = unsafe { CreateEventW(ptr::null(), 1, 0, wide.as_ptr()) };
    if event.is_null() {
        let _ = fs::remove_file(path);
        return Err("create cleanup cancellation event failed".into());
    }
    Ok((digest, CancellationHandle(event)))
}

fn open_cancel_event(token: &str) -> Result<CancellationHandle, String> {
    let name = format!("Local\\KMaster-Cleanup-{token}");
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let event = unsafe { OpenEventW(SYNCHRONIZE_ACCESS, 0, wide.as_ptr()) };
    if event.is_null() {
        return Err("open cleanup cancellation event failed".into());
    }
    Ok(CancellationHandle(event))
}

fn read_response(path: &Path, nonce: &str) -> CoreResult<HelperResponse> {
    let bytes = read_bounded(path, MAX_MESSAGE_BYTES)
        .map_err(|_| CoreError::operation_failed("read elevated cleanup response failed"))?;
    let response: HelperResponse = serde_json::from_slice(&bytes)
        .map_err(|_| CoreError::operation_failed("parse elevated cleanup response failed"))?;
    if response.protocol != PROTOCOL || response.nonce != nonce {
        return Err(
            CoreError::operation_failed("elevated cleanup response correlation failed")
                .with_possible_side_effects(),
        );
    }
    Ok(response)
}

fn write_bounded(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_MESSAGE_BYTES {
        return Err("cleanup helper message is too large".into());
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("create cleanup helper message failed: {error}"))?;
    file.write_all(bytes)
        .and_then(|()| file.flush())
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("write cleanup helper message failed: {error}"))
}

fn read_bounded(path: &Path, maximum: u64) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("inspect cleanup helper message failed: {error}"))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > maximum {
        return Err("cleanup helper message file is invalid".into());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    fs::File::open(path)
        .map_err(|error| format!("open cleanup helper message failed: {error}"))?
        .take(maximum + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read cleanup helper message failed: {error}"))?;
    if bytes.len() as u64 > maximum {
        return Err("cleanup helper message is too large".into());
    }
    Ok(bytes)
}

fn valid_hex(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_matches_platform_constant() {
        assert_eq!(FLAG, kmastermgr_platform::CLEANUP_HELPER_FLAG);
    }

    #[test]
    fn normal_launch_does_not_enter_cleanup_helper_mode() {
        assert!(run_cleanup_helper_mode([OsString::from("KmasterMgr")]).is_none());
    }

    #[test]
    fn malformed_helper_invocation_fails_closed() {
        assert_eq!(
            run_cleanup_helper_mode([OsString::from("KmasterMgr"), OsString::from(FLAG)]),
            Some(HELPER_FAILURE_EXIT_CODE)
        );
    }

    #[test]
    fn helper_rejects_invalid_digest_and_token_sizes() {
        assert!(valid_hex(&"a".repeat(64), 64));
        assert!(!valid_hex(&"a".repeat(32), 64));
        assert!(!valid_hex(&"z".repeat(64), 64));
    }
}
