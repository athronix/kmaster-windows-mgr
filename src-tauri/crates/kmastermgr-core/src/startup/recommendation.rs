//! Smart startup recommendation and overview card statistics shared by adapters.
//!
//! The rules mirror the desktop smart recommendation contract: only enabled,
//! manageable user-application entries from startup folders, scheduled tasks or
//! advanced autorun locations may be disabled. System-owned sources, protected
//! security/input/driver families and Windows system paths always stay intact.

use serde::Serialize;

use super::{
    StartupArtifact, StartupCatalog, StartupConfiguredState, StartupControlCapability,
    StartupDiagnosticCode, StartupScope, StartupSourceKind, StartupTargetKind, StartupTrustState,
};

const PROTECTED_KEYWORDS: &[&str] = &[
    "defender",
    "msmpeng",
    "security",
    "antivirus",
    "firewall",
    "input method",
    "inputmethod",
    "ime",
    "pinyin",
    "sogou",
    "ctfmon",
    "chime",
    "driver",
    "nvidia",
    "realtek",
    "synaptics",
    "logitech",
    "huorong",
    "kingsoft",
    // Frequent Chinese product-name keywords kept as escapes for source portability.
    "\u{6740}\u{6bd2}",
    "\u{5b89}\u{5168}",
    "\u{8f93}\u{5165}\u{6cd5}",
    "\u{9a71}\u{52a8}",
    "\u{706b}\u{7ed2}",
    "\u{641c}\u{72d7}",
    "\u{5fae}\u{8f6f}",
    "\u{91d1}\u{5c71}",
];

const UPDATE_KEYWORDS: &[&str] = &["update", "updater", "upgrade"];
const SYSTEM_PATH_MARKERS: &[&str] = &["/windows/", "/system32/", "/syswow64/"];

/// Counts presented by the "My Computer" startup card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupCardStats {
    pub total: u64,
    pub enabled: u64,
    pub disabled: u64,
    pub leftover: u64,
    pub recommended_disable_count: u64,
}

fn artifact_text(artifact: &StartupArtifact) -> String {
    [
        artifact.display_name.as_str(),
        artifact.owner_name.as_deref().unwrap_or(""),
        artifact.publisher.as_deref().unwrap_or(""),
        artifact.summary.as_deref().unwrap_or(""),
        artifact.target.executable_name.as_deref().unwrap_or(""),
        artifact.target.path.as_deref().unwrap_or(""),
        artifact.configuration_path.as_deref().unwrap_or(""),
    ]
    .join(" ")
    .to_lowercase()
}

fn target_is_under_windows(path: Option<&str>) -> bool {
    let Some(path) = path else {
        return false;
    };
    let normalized = path.replace('\\', "/").to_lowercase();
    normalized.starts_with("c:/windows/")
        || SYSTEM_PATH_MARKERS
            .iter()
            .any(|marker| normalized.contains(marker))
}

fn contains_any(text: &str, keywords: &[&str]) -> bool {
    keywords.iter().any(|keyword| text.contains(keyword))
}

/// Update-related entries are still user applications; the helper only labels
/// them within the smart recommendation set.
pub fn is_update_related_startup(artifact: &StartupArtifact) -> bool {
    contains_any(&artifact_text(artifact), UPDATE_KEYWORDS)
}

pub fn is_protected_startup_artifact(artifact: &StartupArtifact, group_system_item: bool) -> bool {
    if group_system_item
        || artifact.trust == StartupTrustState::System
        || matches!(
            artifact.scope,
            StartupScope::AllUsers | StartupScope::Machine | StartupScope::System
        )
    {
        return true;
    }
    if target_is_under_windows(artifact.target.path.as_deref()) {
        return true;
    }
    contains_any(&artifact_text(artifact), PROTECTED_KEYWORDS)
}

pub fn is_smart_recommended_startup_disable(
    artifact: &StartupArtifact,
    group_system_item: bool,
) -> bool {
    if artifact.configured_state != StartupConfiguredState::Enabled {
        return false;
    }
    if !matches!(
        artifact.control_capability,
        StartupControlCapability::Toggleable | StartupControlCapability::ElevationRequired
    ) {
        return false;
    }
    if !matches!(
        artifact.source_kind,
        StartupSourceKind::StartupFolder
            | StartupSourceKind::ScheduledTask
            | StartupSourceKind::AdvancedAutoRun
    ) {
        return false;
    }
    !is_protected_startup_artifact(artifact, group_system_item)
}

