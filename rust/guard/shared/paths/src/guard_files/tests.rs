// The guard-file list by name, which the guard and `make builder-done` share.

use super::{named, source};

#[test]
fn a_guard_file_is_named_by_its_path_and_a_suite_or_test_is_free() {
    // Asserts GUARD_EDIT_STATES_REASON.files_held.
    for held in [
        "/Makefile",
        "/rust/x/Makefile",
        "/scripts/make/gate.mk",
        "/scripts/gates/a-hooks.sh",
        "/scripts/hooks/a-hooks.sh",
        "/.claude/settings.json",
        "/tests/rolls.py",
        "/docs/settings/switches.json",
        "/rust/gate/crates/trials/work-budget.json",
        "/.settings/switches.json",
        "/.settings/switches.toml",
        "/.settings/work-budget.json",
        "/rust/guard/src/guards/a.rs",
        "/rust/guard/shared/src/lib.rs",
        "/rust/guard/Cargo.toml",
        "/rust/guard/shared/Cargo.toml",
        // a shared crate: its sources, its data files and its manifest
        "/rust/guard/shared/base/src/lib.rs",
        "/rust/guard/shared/hooks/src/guards/house_style_words.tsv",
        "/rust/guard/shared/queue/Cargo.toml",
        // a family crate: the same three
        "/rust/guard/run_state/src/lib.rs",
        "/rust/guard/command_rules/src/guards/a.rs",
        "/rust/guard/upkeep/Cargo.toml",
        "/rust/guard/session/src/guards/agent_model_rule.txt",
        "/rust/guard/builders/src/lib.rs",
        "/rust/guard/questions/Cargo.toml",
        "/rust/guard/tree_rules/Cargo.toml",
        "/scripts/hooks/l7r-guard.sh",
        "/scripts/hooks/l7r-hook",
        "/scripts/hooks/l7r-kept.sh",
        "/rust/guard/src/tests/a b.rs",
    ] {
        assert!(named(held), "{held}");
    }
    for free in [
        "/tests/hooks/test-a-hooks.sh",
        "/scripts/tests/hooks/test-a-hooks.sh",
        "/rust/guard/src/guards/a/tests.rs",
        "/rust/guard/src/tests/fixture.txt",
        "/rust/guard/shared/lane/src/tiers/tests.rs",
        "/rust/guard/shared/lane/README.md",
        "/rust/guard/session/src/guards/a/tests.rs",
        "/rust/guard/guide/03-guards.md",
        "/rust/gate/src/lib.rs",
        "/docs/Makefile.md",
        "/scripts/gates/review-gate.sh",
    ] {
        assert!(!named(free), "{free}");
    }
    assert!(source("/rust/guard/src/guards/a.rs"));
    assert!(!source("/Makefile"));
}
