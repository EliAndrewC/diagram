// What a builder filed with `make task-add` in the tree of a task found already built is filed onto `staging` before the withdrawal.

use l7r_gate_core::ci::fixtures::{task_file, tasks};

use super::super::super::super::branches;
use super::*;

const SPEC: &str =
    "# Feature\n\n**Status**: Draft\n**Approved**: the GM, 2026-12-01, \"please build this one\"\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

#[test]
fn a_filing_is_filed_onto_staging_and_the_task_then_withdrawn() {
    let (_dir, root, tree) = world("built-filed");
    commit(&root, "its spec", &[(&format!("{HOME}/spec.md"), SPEC)]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    tasks(&tree, HOME, &["T03 found", "T04 found too"]);
    let said = ran(&tree, "commit 0123abcd holds it");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "builder-done: F9001.T03, F9001.T04 filed onto staging\n",
    );
    has(&said.stdout, "9001 T01 withdrawn as already built");
    let now = tip(&root);
    has(&of(&root, &now, "T03"), "- [ ] T03 ");
    has(&of(&root, &now, "T04"), "- [ ] T04 ");
    has(&of(&root, &now, "T01"), "- [x] T01 ");
    // the filing a commit of its own, naming whose it is
    let subject = git(&root, &["log", "-1", "--format=%s", &format!("{now}^")]);
    has(
        &subject,
        "F9001.T03, F9001.T04 filed by the builder of 9001 T01",
    );
    assert!(!held(&root));
}

// Nothing is filed of a tree that carries more than filings: the held task's own section begun, or code beside a filing.
#[test]
fn a_filing_beside_other_work_is_left_and_refused_with_it() {
    for (tag, rel) in [
        ("built-filed-own", task_file(HOME, "T01")),
        ("built-filed-code", "rust/lib.rs".to_owned()),
        ("built-filed-spec", format!("{HOME}/notes.md")),
    ] {
        let (_dir, root, tree) = world(tag);
        let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
        tasks(&tree, HOME, &["T03 found"]);
        put(&tree, &rel, "begun\n");
        let said = ran(&tree, "commit 0123abcd holds it");
        refused(&root, &tree, &said, "carries a change", (&was, &head));
        has(&said.stderr, &rel);
        let route = format!("git -C {} clean -fdq -- specs/", tree.display());
        assert_eq!(said.stderr.contains(&route), rel.starts_with("specs/"));
        assert!(tree.join(task_file(HOME, "T03")).is_file());
    }
}

// A filing the door holds back, its feature's spec never reviewed, is not said to be filed: the door exits 0 all the same.
#[test]
fn a_filing_the_door_holds_back_stays_in_the_tree() {
    let (_dir, root, tree) = world("built-filed-held-back");
    let head = git(&tree, &["rev-parse", "HEAD"]);
    tasks(&tree, HOME, &["T03 found"]);
    let said = ran(&tree, "c");
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(&said.stderr, "F9001.T03 not filed onto staging");
    has(&said.stderr, "held back");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(tree.join(task_file(HOME, "T03")).is_file());
    assert!(held(&root) && of(&root, &tip(&root), "T01").starts_with("- [ ]"));
}

// A filing the door refuses (no `staging` to file it onto) is put back uncommitted, so that the same command run again takes it.
#[test]
fn a_filing_the_door_refuses_stays_in_the_tree_uncommitted() {
    let (_dir, root, tree) = world("built-filed-no-door");
    let head = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "-d", branches::STAGING]);
    tasks(&tree, HOME, &["T03 found"]);
    let said = ran(&tree, "c");
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, "F9001.T03 not filed onto staging");
    has(&said.stderr, "does not exist");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(tree.join(task_file(HOME, "T03")).is_file());
    has(
        &git(&tree, &["status", "--porcelain", "-uall"]),
        "F9001.T03",
    );
    assert!(held(&root));
}
