//! Typed host adapters over the privileged service task protocol.
use serde_json::Value;

#[tauri::command]
pub fn privileged_task_list(offset: Option<u32>, limit: Option<u32>) -> Result<Value, String> {
    imp::task_list(offset, limit)
}

#[tauri::command]
pub fn privileged_task_status(task_id: String, since_seq: Option<u32>) -> Result<Value, String> {
    imp::task_status(task_id, since_seq)
}

#[tauri::command]
pub fn privileged_task_result(task_id: String) -> Result<Value, String> {
    imp::task_result(task_id)
}

#[tauri::command]
pub fn privileged_task_cancel(task_id: String) -> Result<Value, String> {
    imp::task_cancel(task_id)
}

#[tauri::command]
pub fn privileged_task_submit(
    capability: String,
    memory_release: Option<bool>,
    process_cleanup: Option<bool>,
) -> Result<Value, String> {
    imp::task_submit(capability, memory_release, process_cleanup)
}

#[cfg(windows)]
mod imp {
    use super::Value;
    use mangodisk_privileged::windows::client;
    use mangodisk_privileged_protocol::{CapabilityRequest, Response, DEFAULT_TASK_PAGE};

    fn encode_reply(response: Response) -> Result<Value, String> {
        serde_json::to_value(response.reply).map_err(|error| error.to_string())
    }

    pub(super) fn task_list(offset: Option<u32>, limit: Option<u32>) -> Result<Value, String> {
        let offset = offset.unwrap_or(0);
        let limit = limit.unwrap_or(DEFAULT_TASK_PAGE);
        client::task_list(offset, limit)
            .and_then(encode_reply)
            .map_err(|error| format!("privileged_task_list_failed error={error}"))
    }
    pub(super) fn task_status(task_id: String, since_seq: Option<u32>) -> Result<Value, String> {
        let since_seq = since_seq.unwrap_or(0);
        client::task_status(&task_id, since_seq)
            .and_then(encode_reply)
            .map_err(|error| format!("privileged_task_status_failed error={error}"))
    }
    pub(super) fn task_result(task_id: String) -> Result<Value, String> {
        client::task_result(&task_id)
            .and_then(encode_reply)
            .map_err(|error| format!("privileged_task_result_failed error={error}"))
    }
    pub(super) fn task_cancel(task_id: String) -> Result<Value, String> {
        client::task_cancel(&task_id)
            .and_then(encode_reply)
            .map_err(|error| format!("privileged_task_cancel_failed error={error}"))
    }
    pub(super) fn task_submit(
        capability: String,
        memory_release: Option<bool>,
        process_cleanup: Option<bool>,
    ) -> Result<Value, String> {
        let request = match capability.as_str() {
            "cpuTemperature" => CapabilityRequest::cpu_temperature(),
            "boost" => CapabilityRequest::boost(
                memory_release.unwrap_or(true),
                process_cleanup.unwrap_or(false),
            ),
            _ => return Err("unsupported_privileged_capability".into()),
        };
        client::task_submit(request)
            .and_then(encode_reply)
            .map_err(|error| format!("privileged_task_submit_failed error={error}"))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Value;

    const UNAVAILABLE: &str = "privileged service is available only on Windows";

    pub(super) fn task_list(_offset: Option<u32>, _limit: Option<u32>) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
    pub(super) fn task_status(_task_id: String, _since_seq: Option<u32>) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
    pub(super) fn task_result(_task_id: String) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
    pub(super) fn task_cancel(_task_id: String) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
    pub(super) fn task_submit(
        _capability: String,
        _memory_release: Option<bool>,
        _process_cleanup: Option<bool>,
    ) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
}
