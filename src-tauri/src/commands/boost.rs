//! Adapter commands for the one-click acceleration surface shared with the web panel.
use serde::Serialize;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::State;

use crate::resident::runtime::ResidentState;
use crate::services::privileged_boost;
use kmastermgr_core::{
    boost_policy, build_boost_plan, last_boost_result, run_boost,
    system_resources::readings::ResourceReadings, BoostMonitorSnapshot, BoostOptions, BoostOutcome,
    BoostPlan,
};

static LAST_HOST_BOOST_OUTCOME: OnceLock<Mutex<Option<BoostOutcome>>> = OnceLock::new();

fn last_host_outcome_slot() -> &'static Mutex<Option<BoostOutcome>> {
    LAST_HOST_BOOST_OUTCOME.get_or_init(|| Mutex::new(None))
}

fn record_host_outcome(outcome: &BoostOutcome) {
    if let Ok(mut slot) = last_host_outcome_slot().lock() {
        *slot = Some(outcome.clone());
    }
}

fn last_host_outcome() -> Option<BoostOutcome> {
    last_host_outcome_slot()
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostRunResponse {
    #[serde(flatten)]
    pub outcome: BoostOutcome,
    pub monitor: Option<BoostMonitorSnapshot>,
}

pub(crate) fn monitor_snapshot_from_resources(
    resources: &ResourceReadings,
) -> BoostMonitorSnapshot {
    let cpu_percent = resources.cpu.value.map(|value| value.used_percent);
    let memory = resources.memory.value.as_ref().map(|value| &value.memory);
    let memory_percent = memory.map(|value| f64::from(value.used_percent));
    let disk = resources.disk.value.as_ref();
    let system_disk_percent = disk.map(|value| value.used_percent);
    let network = resources.network.value.as_ref();
    let policy = boost_policy();
    BoostMonitorSnapshot {
        schema_version: 1,
        observed_at_ms: resources.observed_at_ms,
        cpu_percent,
        memory_percent,
        memory_total_bytes: memory.map(|value| value.total_bytes),
        memory_used_bytes: memory.map(|value| value.used_bytes),
        memory_free_bytes: memory.map(|value| value.free_bytes),
        system_disk_percent,
        system_disk_total_bytes: disk.map(|value| value.total_bytes),
        system_disk_used_bytes: disk.map(|value| value.used_bytes),
        system_disk_available_bytes: disk.map(|value| value.available_bytes),
        network_received_bytes_per_second: network.map(|value| value.received_bytes_per_second),
        network_transmitted_bytes_per_second: network
            .map(|value| value.transmitted_bytes_per_second),
        network_interface_name: network.map(|value| value.interface.name.clone()),
        cpu_level: policy.cpu_level(cpu_percent),
        memory_level: policy.memory_level(memory_percent),
        system_disk_level: policy.disk_level(system_disk_percent),
    }
}

pub(crate) fn monitor_snapshot(resident: &ResidentState) -> Result<BoostMonitorSnapshot, String> {
    let reading = resident
        .published_reading
        .lock()
        .map(|value| value.clone())
        .map_err(|_| "monitoring state unavailable".to_string())?;
    Ok(monitor_snapshot_from_resources(&reading.resources))
}

pub(crate) fn run_with_monitor(
    resident: &ResidentState,
    options: &BoostOptions,
) -> BoostRunResponse {
    let outcome = privileged_boost::run(options).unwrap_or_else(|| run_boost(options));
    record_host_outcome(&outcome);
    BoostRunResponse {
        outcome,
        monitor: monitor_snapshot(resident).ok(),
    }
}

pub(crate) fn last_result_with_monitor(resident: &ResidentState) -> Option<BoostRunResponse> {
    last_host_outcome()
        .or_else(last_boost_result)
        .map(|outcome| BoostRunResponse {
            outcome,
            monitor: monitor_snapshot(resident).ok(),
        })
}

#[tauri::command]
pub fn boost_plan(options: Option<BoostOptions>) -> BoostPlan {
    build_boost_plan(&options.unwrap_or_default())
}

#[tauri::command]
pub async fn boost_run(
    options: Option<BoostOptions>,
    state: State<'_, Arc<ResidentState>>,
) -> Result<BoostRunResponse, String> {
    let options = options.unwrap_or_default();
    let resident = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || run_with_monitor(&resident, &options))
        .await
        .map_err(|_| "boost task failed".to_string())
}

