//! A pull's stale stubs (468 T74): a merge commit's plan.md read against its two parents.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_plan::plan::template::TEMPLATE;
use l7r_shared::tempdir::TempDir;

use super::super::super::unfinished::tests::repo;
use super::cli;

const PLAN: &str = "specs/468-x/plan.md";
const TASKS: &str = "specs/468-x/tasks.md";
/// a withdrawal ticked, then archived by a tick: tasks.md as it was, so the two sides' tasks merge as text
const DONE: &str = "specs/468-x/tasks-done.md";
const BASE_PLAN: &str = "# Plan\n\n### T66 the sixth\n\nFilled: done.\n\n";
const BASE_TASKS: &str = "# T\n- [ ] T66 six\n";
const OPEN: &str = "- [ ] T67 seven\n";
const GONE: &str = "- [x] T67 seven Withdrawn 2026-12-02: a duplicate\n";

fn stub(id: &str) -> String {
    TEMPLATE.replace("{T}", id)
}

fn head(root: &Path) -> String {
    git(root, &["rev-parse", "HEAD"]).trim().to_owned()
}

/// A commit of `files` on `root`'s HEAD; its sha.
fn commit(root: &Path, subject: &str, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", subject]);
    head(root)
}

/// The feature at a base commit, `main`'s side committed on it and reset away, the clone's side committed in its place, and `main`'s
/// merged in as a pull merges it: the repository and the clone's HEAD before the pull.
fn pulled(tag: &str, clone: &[(&str, &str)], main: &[(&str, &str)]) -> (TempDir, PathBuf, String) {
    let (dir, root) = repo(tag);
    let base = commit(
        &root,
        "the feature",
        &[(TASKS, BASE_TASKS), (PLAN, BASE_PLAN)],
    );
    let theirs = commit(&root, "main", main);
    git(&root, &["reset", "-q", "--hard", &base]);
    let before = commit(&root, "the clone", clone);
    git(&root, &["merge", "-q", "--no-edit", &theirs]);
    (dir, root, before)
}

fn plan(root: &Path) -> String {
    std::fs::read_to_string(root.join(PLAN)).unwrap()
}

#[test]
fn a_stub_beside_the_other_side_s_withdrawal_is_dropped_and_committed_either_way_round() {
    // 468 T70's 470 T35 case on a pull: one side filed T67 open with its stub, the other filed it and withdrew it, plan.md untouched -
    // so git takes the stub's side whole, and a merge driver would never have run
    let open_tasks = format!("{BASE_TASKS}{OPEN}");
    let open_plan = format!("{BASE_PLAN}{}", stub("T67"));
    let open = [(TASKS, open_tasks.as_str()), (PLAN, open_plan.as_str())];
    let gone = [(DONE, GONE)];
    for (clone, main) in [(&open[..], &gone[..]), (&gone[..], &open[..])] {
        let (_dir, root, before) = pulled("t74-pull", clone, main);
        // the old pull: the merge keeps the stub
        assert!(plan(&root).contains("### T67 "));
        let merge = head(&root);
        let got = cli(&root, &before);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        assert_eq!(
            got.stdout,
            format!("sync-with-main: 468 T74: the pull's stale stubs of closed tasks dropped - {PLAN} (T67)\n")
        );
        assert_eq!(plan(&root), BASE_PLAN);
        // committed on its own, on the merge, the tree clean
        assert_eq!(git(&root, &["rev-parse", "HEAD^"]).trim(), merge);
        assert_eq!(git(&root, &["status", "--porcelain"]), "");
        // run again, nothing more: HEAD is no merge now
        assert_eq!(cli(&root, &before).stdout, "");
    }
}

#[test]
fn an_open_task_s_stub_a_side_s_own_stub_a_filled_section_and_uncommitted_work_are_kept() {
    let open_tasks = format!("{BASE_TASKS}{OPEN}");
    let gone_tasks = format!("{BASE_TASKS}{GONE}");
    let with_stub = format!("{BASE_PLAN}{}", stub("T67"));
    let full = format!("{BASE_PLAN}### T67 the seventh\n\nFilled: built.\n");
    let other = [("specs/468-x/other.md", "other\n")];
    for clone in [
        // the other side holds T67 open too: its stub stands
        vec![(TASKS, open_tasks.as_str()), (PLAN, with_stub.as_str())],
        // the side that closed T67 holds its stub itself: its own, left for spec-lint and the plan review
        vec![(TASKS, gone_tasks.as_str()), (PLAN, with_stub.as_str())],
    ] {
        let (_dir, root, before) = pulled("t74-kept", &clone, &other);
        let was = plan(&root);
        assert_eq!(cli(&root, &before).stdout, "");
        assert_eq!(plan(&root), was);
    }
    // a section filled in beside the other side's withdrawal is a decision, left for the plan review
    let clone = [(TASKS, open_tasks.as_str()), (PLAN, full.as_str())];
    let (_dir, root, before) = pulled("t74-full", &clone, &[(DONE, GONE)]);
    assert_eq!(cli(&root, &before).stdout, "");
    assert_eq!(plan(&root), full);
    // the stale stub in a plan.md the clone holds edited, uncommitted: left
    let clone = [(TASKS, open_tasks.as_str()), (PLAN, with_stub.as_str())];
    let (_dir, root, before) = pulled("t74-dirty", &clone, &[(DONE, GONE)]);
    let dirty = format!("{with_stub}more\n");
    put(&root, PLAN, &dirty);
    assert_eq!(cli(&root, &before).stdout, "");
    assert_eq!(plan(&root), dirty);
}

#[test]
fn no_merge_another_merge_and_a_failed_commit_drop_nothing() {
    let (_dir, root) = repo("t74-none");
    let before = head(&root);
    // nothing merged: HEAD has no second parent - asked through the land command's own door too
    assert_eq!(cli(&root, &before).stdout, "");
    let door = crate::land::cli(&["--pull-stubs".to_owned(), before.clone()], &root);
    assert_eq!(
        (door.code, door.stdout.as_str(), door.stderr.as_str()),
        (0, "", "")
    );
    // a merge whose first parent is not the clone's HEAD before the pull: an older merge, not this pull's
    let open_tasks = format!("{BASE_TASKS}{OPEN}");
    let with_stub = format!("{BASE_PLAN}{}", stub("T67"));
    let clone = [(TASKS, open_tasks.as_str()), (PLAN, with_stub.as_str())];
    let (_dir, root, before) = pulled("t74-other", &clone, &[(DONE, GONE)]);
    let got = cli(&root, "HEAD^2");
    assert_eq!((got.stdout.as_str(), plan(&root) == with_stub), ("", true));
    // the commit refused (another git holds the index): said, nothing fails
    put(&root, ".git/index.lock", "");
    let got = cli(&root, &before);
    assert_eq!(got.code, 0);
    assert!(
        got.stderr
            .starts_with("land --pull-stubs: nothing dropped - the commit failed: "),
        "{}",
        got.stderr
    );
}
