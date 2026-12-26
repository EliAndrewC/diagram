// A red test's unit that names a path (`<path> named by <test file> test`, the lane's `attribute.rs`) gives the crates holding the
// failing files: the test's own, and the named path's where it is a crate's source. Read as a plain unit, every word before its step
// would go into `CRATE=`, and `make builder-checks CRATE=` would be given document paths and the words between them.

use super::super::Repair;

// A red entry with these units, as the lane files a gate's red test.
fn red(units: &[&str]) -> Repair {
    Repair {
        why: "red".to_owned(),
        kind: "fix".to_owned(),
        units: units.iter().map(|&u| u.to_owned()).collect(),
        ..Repair::default()
    }
}

// A red repair's units: documents, a crate's file outside `src/`, and two crates' sources.
#[test]
fn a_named_path_s_unit_names_the_test_s_crate_and_a_source_s_own() {
    let r = red(&[
        "docs/generated/make-targets.html named by rust/gate/crates/checks/src/checks/research_pointers/tests.rs test",
        "rust/gate/crates/downloads/CLAUDE.md named by rust/gate/crates/checks/src/checks/research_pointers/tests.rs test",
        "rust/gate/crates/tree/src/checks.rs named by rust/gate/crates/checks/src/checks/research_pointers/tests.rs test",
        "rust/guard/src/guards/download_copy_hooks.rs named by rust/gate/crates/checks/src/checks/research_pointers/tests.rs test",
        "specs/open/features/477-lane-builder-followups/tasks.md named by rust/gate/crates/checks/src/checks/research_pointers/tests.rs test",
    ]);
    assert_eq!(
        r.crates(),
        [
            "rust/gate/crates/checks",
            "rust/gate/crates/tree",
            "rust/guard"
        ]
    );
    assert!(r
        .command()
        .contains(" CRATE=\"rust/gate/crates/checks rust/gate/crates/tree rust/guard\""));
}

// Two documents that a test names: its crate alone.
#[test]
fn the_tier_s_repair_of_named_docs_names_the_test_s_crate_alone() {
    let r = red(&[
        "map-data/interactive/modals.md named by rust/gate/crates/reviews/src/reviews/agent_sync/tests.rs test",
        "map-data/interactive/modals-particular.md named by rust/gate/crates/reviews/src/reviews/agent_sync/tests.rs test",
    ]);
    assert_eq!(r.crates(), ["rust/gate/crates/reviews"]);
}

// A failing test's own file (`<file> test`) and a crate's unit keep their crates; a file no crate's `src/` holds names none.
#[test]
fn a_file_outside_every_crate_s_source_names_no_crate() {
    let r = red(&[
        "rust/gate/crates/land/src/land/tests.rs test",
        "rust/x lint",
        "docs/a.md test",
    ]);
    assert_eq!(r.crates(), ["rust/gate/crates/land", "rust/x"]);
}
