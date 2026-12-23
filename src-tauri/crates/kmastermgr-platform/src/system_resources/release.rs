//! Native reclamation with explicit target exclusions. Passive sampling never releases memory.
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use crate::PlatformResult;

/// Identity that authorized a privileged process operation. `None` on an
/// options struct keeps the historical current-process-token behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOwnerTarget {
    pub user_sid: String,
    pub session_id: u32,
}

#[derive(Debug)]
pub struct ReleaseOptions {
    pub excluded_paths: Vec<String>,
    pub excluded_names: Vec<String>,
    pub skip_foreground: bool,
    pub min_working_set_bytes: u64,
    pub max_processes: usize,
    pub timeout_seconds: u64,
    pub target: Option<ProcessOwnerTarget>,
}

impl Default for ReleaseOptions {
    fn default() -> Self {
        Self {
            excluded_paths: Vec::new(),
            excluded_names: Vec::new(),
            skip_foreground: false,
            min_working_set_bytes: 0,
            max_processes: 0,
            timeout_seconds: 10,
            target: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct ProcessCleanupOptions {
    pub excluded_names: Vec<String>,
    pub skip_foreground: bool,
    pub min_working_set_bytes: u64,
    pub max_processes: usize,
    pub timeout_seconds: u64,
    pub target: Option<ProcessOwnerTarget>,
}

impl ProcessCleanupOptions {
    pub fn timeout(&self) -> u64 {
        if self.timeout_seconds == 0 {
            10
        } else {
            self.timeout_seconds
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcessCleanupSummary {
    pub matched: u32,
    pub terminated: u32,
    pub failed: u32,
    pub skipped: u32,
}

pub fn release_memory() -> PlatformResult<()> {
    release_memory_with(&ReleaseOptions::default())
}

pub fn release_memory_with(options: &ReleaseOptions) -> PlatformResult<()> {
    #[cfg(target_os = "macos")]
    {
        if !options.excluded_paths.is_empty()
            || !options.excluded_names.is_empty()
            || options.skip_foreground
            || options.min_working_set_bytes != 0
            || options.max_processes != 0
            || options.timeout_seconds != 10
            || options.target.is_some()
        {
            return Err(crate::PlatformError::new(
                crate::PlatformErrorCode::Unsupported,
                "process exclusions are unavailable",
            ));
        }
        macos::release()
    }
    #[cfg(windows)]
    {
        windows::release(options)
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = options;
        Err(crate::PlatformError::new(
            crate::PlatformErrorCode::Unsupported,
            "memory reclamation is unavailable",
        ))
    }
}

pub fn terminate_processes_with(
    options: &ProcessCleanupOptions,
) -> PlatformResult<ProcessCleanupSummary> {
    #[cfg(windows)]
    {
        windows::terminate_processes(options)
    }
    #[cfg(not(windows))]
    {
        let _ = options;
        Err(crate::PlatformError::new(
            crate::PlatformErrorCode::Unsupported,
            "process cleanup is unavailable",
        ))
    }
}
