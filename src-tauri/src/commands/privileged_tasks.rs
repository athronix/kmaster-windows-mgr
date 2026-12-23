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
    preview: Option<bool>,
    selected_pids: Option<Vec<u32>>,
    optimization_action: Option<String>,
    selected_rule_ids: Option<Vec<String>>,
) -> Result<Value, String> {
    imp::task_submit(
        capability,
        memory_release,
        process_cleanup,
        preview,
        selected_pids,
        optimization_action,
        selected_rule_ids,
    )
}

#[cfg(windows)]
mod imp {
    use super::Value;
    use kmastermgr_privileged::windows::client;
    use kmastermgr_privileged_protocol::{
        CapabilityRequest, OptimizationAction, Response, DEFAULT_TASK_PAGE,
    };

    fn encode_reply(result: std::io::Result<Response>, operation: &str) -> Result<Value, String> {
        let response = result.map_err(|error| format!("{operation}_failed error={error}"))?;
        serde_json::to_value(response.reply)
            .map_err(|error| format!("{operation}_serialize_failed error={error}"))
    }

    pub(super) fn task_list(offset: Option<u32>, limit: Option<u32>) -> Result<Value, String> {
        let offset = offset.unwrap_or(0);
        let limit = limit.unwrap_or(DEFAULT_TASK_PAGE);
        encode_reply(client::task_list(offset, limit), "privileged_task_list")
    }
    pub(super) fn task_status(task_id: String, since_seq: Option<u32>) -> Result<Value, String> {
        let since_seq = since_seq.unwrap_or(0);
        encode_reply(
            client::task_status(&task_id, since_seq),
            "privileged_task_status",
        )
    }
    pub(super) fn task_result(task_id: String) -> Result<Value, String> {
        encode_reply(client::task_result(&task_id), "privileged_task_result")
    }
    pub(super) fn task_cancel(task_id: String) -> Result<Value, String> {
        encode_reply(client::task_cancel(&task_id), "privileged_task_cancel")
    }
    pub(super) fn task_submit(
        capability: String,
        memory_release: Option<bool>,
        process_cleanup: Option<bool>,
        preview: Option<bool>,
        selected_pids: Option<Vec<u32>>,
        optimization_action: Option<String>,
        selected_rule_ids: Option<Vec<String>>,
    ) -> Result<Value, String> {
        let request = match capability.as_str() {
            "cpuTemperature" => CapabilityRequest::cpu_temperature(),
            "boost" => {
                let mut request = CapabilityRequest::boost(
                    memory_release.unwrap_or(true),
                    process_cleanup.unwrap_or(false),
                );
                if let Some(boost) = request.boost.as_mut() {
                    boost.preview = preview.unwrap_or(false);
                    boost.selected_pids = selected_pids.unwrap_or_default();
                }
                request
            }
            "optimization" => {
                let action = match optimization_action.as_deref().unwrap_or("preview") {
                    "preview" => OptimizationAction::Preview,
                    "apply" => OptimizationAction::Apply,
                    "verify" => OptimizationAction::Verify,
                    "restore" => OptimizationAction::Restore,
                    _ => return Err("unsupported_optimization_action".into()),
                };
                CapabilityRequest::optimization(action, selected_rule_ids.unwrap_or_default())
            }
            _ => return Err("unsupported_privileged_capability".into()),
        };
        encode_reply(client::task_submit(request), "privileged_task_submit")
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
        _preview: Option<bool>,
        _selected_pids: Option<Vec<u32>>,
        _optimization_action: Option<String>,
        _selected_rule_ids: Option<Vec<String>>,
    ) -> Result<Value, String> {
        Err(UNAVAILABLE.into())
    }
}
