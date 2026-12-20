// 477 T656, RED FIRST: a paperwork dispatch's own tree (`make paperwork-tree FOR=<dispatch>`, the task crate's `paperwork_tree`) files
// its commits onto `staging` by `make file-staged` as the coordinator's tree does. Before it every linked tree but the registry's
// coordinator was refused as "a linked tree, not the clone", so spec-cycle, spec-amend and the close-out workflow committed in the
// coordinator's own tree, and the session kept out of it while they ran (the GM 2026-12-16: "shouldn't the orchestrator's work be
// able to always move forward immediately if what we're doing is just, like, filing stuff").

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{file, with_task, World, STAGED, TASKS_MD};

// A worktree of the fixture's main checkout under `.worktrees/`, detached at `staging`'s tip, as `make paperwork-tree` makes it - the
// paperwork mark written in its own git directory where `mark` is true.
fn tree(w: &World, name: &str, mark: bool) -> PathBuf {
    put(&w.root, ".git/info/exclude", ".worktrees/\n");
    let at = w.root.join(".worktrees").join(name);
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &at.to_string_lossy(),
            STAGING,
        ],
    );
    if mark {
        l7r_gate_task_base::paperwork_tree::mark(&at, "spec-cycle-481", "2026-12-17T00:00:00Z")
            .unwrap();
    }
    at
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_paperwork_tree_files_its_commits_onto_staging() {
    let w = World::new("file-staged-paperwork", STAGED);
    let paper = tree(&w, "paperwork-spec-cycle-481", true);
    // a spec-cycle's commit in its own tree, filed by COMMITTED=1
    put(&paper, TASKS_MD, &with_task("T10"));
    git(&paper, &["commit", "-qam", "481's amendment"]);
    let said = file_committed(&paper, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T10 filed"));
    // and its uncommitted filing, committed and filed as MSG= files the coordinator's
    put(&paper, TASKS_MD, &with_task("T11"));
    let said = file(&paper, "file T11", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(git(&w.root, &["show", &format!("{STAGING}:{TASKS_MD}")]).contains("T11 filed"));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_tree_under_worktrees_with_no_paperwork_mark_is_still_refused() {
    let w = World::new("file-staged-paperwork-unmarked", STAGED);
    let other = tree(&w, "paperwork-by-hand", false);
    put(&other, TASKS_MD, &with_task("T10"));
    let said = file(&other, "file it", &[], None);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr.contains("is a linked tree, not the clone"),
        "{}",
        said.stderr
    );
}
