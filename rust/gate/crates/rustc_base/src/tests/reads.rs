// Asks what a crate's declared `reads` cover: which changed paths are under one.

// Catches a declared read by number that no change is ever under, so that the tests that read the file are not run again.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_read_declared_by_its_feature_s_number_is_found_in_either_layout() {
    for home in ["specs", "specs/open/features", "specs/closed/features"] {
        assert!(crate::under(
            &format!("{home}/463-x/migration.md"),
            "F463/migration.md"
        ));
        assert!(!crate::under(
            &format!("{home}/463-x/spec.md"),
            "F463/migration.md"
        ));
        assert!(!crate::under(
            &format!("{home}/464-x/migration.md"),
            "F463/migration.md"
        ));
    }
    assert!(!crate::under(
        "rust/463-x/migration.md",
        "F463/migration.md"
    ));
    assert!(crate::under("docs/a.md", "docs/") && crate::under("a", "."));
}
