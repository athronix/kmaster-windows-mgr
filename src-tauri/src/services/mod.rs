pub(crate) mod ai_runtime;
pub(crate) mod analysis_launch;
pub(crate) mod app_updates;
pub(crate) mod application_icon;
pub(crate) mod application_uninstall_catalog;
#[cfg(target_os = "macos")]
pub(crate) mod application_usage;
pub(crate) mod cleanup_helper;
pub(crate) mod client_request_metadata;
pub(crate) mod explorer_integration;
pub(crate) mod feedback;
pub(crate) mod native_labels;
pub(crate) mod privileged_boost;
pub(crate) mod scan_exclusions;
pub(crate) mod smart_boost;

pub(crate) mod windows_monitoring;

#[cfg(any(windows, test))]
pub(crate) mod application_restart;
