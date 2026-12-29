// The guard-file list by name, which the guard and `make builder-done` share.

use std::path::Path;

use super::{module_dirs, named, places, source};

#[test]
fn a_guard_file_is_named_by_its_path_and_a_suite_or_test_is_free() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.files_held.
    for held in [
        "/Makefile",
        "/scripts/make/gate.mk",
        "/scripts/gates/a-hooks.sh",
        "/scripts/hooks/a-hooks.sh",
        "/.claude/settings.json",
        "/tests/rolls.py",
        "/rust/shop/budgets.json",
        "/.settings/project/guards.toml",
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
        "/scripts/hooks/karo-guard.sh",
        "/scripts/hooks/karo-hook",
        "/scripts/hooks/karo-kept.sh",
        "/rust/guard/src/tests/a b.rs",
    ] {
        assert!(named(held), "{held}");
        // catches a guard file moved to where the look after a script does not go
        let within = |place: &&str| Path::new(&held[1..]).starts_with(place);
        let held_2 = places().iter().any(|p| within(&p));
        assert!(held_2, "{held}: under no place");
    }
    // by the settings' link, and below the root: held by name, where git is not asked
    for held in ["/docs/settings/switches.toml", "/rust/x/Makefile"] {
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

// Asserts GUARD_EDIT_STATES_REASON.files_held.
// Catches the project's own guards edited with no reason stated, whichever folder its names give for them.
#[test]
fn the_projects_own_guards_are_held_as_the_tools_are() {
    karo_project::testkit::shop();
    let own = karo_project::here().folder("guards").unwrap();
    assert!(places().contains(&own));
    assert_eq!(module_dirs().last().unwrap(), &format!("{own}/src/guards/"));
    for (rest, held) in [
        ("src/guards/a.rs", true),
        ("Cargo.toml", true),
        ("src/tests.rs", false),
        ("CLAUDE.md", false),
    ] {
        assert_eq!(named(&format!("/{own}/{rest}")), held, "{rest}");
    }
    // and the libraries they judge by
    let libraries = karo_project::here().list("guard-libraries");
    assert!(!libraries.is_empty());
    for library in libraries {
        assert!(places().contains(&library), "{library}");
        assert!(named(&format!("/{library}/src/a.rs")), "{library}");
        assert!(!named(&format!("/{library}/src/a/tests.rs")), "{library}");
    }
    assert!(!named(&format!("/x{own}/src/a.rs")));
    assert!(!named(&format!("/{own}-more/src/a.rs")));
}
