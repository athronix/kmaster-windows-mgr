use serde::Serialize;

use super::error::{CommandResult, run_blocking_value};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverviewInfo {
    host_name: Option<String>,
    operating_system: &'static str,
    version: Option<String>,
    architecture: String,
    uptime_seconds: u64,
}

#[tauri::command]
pub async fn system_overview_info() -> CommandResult<SystemOverviewInfo> {
    run_blocking_value("system_overview_info", || {
        let identity = mangodisk_platform::system_identity::current();
        SystemOverviewInfo {
            host_name: mangodisk_platform::system_identity::host_name(),
            operating_system: identity.operating_system,
            version: identity.version,
            architecture: identity.architecture,
            uptime_seconds: mangodisk_platform::system_identity::uptime_seconds(),
        }
    })
    .await
}
