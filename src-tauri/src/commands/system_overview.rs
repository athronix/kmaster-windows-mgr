use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::{DateTime, Datelike, Local, Utc};
use kmastermgr_core::{
    startup_card_stats,
    system_resources::{
        metrics::{MetricReading, MetricStatus},
        readings::ResourceReadings,
    },
    CleanupScanResult, HistoryService, OperationCategory, OperationDetails, OperationRecord,
    StartupService, VolumeInfo,
};
use kmastermgr_platform::{current_platform, Platform};
use serde::Serialize;
use tauri::State;

use super::error::{run_blocking_value, CommandResult};
use crate::resident::runtime::ResidentState;

pub(crate) const OVERVIEW_SCHEMA_VERSION: u32 = 1;
pub(crate) const OVERVIEW_CARDS_SCHEMA_VERSION: u32 = 1;
const OVERVIEW_HISTORY_DAYS: [u32; 3] = [7, 30, 90];
const DAY_MS: u64 = 24 * 60 * 60 * 1000;
const STARTUP_CARD_CACHE_FRESH_MS: u64 = 30 * 1000;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverviewInfo {
    host_name: Option<String>,
    operating_system: &'static str,
    version: Option<String>,
    architecture: String,
    uptime_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewNetworkActivity {
    pub interface_name: Option<String>,
    pub upload_bytes_per_second: Option<f64>,
    pub download_bytes_per_second: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDiskActivity {
    pub read_bytes_per_second: Option<f64>,
    pub write_bytes_per_second: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDeviceStatus {
    pub cpu_percent: Option<f64>,
    pub memory_percent: Option<f64>,
    pub gpu_percent: Option<f64>,
    pub cpu_temperature_celsius: Option<f64>,
    pub network: OverviewNetworkActivity,
    pub disk_io: OverviewDiskActivity,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDeviceInfo {
    pub host_name: Option<String>,
    pub cpu_model: Option<String>,
    pub cpu_nominal_frequency_mhz: Option<f64>,
    pub memory_total_bytes: Option<u64>,
    pub gpu_name: Option<String>,
    pub operating_system: &'static str,
    pub os_version: Option<String>,
    pub architecture: String,
    pub uptime_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewSpaceCleanup {
    pub recommended_bytes: Option<u64>,
    pub safe_bytes: Option<u64>,
    pub reclaimable_bytes: Option<u64>,
    pub disk_name: Option<String>,
    pub scanned_at_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDiskSpace {
    pub system_volume: Option<VolumeInfo>,
    pub volumes: Vec<VolumeInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewHistoryBucket {
    pub date_key: u32,
    pub timestamp_ms: u64,
    pub released_bytes: u64,
    pub cleanup_count: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewHistoryRange {
    pub days: u32,
    pub total_released_bytes: u64,
    pub cleanup_count: u64,
    pub buckets: Vec<OverviewHistoryBucket>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewCleanupHistory {
    pub ranges: Vec<OverviewHistoryRange>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewStartupCard {
    pub total: u64,
    pub enabled: u64,
    pub disabled: u64,
    pub leftover: u64,
    pub recommended_disable_count: u64,
    pub scan_id: Option<String>,
    pub catalog_revision: Option<String>,
    pub scanned_at_ms: Option<u64>,
    pub complete: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewCardsSnapshot {
    pub schema_version: u32,
    pub generated_at_ms: u64,
    pub observed_at_ms: u64,
    pub device_status: OverviewDeviceStatus,
    pub device_info: OverviewDeviceInfo,
    pub startup: Option<OverviewStartupCard>,
    pub disk_space: OverviewDiskSpace,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewSnapshot {
    pub schema_version: u32,
    pub generated_at_ms: u64,
    pub observed_at_ms: u64,
    pub device_status: OverviewDeviceStatus,
    pub device_info: OverviewDeviceInfo,
    pub space_cleanup: OverviewSpaceCleanup,
    pub disk_space: OverviewDiskSpace,
    pub cleanup_history: OverviewCleanupHistory,
}

static LAST_CLEANUP_SCAN: OnceLock<Mutex<Option<OverviewSpaceCleanup>>> = OnceLock::new();

fn cleanup_scan_slot() -> &'static Mutex<Option<OverviewSpaceCleanup>> {
    LAST_CLEANUP_SCAN.get_or_init(|| Mutex::new(None))
}

pub(crate) fn record_cleanup_scan(result: &CleanupScanResult) {
    let recommended_bytes = result
        .rules
        .iter()
        .filter(|rule| rule.recommended_selected && rule.selectable)
        .map(|rule| rule.bytes)
        .sum();
    let summary = OverviewSpaceCleanup {
        recommended_bytes: Some(recommended_bytes),
        safe_bytes: Some(result.safe_bytes),
        reclaimable_bytes: Some(result.reclaimable_bytes),
        disk_name: Some(result.disk.name.clone()),
        scanned_at_ms: Some(result.scanned_at_ms),
    };
    if let Ok(mut slot) = cleanup_scan_slot().lock() {
        *slot = Some(summary);
    }
}

fn last_cleanup_scan() -> OverviewSpaceCleanup {
    cleanup_scan_slot()
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .unwrap_or(OverviewSpaceCleanup {
            recommended_bytes: None,
            safe_bytes: None,
            reclaimable_bytes: None,
            disk_name: None,
            scanned_at_ms: None,
        })
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn cached_value<T>(reading: &MetricReading<T>, observed_at_ms: u64) -> Option<&T> {
    let sampled_at_ms = reading.sampled_at_ms?;
    if !matches!(
        reading.status,
        MetricStatus::Ready | MetricStatus::Stale | MetricStatus::Failed
    ) || sampled_at_ms > observed_at_ms
    {
        return None;
    }
    reading.value.as_ref()
}

pub(crate) fn device_status(resources: &ResourceReadings) -> OverviewDeviceStatus {
    let observed_at_ms = resources.observed_at_ms;
    let cpu = cached_value(&resources.cpu, observed_at_ms).map(|value| value.used_percent);
    let memory = cached_value(&resources.memory, observed_at_ms).map(|value| &value.memory);
    let gpu = cached_value(&resources.gpu, observed_at_ms).map(|value| value.used_percent);
    let cpu_temperature =
        cached_value(&resources.cpu_temperature, observed_at_ms).map(|value| value.celsius);
    let network = cached_value(&resources.network, observed_at_ms);
    let disk_io = cached_value(&resources.disk_io, observed_at_ms);
    OverviewDeviceStatus {
        cpu_percent: cpu,
        memory_percent: memory.map(|value| f64::from(value.used_percent)),
        gpu_percent: gpu,
        cpu_temperature_celsius: cpu_temperature,
        network: OverviewNetworkActivity {
            interface_name: network.map(|value| value.interface.name.clone()),
            upload_bytes_per_second: network.map(|value| value.transmitted_bytes_per_second),
            download_bytes_per_second: network.map(|value| value.received_bytes_per_second),
        },
        disk_io: OverviewDiskActivity {
            read_bytes_per_second: disk_io.map(|value| value.read_bytes_per_second),
            write_bytes_per_second: disk_io.map(|value| value.written_bytes_per_second),
        },
    }
}

pub(crate) fn device_info(resources: &ResourceReadings) -> OverviewDeviceInfo {
    let identity = kmastermgr_platform::system_identity::current();
    let observed_at_ms = resources.observed_at_ms;
    let cpu_identity = resources.cpu_identity.as_ref();
    let memory = cached_value(&resources.memory, observed_at_ms).map(|value| &value.memory);
    let gpu_name = cached_value(&resources.gpu, observed_at_ms)
        .map(|value| value.adapter_name.clone())
        .or_else(|| {
            resources
                .gpu_adapters
                .first()
                .map(|adapter| adapter.name.clone())
        });
    OverviewDeviceInfo {
        host_name: kmastermgr_platform::system_identity::host_name(),
        cpu_model: cpu_identity.and_then(|value| value.model.clone()),
        cpu_nominal_frequency_mhz: cpu_identity.and_then(|value| value.nominal_frequency_mhz),
        memory_total_bytes: memory.map(|value| value.total_bytes),
        gpu_name,
        operating_system: identity.operating_system,
        os_version: identity.version,
        architecture: identity.architecture,
        uptime_seconds: kmastermgr_platform::system_identity::uptime_seconds(),
    }
}

pub(crate) fn disk_space() -> OverviewDiskSpace {
    let platform = current_platform();
    let system_volume = platform
        .system_volume()
        .map(VolumeInfo::from)
        .inspect_err(|error| {
            log::warn!(
                "overview_system_volume_unavailable error={}",
                kmastermgr_platform::diagnostics::text(&error)
            );
        })
        .ok();
    let volumes = platform
        .volumes()
        .map(|values| values.into_iter().map(VolumeInfo::from).collect())
        .unwrap_or_else(|error| {
            log::warn!(
                "overview_volumes_unavailable error={}",
                kmastermgr_platform::diagnostics::text(&error)
            );
            Vec::new()
        });
    OverviewDiskSpace {
        system_volume,
        volumes,
    }
}

fn local_date_key(timestamp_ms: u64) -> u32 {
    let millis = i64::try_from(timestamp_ms).unwrap_or(i64::MAX);
    DateTime::<Utc>::from_timestamp_millis(millis)
        .map(|value| value.with_timezone(&Local))
        .map(|value| (value.year().max(0) as u32) * 10_000 + value.month() * 100 + value.day())
        .unwrap_or(0)
}

fn history_released_bytes(record: &OperationRecord) -> u64 {
    match record.category {
        OperationCategory::DeepCleanup
        | OperationCategory::LargeFileCleanup
        | OperationCategory::DuplicateFileCleanup => {
            if record.released_bytes_is_estimate {
                record.expected_bytes
            } else {
                record.released_bytes.unwrap_or(0)
            }
        }
        OperationCategory::ApplicationUninstall => match &record.details {
            OperationDetails::ApplicationUninstall(payload) => payload
                .applications
                .iter()
                .flat_map(|application| application.actions.iter())
                .map(|action| action.released_bytes)
                .sum(),
            _ => 0,
        },
        OperationCategory::StartupManagement
        | OperationCategory::SystemOptimization
        | OperationCategory::PrivacyCleanup => 0,
    }
}

fn cleanup_history(records: &[OperationRecord], now_ms: u64) -> OverviewCleanupHistory {
    let ranges = OVERVIEW_HISTORY_DAYS
        .into_iter()
        .map(|days| {
            let cutoff = now_ms.saturating_sub(u64::from(days) * DAY_MS);
            let mut buckets: BTreeMap<u32, OverviewHistoryBucket> = BTreeMap::new();
            let mut total_released_bytes = 0u64;
            let mut cleanup_count = 0u64;
            for record in records {
                if record.dry_run {
                    continue;
                }
                if !(cutoff..=now_ms).contains(&record.finished_at_ms) {
                    continue;
                }
                let released_bytes = history_released_bytes(record);
                total_released_bytes = total_released_bytes.saturating_add(released_bytes);
                cleanup_count += 1;
                let date_key = local_date_key(record.finished_at_ms);
                let bucket = buckets
                    .entry(date_key)
                    .or_insert_with(|| OverviewHistoryBucket {
                        date_key,
                        timestamp_ms: record.finished_at_ms,
                        released_bytes: 0,
                        cleanup_count: 0,
                    });
                bucket.released_bytes = bucket.released_bytes.saturating_add(released_bytes);
                bucket.cleanup_count += 1;
                bucket.timestamp_ms = bucket.timestamp_ms.max(record.finished_at_ms);
            }
            OverviewHistoryRange {
                days,
                total_released_bytes,
                cleanup_count,
                buckets: buckets.into_values().collect(),
            }
        })
        .collect();
    OverviewCleanupHistory { ranges }
}

pub(crate) fn overview_snapshot(resident: &ResidentState) -> OverviewSnapshot {
    let reading = resident
        .published_reading
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    let generated_at_ms = now_ms();
    let records = HistoryService::list().unwrap_or_else(|error| {
        log::warn!(
            "overview_history_unavailable error={}",
            kmastermgr_platform::diagnostics::text(&error)
        );
        Vec::new()
    });
    OverviewSnapshot {
        schema_version: OVERVIEW_SCHEMA_VERSION,
        generated_at_ms,
        observed_at_ms: reading.resources.observed_at_ms,
        device_status: device_status(&reading.resources),
        device_info: device_info(&reading.resources),
        space_cleanup: last_cleanup_scan(),
        disk_space: disk_space(),
        cleanup_history: cleanup_history(&records, generated_at_ms),
    }
}

fn startup_card() -> Option<OverviewStartupCard> {
    let now = now_ms();
    let cached = StartupService::catalog_snapshot();
    let fresh = cached.as_ref().is_some_and(|catalog| {
        now.saturating_sub(catalog.scanned_at_ms) < STARTUP_CARD_CACHE_FRESH_MS
    });
    let catalog = if fresh {
        cached
    } else {
        match StartupService::scan() {
            Ok(catalog) => Some(catalog),
            Err(error) => {
                // The cards API is read-only; a concurrent scan or scan
                // failure falls back to the previous catalog instead of
                // fabricating zero counts or failing the whole snapshot.
                log::warn!(
                    "overview_startup_card_scan_unavailable code={:?} error={}",
                    error.code(),
                    kmastermgr_platform::diagnostics::text(&error)
                );
                cached.or_else(StartupService::catalog_snapshot)
            }
        }
    }?;
    let stats = startup_card_stats(&catalog);
    Some(OverviewStartupCard {
        total: stats.total,
        enabled: stats.enabled,
        disabled: stats.disabled,
        leftover: stats.leftover,
        recommended_disable_count: stats.recommended_disable_count,
        scan_id: Some(catalog.scan_id),
        catalog_revision: Some(catalog.catalog_revision),
        scanned_at_ms: Some(catalog.scanned_at_ms),
        complete: Some(catalog.complete),
    })
}

pub(crate) fn overview_cards_snapshot(resident: &ResidentState) -> OverviewCardsSnapshot {
    let reading = resident
        .published_reading
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    let generated_at_ms = now_ms();
    OverviewCardsSnapshot {
        schema_version: OVERVIEW_CARDS_SCHEMA_VERSION,
        generated_at_ms,
        observed_at_ms: reading.resources.observed_at_ms,
        device_status: device_status(&reading.resources),
        device_info: device_info(&reading.resources),
        startup: startup_card(),
        disk_space: disk_space(),
    }
}

#[tauri::command]
pub async fn system_overview_info() -> CommandResult<SystemOverviewInfo> {
    run_blocking_value("system_overview_info", || {
        let identity = kmastermgr_platform::system_identity::current();
        SystemOverviewInfo {
            host_name: kmastermgr_platform::system_identity::host_name(),
            operating_system: identity.operating_system,
            version: identity.version,
            architecture: identity.architecture,
            uptime_seconds: kmastermgr_platform::system_identity::uptime_seconds(),
        }
    })
    .await
}

#[tauri::command]
pub async fn overview_get_snapshot(
    state: State<'_, std::sync::Arc<ResidentState>>,
) -> CommandResult<OverviewSnapshot> {
    let resident = state.inner().clone();
    run_blocking_value("overview_get_snapshot", move || {
        overview_snapshot(&resident)
    })
    .await
}

#[tauri::command]
pub async fn overview_get_cards(
    state: State<'_, std::sync::Arc<ResidentState>>,
) -> CommandResult<OverviewCardsSnapshot> {
    let resident = state.inner().clone();
    run_blocking_value("overview_get_cards", move || {
        overview_cards_snapshot(&resident)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use kmastermgr_core::{
        system_resources::metrics::CpuUsage, DeepCleanupOperationDetails, OperationOutcome,
        OPERATION_RECORD_SCHEMA_VERSION,
    };

    fn record(released_bytes: u64, finished_at_ms: u64, dry_run: bool) -> OperationRecord {
        OperationRecord {
            schema_version: OPERATION_RECORD_SCHEMA_VERSION,
            operation_id: format!("op-{finished_at_ms}"),
            category: OperationCategory::DeepCleanup,
            started_at_ms: finished_at_ms.saturating_sub(10),
            finished_at_ms,
            outcome: OperationOutcome::Completed,
            dry_run,
            selected_item_count: 1,
            affected_item_count: 1,
            expected_bytes: released_bytes,
            released_bytes: Some(released_bytes),
            released_bytes_is_estimate: false,
            failed_item_count: 0,
            details: OperationDetails::DeepCleanup(DeepCleanupOperationDetails::default()),
        }
    }

    #[test]
    fn overview_history_ranges_exclude_dry_runs_and_expired_records() {
        let now = 50 * DAY_MS;
        let records = vec![
            record(100, now - DAY_MS, false),
            record(200, now - DAY_MS + 1000, false),
            record(400, now - 10 * DAY_MS, false),
            record(800, now - 40 * DAY_MS, false),
            record(1600, now - DAY_MS, true),
        ];
        let history = cleanup_history(&records, now);
        assert_eq!(history.ranges.len(), 3);
        let seven = &history.ranges[0];
        let thirty = &history.ranges[1];
        let ninety = &history.ranges[2];
        assert_eq!(seven.days, 7);
        assert_eq!(seven.total_released_bytes, 300);
        assert_eq!(seven.cleanup_count, 2);
        assert_eq!(thirty.total_released_bytes, 700);
        assert_eq!(ninety.total_released_bytes, 1500);
        assert_eq!(ninety.cleanup_count, 4);
        assert_eq!(ninety.buckets.len(), 3);
    }

    #[test]
    fn device_status_uses_cached_readings_and_keeps_missing_values_null() {
        let resources = ResourceReadings {
            observed_at_ms: 42,
            cpu: MetricReading::ready(CpuUsage { used_percent: 31.0 }, 42),
            ..Default::default()
        };
        let status = device_status(&resources);
        assert_eq!(status.cpu_percent, Some(31.0));
        assert_eq!(status.memory_percent, None);
        assert_eq!(status.gpu_percent, None);
        assert_eq!(status.cpu_temperature_celsius, None);
        assert_eq!(status.network.interface_name, None);
    }
}
