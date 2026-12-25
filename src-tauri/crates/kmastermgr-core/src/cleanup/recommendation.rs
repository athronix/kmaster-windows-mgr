//! Cleanup smart-recommendation selection shared by desktop and service APIs.
//!
//! Mirrors the frontend rule-selection semantics: a rule is selected only when
//! Core marked it recommended and at least one selectable byte exists. Complete
//! source inventories exclude blocked sources from the bulk selection total,
//! with project rules still allowing `requiresClose` sources.

use super::{CleanupCategory, CleanupSourceBlockReason, CleanupSourceDetail, ScanRuleResult};

fn source_selectable(rule: &ScanRuleResult, source: &CleanupSourceDetail) -> bool {
    rule.selectable
        && (source.block_reason.is_none()
            || (rule.category == CleanupCategory::Project
                && source.block_reason == Some(CleanupSourceBlockReason::RequiresClose)))
}

fn bulk_selectable_bytes_for_rule(rule: &ScanRuleResult) -> u64 {
    if !rule.selectable {
        return 0;
    }
    if rule.sources_truncated
        || rule
            .sources
            .iter()
            .all(|source| source_selectable(rule, source))
    {
        return rule.bytes;
    }
    rule.sources
        .iter()
        .filter(|source| source_selectable(rule, source))
        .map(|source| source.bytes)
        .sum()
}

/// Returns the rule IDs the one-click smart cleanup plan selects, preserving
/// scan order.
pub fn recommended_cleanup_rule_ids(rules: &[ScanRuleResult]) -> Vec<String> {
    rules
        .iter()
        .filter(|rule| rule.recommended_selected && bulk_selectable_bytes_for_rule(rule) > 0)
        .map(|rule| rule.rule_id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cleanup::{CleanupGroup, RiskLevel, ScanItemStatus};

    fn rule(rule_id: &str, category: CleanupCategory) -> ScanRuleResult {
        ScanRuleResult {
            rule_id: rule_id.to_string(),
            category,
            group: CleanupGroup::System,
            risk: RiskLevel::Safe,
            default_selected: true,
            recommended_selected: true,
            bytes: 100,
            file_count: 1,
            available: true,
            selectable: true,
            status: ScanItemStatus::Found,
            running_processes: Vec::new(),
            requires_app_close: false,
            sources: Vec::new(),
            source_count: 0,
            sources_truncated: false,
            scan_elapsed_ms: 0,
        }
    }

    fn source(bytes: u64, block_reason: Option<CleanupSourceBlockReason>) -> CleanupSourceDetail {
        CleanupSourceDetail {
            path: "C:\\example".to_string(),
            bytes,
            file_count: 1,
            modified_at_ms: None,
            block_reason,
        }
    }

    #[test]
    fn selects_only_recommended_selectable_rules_with_bytes() {
        let mut not_recommended = rule("not-recommended", CleanupCategory::System);
        not_recommended.recommended_selected = false;
        let mut not_selectable = rule("not-selectable", CleanupCategory::System);
        not_selectable.selectable = false;
        let mut zero = rule("zero", CleanupCategory::System);
        zero.bytes = 0;
        let rules = vec![
            rule("recommended", CleanupCategory::System),
            not_recommended,
            not_selectable,
            zero,
        ];
        assert_eq!(recommended_cleanup_rule_ids(&rules), vec!["recommended"]);
    }

    #[test]
    fn truncated_sources_keep_the_rule_total_and_complete_sources_skip_blocked_bytes() {
        let mut truncated = rule("truncated", CleanupCategory::System);
        truncated.bytes = 500;
        truncated.sources_truncated = true;
        truncated.sources = vec![source(10, Some(CleanupSourceBlockReason::RequiresClose))];

        let mut complete = rule("complete", CleanupCategory::System);
        complete.bytes = 300;
        complete.sources = vec![
            source(120, None),
            source(180, Some(CleanupSourceBlockReason::RequiresClose)),
        ];

        let mut all_blocked = rule("all-blocked", CleanupCategory::System);
        all_blocked.bytes = 200;
        all_blocked.sources = vec![source(200, Some(CleanupSourceBlockReason::RequiresClose))];

        let rules = vec![truncated, complete, all_blocked];
        assert_eq!(
            recommended_cleanup_rule_ids(&rules),
            vec!["truncated", "complete"]
        );
    }

    #[test]
    fn project_rules_keep_requires_close_sources_selectable() {
        let mut project = rule("project", CleanupCategory::Project);
        project.bytes = 300;
        project.sources = vec![
            source(120, None),
            source(180, Some(CleanupSourceBlockReason::RequiresClose)),
        ];
        assert_eq!(recommended_cleanup_rule_ids(&[project]), vec!["project"]);
    }
}