#[tauri::command]
pub fn boost_last_result(state: State<'_, Arc<ResidentState>>) -> Option<BoostRunResponse> {
    last_result_with_monitor(&state)
}

#[tauri::command]
pub fn boost_monitor_snapshot(
    state: State<'_, Arc<ResidentState>>,
) -> Result<BoostMonitorSnapshot, String> {
    monitor_snapshot(&state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kmastermgr_core::system_resources::{
        disk::DiskUsage,
        metrics::{CpuUsage, MetricReading},
        models::{MemoryOverview, SystemResourceSnapshot},
        network::NetworkRate,
    };
    use kmastermgr_core::BoostThresholdLevel;
    use kmastermgr_platform::system_resources::{
        disk::ResourceVolume, memory::MemoryPressure, network::NetworkInterface,
    };

    #[test]
    fn monitor_snapshot_exposes_resource_details_and_network_rates() {
        let resources = ResourceReadings {
            observed_at_ms: 42,
            cpu: MetricReading::ready(CpuUsage { used_percent: 12.5 }, 42),
            memory: MetricReading::ready(
                SystemResourceSnapshot {
                    schema_version: 1,
                    sampled_at_ms: 42,
                    memory: MemoryOverview {
                        total_bytes: 1000,
                        used_bytes: 600,
                        free_bytes: 400,
                        swap_used_bytes: 0,
                        used_percent: 60,
                        pressure: MemoryPressure::Normal,
                    },
                    processes: None,
                },
                42,
            ),
            disk: MetricReading::ready(
                DiskUsage {
                    volume: ResourceVolume {
                        id: "c".into(),
                        name: "C:".into(),
                        system: true,
                        file_system: None,
                        mount_points: Vec::new(),
                        devices: Vec::new(),
                        mount_point: "C:\\".into(),
                    },
                    total_bytes: 2000,
                    available_bytes: 500,
                    used_bytes: 1500,
                    used_percent: 75.0,
                },
                42,
            ),
            network: MetricReading::ready(
                NetworkRate {
                    cumulative: None,
                    interface: NetworkInterface {
                        id: "if".into(),
                        name: "Wi-Fi".into(),
                        kind: kmastermgr_platform::system_resources::network::InterfaceKind::Wifi,
                        connected: true,
                        physical: true,
                        default_route_metric: Some(1),
                        details: None,
                    },
                    received_bytes_per_second: 25.0,
                    transmitted_bytes_per_second: 5.0,
                    received_bytes_since_start: 0,
                    transmitted_bytes_since_start: 0,
                    receive_link_bps: None,
                    transmit_link_bps: None,
                    selection_reason:
                        kmastermgr_core::system_resources::network::NetworkSelectionReason::DefaultRoute,
                },
                42,
            ),
            ..Default::default()
        };
        let snapshot = monitor_snapshot_from_resources(&resources);
        assert_eq!(snapshot.cpu_percent, Some(12.5));
        assert_eq!(snapshot.memory_percent, Some(60.0));
        assert_eq!(snapshot.memory_total_bytes, Some(1000));
        assert_eq!(snapshot.memory_used_bytes, Some(600));
        assert_eq!(snapshot.memory_free_bytes, Some(400));
        assert_eq!(snapshot.system_disk_percent, Some(75.0));
        assert_eq!(snapshot.system_disk_total_bytes, Some(2000));
        assert_eq!(snapshot.system_disk_used_bytes, Some(1500));
        assert_eq!(snapshot.system_disk_available_bytes, Some(500));
        assert_eq!(snapshot.network_received_bytes_per_second, Some(25.0));
        assert_eq!(snapshot.network_transmitted_bytes_per_second, Some(5.0));
        assert_eq!(snapshot.network_interface_name.as_deref(), Some("Wi-Fi"));
        assert_eq!(snapshot.cpu_level, BoostThresholdLevel::Green);
    }
}
