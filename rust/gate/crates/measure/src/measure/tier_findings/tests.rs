//! The figures' command over a scratch clone (feature 464 T06).

use l7r_gate_core::ci::fixtures::{put, repo, scratch};

use super::cli;

#[test]
fn the_figures_are_a_row_a_class_and_a_directory_in_no_repository_is_said() {
    let dir = repo("tier-findings");
    put(&dir.path().join(".git"), "l7r-lane/findings.jsonl", "{\"event\":\"finding\",\"batch\":\"b\",\"id\":\"f1\",\"class\":\"scope\",\"dependent\":false,\"occurred\":true}\n{\"event\":\"reviewed\",\"batch\":\"b\"}\n");
    let said = cli(&[], dir.path());
    assert_eq!(said.code, 0);
    assert!(
        said.stdout.contains("over 1 batch review(s)"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout
            .contains("  scope             1          0         1  scope only"),
        "{}",
        said.stdout
    );
    let none = scratch("tier-findings-none");
    assert!(cli(&[], none.path())
        .stderr
        .contains("is in no git repository"));
}
