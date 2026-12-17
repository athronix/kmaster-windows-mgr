//! Adapter commands for the one-click acceleration surface shared with the web panel.
use std::sync::Arc;
use tauri::State;

use crate::resident::runtime::ResidentState;
use mangodisk_core::{
    boost_policy, build_boost_plan, last_boost_result, run_boost, BoostMonitorSnapshot,
    BoostOptions, BoostOutcome, BoostPlan,
};

#[tauri::command]
pub fn boost_plan(options: Option<BoostOptions>) -> BoostPlan {
    build_boost_plan(&options.unwrap_or_default())
}

#[tauri::command]
pub async fn boost_run(options: Option<BoostOptions>) -> Result<BoostOutcome, String> {
    let options = options.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || run_boost(&options))
        .await
        .map_err(|_| "boost task failed".to_string())
}

#[tauri::command]
pub fn boost_last_result() -> Option<BoostOutcome> {
    last_boost_result()
}

#[tauri::command]
pub fn boost_monitor_snapshot(state: State<'_, Arc<ResidentState>>) -> Result<BoostMonitorSnapshot, String> {
    let reading = state
        .published_reading
        .lock()
        .map(|value| value.clone())
        .map_err(|_| "monitoring state unavailable".to_string())?;
    let resources = &reading.resources;
    let cpu_percent = resources.cpu.value.map(|value| value.used_percent);
    let memory_percent = resources
        .memory
        .value
        .as_ref()
        .map(|value| f64::from(value.memory.used_percent));
    let system_disk_percent = resources.disk.value.as_ref().map(|value| value.used_percent);
    let policy = boost_policy();
    Ok(BoostMonitorSnapshot {
        schema_version: 1,
        observed_at_ms: resources.observed_at_ms,
        cpu_percent,
        memory_percent,
        system_disk_percent,
        cpu_level: policy.cpu_level(cpu_percent),
        memory_level: policy.memory_level(memory_percent),
        system_disk_level: policy.disk_level(system_disk_percent),
    })
}

