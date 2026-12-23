//! Deterministic plan construction from options; no I/O or capability probing.
use super::models::{BoostOptions, BoostPlan, BoostStep, BoostStepKind};

pub fn build_plan(options: &BoostOptions) -> BoostPlan {
    let mut steps = Vec::new();
    if options.memory_release {
        steps.push(BoostStep {
            id: "memory_release",
            kind: BoostStepKind::MemoryRelease,
        });
    }
    if options.process_cleanup {
        steps.push(BoostStep {
            id: "process_cleanup",
            kind: BoostStepKind::ProcessCleanup,
        });
    }
    BoostPlan {
        schema_version: 1,
        supported: !steps.is_empty(),
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_contains_only_memory_release() {
        let plan = build_plan(&BoostOptions::default());
        assert!(plan.supported);
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(plan.steps[0].id, "memory_release");
    }

    #[test]
    fn opt_in_process_cleanup_adds_step_after_memory() {
        let plan = build_plan(&BoostOptions {
            memory_release: true,
            process_cleanup: true,
        });
        assert!(plan.supported);
        assert_eq!(plan.steps.len(), 2);
        assert_eq!(plan.steps[0].kind, BoostStepKind::MemoryRelease);
        assert_eq!(plan.steps[1].kind, BoostStepKind::ProcessCleanup);
        let cleanup_only = build_plan(&BoostOptions {
            memory_release: false,
            process_cleanup: true,
        });
        assert_eq!(cleanup_only.steps.len(), 1);
    }

    #[test]
    fn empty_options_produce_unsupported_plan() {
        let plan = build_plan(&BoostOptions {
            memory_release: false,
            process_cleanup: false,
        });
        assert!(!plan.supported);
        assert!(plan.steps.is_empty());
    }
}
