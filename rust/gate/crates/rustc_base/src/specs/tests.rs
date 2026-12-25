// Asks what a crate's declared `reads` cover: that no file under `specs/` is under one, and which reads name one.

// Catches a filing of tasks that runs the tests of a crate declaring the whole tree.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test.
#[test]
fn a_file_under_specs_is_under_no_declared_read() {
    for read in [".", "specs/", "specs/open/", "F463/migration.md"] {
        assert!(!crate::under("specs/open/standalone-tasks/S7.md", read));
        assert!(!crate::under(
            "specs/closed/features/463-x/migration.md",
            read
        ));
    }
    assert!(crate::under("specs.md", ".") && !crate::under("docs/a.md", "rust/"));
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test.
#[test]
fn a_read_that_names_specs_is_known_by_path_or_by_id() {
    for read in [
        "specs",
        "specs/",
        "specs/open/features/",
        "F463/migration.md",
        "F498.T06",
        "S118",
        "S118.md",
    ] {
        assert!(crate::specs::named(read), "{read}");
    }
    for read in [
        ".", "docs/", "Makefile", "scripts/", "F/x", "S", "F12a/x", "",
    ] {
        assert!(!crate::specs::named(read), "{read}");
    }
}