pub fn recommended_startup_disable_item_ids(catalog: &StartupCatalog) -> Vec<String> {
    let system_item_ids = catalog
        .groups
        .iter()
        .filter(|group| group.system_item)
        .flat_map(|group| group.item_ids.iter().map(String::as_str))
        .collect::<std::collections::HashSet<_>>();
    catalog
        .artifacts
        .iter()
        .filter(|artifact| {
            is_smart_recommended_startup_disable(
                artifact,
                system_item_ids.contains(artifact.item_id.as_str()),
            )
        })
        .map(|artifact| artifact.item_id.clone())
        .collect()
}

pub fn update_related_recommended_startup_ids(catalog: &StartupCatalog) -> Vec<String> {
    let recommended = recommended_startup_disable_item_ids(catalog);
    catalog
        .artifacts
        .iter()
        .filter(|artifact| {
            recommended.contains(&artifact.item_id) && is_update_related_startup(artifact)
        })
        .map(|artifact| artifact.item_id.clone())
        .collect()
}

fn is_manageable_startup_artifact(artifact: &StartupArtifact) -> bool {
    matches!(
        artifact.control_capability,
        StartupControlCapability::Toggleable | StartupControlCapability::ElevationRequired
    ) && matches!(
        artifact.configured_state,
        StartupConfiguredState::Enabled | StartupConfiguredState::Disabled
    )
}

fn is_stale_macos_login_record(artifact: &StartupArtifact) -> bool {
    matches!(
        artifact.source_kind,
        StartupSourceKind::BackgroundTask | StartupSourceKind::LoginItem
    ) && artifact
        .diagnostics
        .contains(&StartupDiagnosticCode::MissingTarget)
}

fn is_manual_cleanup_startup_artifact(artifact: &StartupArtifact) -> bool {
    artifact
        .diagnostics
        .contains(&StartupDiagnosticCode::MissingTarget)
        && !artifact.removal_supported
        && (artifact.control_capability != StartupControlCapability::SystemManaged
            || is_stale_macos_login_record(artifact))
        && artifact.control_capability != StartupControlCapability::PolicyManaged
}

pub fn is_leftover_startup_artifact(artifact: &StartupArtifact) -> bool {
    artifact.removable_orphan || is_manual_cleanup_startup_artifact(artifact)
}

fn is_informative_read_only_startup_artifact(artifact: &StartupArtifact) -> bool {
    if artifact.source_kind == StartupSourceKind::Service
        && matches!(
            artifact.control_capability,
            StartupControlCapability::ViewOnly | StartupControlCapability::SystemManaged
        )
    {
        return true;
    }
    artifact.source_kind == StartupSourceKind::BackgroundTask
        && artifact.target.kind == StartupTargetKind::Application
        && !artifact
            .diagnostics
            .contains(&StartupDiagnosticCode::MissingTarget)
        && matches!(
            artifact.configured_state,
            StartupConfiguredState::Enabled | StartupConfiguredState::Disabled
        )
}

fn is_displayed_startup_artifact(artifact: &StartupArtifact) -> bool {
    is_manageable_startup_artifact(artifact)
        || artifact.removal_supported
        || is_leftover_startup_artifact(artifact)
        || is_informative_read_only_startup_artifact(artifact)
}

fn is_system_startup_group(
    group: &super::StartupOwnerGroup,
    artifacts: &[&StartupArtifact],
) -> bool {
    group.system_item
        || (!artifacts.is_empty()
            && artifacts.iter().all(|artifact| {
                artifact.source_kind == StartupSourceKind::Service
                    && artifact.control_capability == StartupControlCapability::SystemManaged
            }))
}

