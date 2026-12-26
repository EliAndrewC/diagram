// Asks what a crate's declared `reads` cover: which changed paths are under one.

// Catches a declared read that no change is ever under, so that the tests that read the file are not run again.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_read_holds_the_paths_that_open_with_it_and_a_dot_the_tree() {
    assert!(crate::under("docs/a.md", "docs/") && crate::under("a", "."));
    assert!(!crate::under("docs/a.md", "rust/"));
    // a setting is the file a manifest names by either of its folder's names
    for (path, read) in [
        (".settings/knobs.json", "docs/settings/knobs.json"),
        (".settings/sheets/a.md", "docs/settings/sheets/"),
        ("docs/settings/knobs.json", ".settings/knobs.json"),
    ] {
        assert!(crate::under(path, read), "{path}");
    }
    let other = "docs/settings/knobs.json";
    assert!(!crate::under(".settings/a.json", other));
}
