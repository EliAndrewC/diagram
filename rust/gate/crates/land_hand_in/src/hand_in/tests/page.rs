// A hand-in whose delta changes the Makefile commits `docs/generated/make-targets.html` regenerated beside it, so that no landing
// carries a Makefile without its reference page, which would turn main's `make quick` red. A delta that leaves the Makefile alone
// leaves the page alone, even a stale one.

use super::super::run;
use super::{clear, commit, done, handed, landed, pool, CLONE};
use l7r_gate_cohort::make_docs;
use l7r_gate_core::ci::fixtures::put;

const BASE: &str = "all: ## [tests] the base\n\t@echo base\n";
const PAGE: &str = "docs/generated/make-targets.html";

// A pool whose clone holds a Makefile and its page as `make docs` writes them.
fn with_page(
    tag: &str,
) -> (
    l7r_base::tempdir::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let (dir, root, tree) = pool(tag);
    put(&root, "Makefile", BASE);
    assert_eq!(make_docs::write(&root).code, 0);
    commit(&root, "the Makefile and its page", &[]);
    super::handed_out(&root, &tree);
    (dir, root, tree)
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in.
#[test]
fn a_hand_in_that_changes_the_makefile_commits_its_page_regenerated() {
    let (_dir, root, tree) = with_page("hand-in-page");
    put(
        &tree,
        "Makefile",
        &format!("{BASE}new: ## [project] a new target\n\t@echo new\n"),
    );
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "the reason", ""),
        &CLONE,
        &clear,
    );
    landed(&said);
    assert_eq!(done(&root).1, format!("Makefile\n{PAGE}"));
    assert_eq!(
        make_docs::check(&tree).code,
        0,
        "{}",
        make_docs::check(&tree).stderr
    );
    super::has(
        &said.stdout,
        "docs/generated/make-targets.html regenerated: the Makefile changed (474 T39)",
    );
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in.
#[test]
fn a_hand_in_that_leaves_the_makefile_alone_leaves_the_page_alone() {
    let (_dir, root, tree) = with_page("hand-in-page-alone");
    // the clone's page made stale by hand: a hand-in that does not touch the Makefile carries no unrelated page
    commit(&root, "a stale page", &[(PAGE, "stale\n")]);
    super::handed_out(&root, &tree);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.rs");
    assert!(!said.stdout.contains("regenerated"), "{}", said.stdout);
}

#[test]
fn a_page_that_cannot_be_written_is_left_to_the_checks_that_read_it() {
    // a delta that deletes the Makefile names it, and the page cannot be read from a Makefile that is gone: nothing written, nothing said
    let dir = l7r_base::tempdir::TempDir::new("hand-in-page-gone");
    let staged = ["Makefile".to_owned()];
    assert_eq!(super::super::page::regenerated(dir.path(), &staged), "");
    assert!(!dir.path().join(PAGE).exists());
}