/// Mirrors the default startup management page grouping: each visible owner
/// group contributes one total entry, and enabled/disabled states use the
/// group's manageable artifacts (falling back to displayed artifacts for
/// read-only groups). This keeps the overview card consistent with the page.
pub fn startup_card_stats(catalog: &StartupCatalog) -> StartupCardStats {
    let artifacts_by_id = catalog
        .artifacts
        .iter()
        .map(|artifact| (artifact.item_id.as_str(), artifact))
        .collect::<std::collections::HashMap<_, _>>();
    let mut total = 0u64;
    let mut enabled = 0u64;
    let mut disabled = 0u64;
    let mut leftover = 0u64;
    for group in &catalog.groups {
        let group_artifacts = group
            .item_ids
            .iter()
            .filter_map(|item_id| artifacts_by_id.get(item_id.as_str()).copied())
            .collect::<Vec<_>>();
        if group_artifacts.is_empty() || is_system_startup_group(group, &group_artifacts) {
            continue;
        }
        let displayed = group_artifacts
            .iter()
            .copied()
            .filter(|artifact| is_displayed_startup_artifact(artifact))
            .collect::<Vec<_>>();
        if displayed.is_empty() {
            continue;
        }
        total += 1;
        let manageable = group_artifacts
            .iter()
            .copied()
            .filter(|artifact| is_manageable_startup_artifact(artifact))
            .collect::<Vec<_>>();
        let state_artifacts = if manageable.is_empty() {
            &displayed
        } else {
            &manageable
        };
        let known = state_artifacts
            .iter()
            .filter(|artifact| {
                matches!(
                    artifact.configured_state,
                    StartupConfiguredState::Enabled | StartupConfiguredState::Disabled
                )
            })
            .collect::<Vec<_>>();
        if !known.is_empty() && known.len() == state_artifacts.len() {
            let enabled_count = known
                .iter()
                .filter(|artifact| artifact.configured_state == StartupConfiguredState::Enabled)
                .count();
            if enabled_count == known.len() {
                enabled += 1;
            } else if enabled_count == 0 {
                disabled += 1;
            }
        }
        if group_artifacts
            .iter()
            .any(|artifact| is_leftover_startup_artifact(artifact))
        {
            leftover += 1;
        }
    }
    StartupCardStats {
        total,
        enabled,
        disabled,
        leftover,
        recommended_disable_count: recommended_startup_disable_item_ids(catalog).len() as u64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::startup::{
        StartupAggregateConfiguredState, StartupAggregateControlState, StartupCatalogSummary,
        StartupIdentityConfidence, StartupOwnerGroup, StartupRuntimeState, StartupSummarySource,
        StartupTarget, StartupTargetKind, StartupTrigger,
    };

    fn artifact(item_id: &str, source_kind: StartupSourceKind) -> StartupArtifact {
        StartupArtifact {
            item_id: item_id.to_string(),
            source_id: "windows.startup_folder.user".to_string(),
            source_kind,
            scope: StartupScope::CurrentUser,
            triggers: vec![StartupTrigger::UserLogon],
            display_name: "Example App".to_string(),
            configuration_path: Some(
                "C:\\Users\\demo\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Example.lnk"
                    .to_string(),
            ),
            target: StartupTarget {
                kind: StartupTargetKind::Executable,
                path: Some("C:\\Users\\demo\\AppData\\Local\\Example\\example.exe".to_string()),
                executable_name: Some("example.exe".to_string()),
                arguments: Vec::new(),
            },
            owner_name: Some("Example".to_string()),
            publisher: Some("Example Corp".to_string()),
            summary: None,
            summary_source: StartupSummarySource::Unavailable,
            version: Some("1.0.0".to_string()),
            icon_path: None,
            identity_confidence: StartupIdentityConfidence::Exact,
            configured_state: StartupConfiguredState::Enabled,
            runtime_state: StartupRuntimeState::Stopped,
            control_capability: StartupControlCapability::Toggleable,
            trust: StartupTrustState::Verified,
            modified_at_ms: None,
            diagnostics: Vec::new(),
            removal_supported: false,
            removable_orphan: false,
            group_identity_key: String::new(),
            fingerprint: String::new(),
        }
    }

    fn group(group_id: &str, system_item: bool, item_ids: &[&str]) -> StartupOwnerGroup {
        StartupOwnerGroup {
            group_id: group_id.to_string(),
            name: "Example App".to_string(),
            publisher: Some("Example Corp".to_string()),
            summary: None,
            summary_source: StartupSummarySource::Unavailable,
            version: Some("1.0.0".to_string()),
            icon_path: None,
            identity_confidence: StartupIdentityConfidence::Exact,
            item_ids: item_ids.iter().map(|item| (*item).to_string()).collect(),
            source_kinds: vec![StartupSourceKind::StartupFolder],
            triggers: vec![StartupTrigger::UserLogon],
            scopes: vec![StartupScope::CurrentUser],
            configured_state: StartupAggregateConfiguredState::AllEnabled,
            control_state: StartupAggregateControlState::AllToggleable,
            system_item,
        }
    }

    fn catalog(artifacts: Vec<StartupArtifact>, groups: Vec<StartupOwnerGroup>) -> StartupCatalog {
        let summary = StartupCatalogSummary {
            item_count: artifacts.len() as u64,
            group_count: groups.len() as u64,
            enabled_count: artifacts
                .iter()
                .filter(|item| item.configured_state == StartupConfiguredState::Enabled)
                .count() as u64,
            disabled_count: artifacts
                .iter()
                .filter(|item| item.configured_state == StartupConfiguredState::Disabled)
                .count() as u64,
            unknown_state_count: 0,
            elevation_required_count: 0,
            system_item_count: 0,
        };
        StartupCatalog {
            schema_version: 3,
            scan_id: "scan".to_string(),
            catalog_revision: "rev".to_string(),
            scanned_at_ms: 1,
            complete: true,
            artifacts,
            groups,
            coverage: Vec::new(),
            summary,
            elapsed_ms: 1,
        }
    }

    #[test]
    fn disables_enabled_user_startup_folder_task_and_autorun_entries() {
        let artifacts = vec![
            artifact("folder", StartupSourceKind::StartupFolder),
            artifact("task", StartupSourceKind::ScheduledTask),
            artifact("autorun", StartupSourceKind::AdvancedAutoRun),
        ];
        assert!(artifacts
            .iter()
            .all(|item| is_smart_recommended_startup_disable(item, false)));
        assert_eq!(
            recommended_startup_disable_item_ids(&catalog(artifacts, Vec::new())),
            vec!["folder", "task", "autorun"]
        );
    }

    #[test]
    fn keeps_services_registry_system_and_read_only_entries() {
        assert!(!is_smart_recommended_startup_disable(
            &artifact("service", StartupSourceKind::Service),
            false
        ));
        assert!(!is_smart_recommended_startup_disable(
            &artifact("registry", StartupSourceKind::RegistryRun),
            false
        ));
        assert!(!is_smart_recommended_startup_disable(
            &artifact("grouped", StartupSourceKind::StartupFolder),
            true
        ));
        let mut machine = artifact("machine", StartupSourceKind::StartupFolder);
        machine.scope = StartupScope::Machine;
        assert!(!is_smart_recommended_startup_disable(&machine, false));
        let mut managed = artifact("managed", StartupSourceKind::StartupFolder);
        managed.control_capability = StartupControlCapability::SystemManaged;
        assert!(!is_smart_recommended_startup_disable(&managed, false));
        let mut system = artifact("system", StartupSourceKind::StartupFolder);
        system.trust = StartupTrustState::System;
        assert!(!is_smart_recommended_startup_disable(&system, false));
    }

    #[test]
    fn keeps_security_input_method_driver_and_windows_targets() {
        let mut defender = artifact("defender", StartupSourceKind::StartupFolder);
        defender.display_name = "Windows Defender".to_string();
        defender.publisher = Some("Microsoft Corporation".to_string());
        defender.target.path = Some("C:\\Program Files\\Windows Defender\\msmpeng.exe".to_string());
        defender.target.executable_name = Some("msmpeng.exe".to_string());
        assert!(is_protected_startup_artifact(&defender, false));

        let mut sogou = artifact("sogou", StartupSourceKind::StartupFolder);
        sogou.display_name = "Sogou Input Method".to_string();
        assert!(is_protected_startup_artifact(&sogou, false));

        let mut nvidia = artifact("nvidia", StartupSourceKind::StartupFolder);
        nvidia.display_name = "NVIDIA Driver Helper".to_string();
        nvidia.publisher = Some("NVIDIA".to_string());
        assert!(is_protected_startup_artifact(&nvidia, false));

        let mut system_path = artifact("system-path", StartupSourceKind::StartupFolder);
        system_path.display_name = "System Helper".to_string();
        system_path.target.path = Some("C:\\Windows\\System32\\helper.exe".to_string());
        system_path.target.executable_name = Some("helper.exe".to_string());
        assert!(is_protected_startup_artifact(&system_path, false));
    }

    #[test]
    fn skips_disabled_entries_and_excludes_protected_groups() {
        let mut disabled = artifact("disabled", StartupSourceKind::StartupFolder);
        disabled.configured_state = StartupConfiguredState::Disabled;
        let catalog = catalog(
            vec![
                artifact("system-task", StartupSourceKind::ScheduledTask),
                disabled,
            ],
            vec![group("system", true, &["system-task"])],
        );
        assert!(recommended_startup_disable_item_ids(&catalog).is_empty());
    }

    #[test]
    fn identifies_update_related_entries_among_recommended_user_startups() {
        let mut updater = artifact("updater", StartupSourceKind::ScheduledTask);
        updater.display_name = "Example Updater".to_string();
        let catalog = catalog(
            vec![updater, artifact("app", StartupSourceKind::StartupFolder)],
            Vec::new(),
        );
        assert_eq!(
            update_related_recommended_startup_ids(&catalog),
            vec!["updater"]
        );
    }

    #[test]
    fn card_stats_match_the_frontend_startup_counts() {
        let mut enabled = artifact("enabled", StartupSourceKind::StartupFolder);
        enabled.item_id = "enabled".to_string();
        let mut disabled = artifact("disabled", StartupSourceKind::StartupFolder);
        disabled.item_id = "disabled".to_string();
        disabled.configured_state = StartupConfiguredState::Disabled;
        let mut orphan = artifact("orphan", StartupSourceKind::StartupFolder);
        orphan.item_id = "orphan".to_string();
        orphan.removable_orphan = true;
        let mut manual = artifact("manual", StartupSourceKind::StartupFolder);
        manual.item_id = "manual".to_string();
        manual.diagnostics = vec![StartupDiagnosticCode::MissingTarget];
        let mut protected_missing = artifact("protected-missing", StartupSourceKind::StartupFolder);
        protected_missing.item_id = "protected-missing".to_string();
        protected_missing.diagnostics = vec![StartupDiagnosticCode::MissingTarget];
        protected_missing.control_capability = StartupControlCapability::SystemManaged;
        let mut macos_stale = artifact("macos-stale", StartupSourceKind::BackgroundTask);
        macos_stale.item_id = "macos-stale".to_string();
        macos_stale.diagnostics = vec![StartupDiagnosticCode::MissingTarget];
        macos_stale.control_capability = StartupControlCapability::SystemManaged;

        let stats = startup_card_stats(&catalog(
            vec![
                enabled,
                disabled,
                orphan,
                manual,
                protected_missing,
                macos_stale,
            ],
            vec![
                group("enabled", false, &["enabled"]),
                group("disabled", false, &["disabled"]),
                group("orphan", false, &["orphan"]),
                group("manual", false, &["manual"]),
                group("protected-missing", false, &["protected-missing"]),
                group("macos-stale", false, &["macos-stale"]),
            ],
        ));
        assert_eq!(stats.total, 5);
        // Leftover groups with a known enabled state are counted in both the
        // enabled and leftover buckets, matching startupFilterCounts on the page.
        assert_eq!(stats.enabled, 4);
        assert_eq!(stats.disabled, 1);
        assert_eq!(stats.leftover, 3);
        // Enabled user entries remain smart-recommendable even when counted as leftovers.
        assert_eq!(stats.recommended_disable_count, 3);
    }

    #[test]
    fn card_stats_count_visible_owner_groups_like_the_startup_page() {
        let mut first = artifact("first", StartupSourceKind::StartupFolder);
        first.configured_state = StartupConfiguredState::Disabled;
        let second = artifact("second", StartupSourceKind::StartupFolder);
        let mut view_only = artifact("view-only-service", StartupSourceKind::Service);
        view_only.control_capability = StartupControlCapability::ViewOnly;
        view_only.configured_state = StartupConfiguredState::Enabled;
        let mut protected = artifact("protected-service", StartupSourceKind::Service);
        protected.control_capability = StartupControlCapability::SystemManaged;
        protected.configured_state = StartupConfiguredState::Enabled;

        let stats = startup_card_stats(&catalog(
            vec![first, second, view_only, protected],
            vec![
                group("grouped", false, &["first", "second"]),
                group("read-only", false, &["view-only-service"]),
                group("system", false, &["protected-service"]),
                group("protected-flag", true, &["view-only-service", "first"]),
            ],
        ));
        assert_eq!(stats.total, 2);
        assert_eq!(stats.enabled, 1);
        assert_eq!(stats.disabled, 0);
        assert_eq!(stats.leftover, 0);
    }
}
