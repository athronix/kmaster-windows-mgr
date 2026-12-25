//! Adapter commands for the resident one-click smart boost service API.
use std::sync::Arc;
use tauri::State;

use super::error::{run_blocking, CommandResult};
use crate::resident::runtime::ResidentState;
use crate::services::smart_boost::{self, SmartBoostSnapshot};

#[tauri::command]
pub async fn overview_smart_boost_run(
    app: tauri::AppHandle,
    state: State<'_, Arc<ResidentState>>,
) -> CommandResult<SmartBoostSnapshot> {
    let resident = state.inner().clone();
    run_blocking("overview_smart_boost_run", move || {
        smart_boost::run(app, resident)
    })
    .await
}

#[tauri::command]
pub fn overview_smart_boost_status() -> SmartBoostSnapshot {
    smart_boost::status_snapshot()
}

#[tauri::command]
pub fn overview_smart_boost_cancel() -> SmartBoostSnapshot {
    smart_boost::cancel()
}
