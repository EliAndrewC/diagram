//! 468 T174: a fix-up carry onto `staging` meeting a conflict in a feature's `tasks.md` takes the union, never a stop - lane-174's
//! r231 (64585bd5df) edited 468 T165's open box where `staging` had archived it (the tick, `make land`), and lane-172's r229
//! (5405ca032a) edited 470 T122's where `staging` had filed others beside it: each kept at `refs/l7r/fixup-ended/` for a hand carry.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};

use super::super::{Ended, STAGING};

const TASKS: &str = "specs/468-x/tasks.md";

/// The tasks.md of three open boxes, each with its research line.
fn three() -> String {
    ["T1", "T2", "T3"]
        .iter()
        .flat_map(|t| {
            [
                "- [ ] ",
                *t,
                " the task ",
                *t,
                "\n      research: rendering\n",
            ]
        })
        .collect()
}

/// A repository whose `staging` wrote `ours` over [`three`] (and `rust/b.rs` where `code`), and a fix-up on the base writing
/// `theirs` and `rust/b.rs` (its own text): the repository and the fix-up.
fn world(tag: &str, ours: &str, theirs: &str, code: bool) -> (l7r_shared::tempdir::TempDir, Ended) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    put(p, "rust/b.rs", "b\n");
    commit(p, TASKS, &three());
    let base = git(p, &["rev-parse", "HEAD"]);
    if code {
        put(p, "rust/b.rs", "b staging\n");
    }
    commit(p, TASKS, ours);
    git(p, &["update-ref", STAGING, "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &base]);
    put(p, "rust/b.rs", "b mended\n");
    commit(p, TASKS, theirs);
    let fix = Ended {
        commit: git(p, &["rev-parse", "HEAD"]),
        repair: "r231".to_owned(),
        dropped: false,
    };
    (dir, fix)
}

/// r231's case: `staging` archived T2 and filed T4 where the fix-up edited T2's open box and filed T5 - the union: T2's archive over
/// its edit, both filed boxes, the fix-up's code carried; with no `hunks` (a carry of the whole fix-up), no compile check.
#[test]
fn a_tasks_md_conflict_is_carried_as_the_union() {
    let ours = three().replace("- [ ] T2 the task T2\n      research: rendering\n", "")
        + "- [ ] T4 filed on staging\n      research: rendering\n";
    let theirs = three().replace("the task T2", "the task T2, restated by the fix-up")
        + "- [ ] T5 filed by the fix-up\n      research: rendering\n";
    let (dir, fix) = world("lane-end-carry-tasks", &ours, &theirs, false);
    let p: &Path = dir.path();
    let quiet = || ();
    let to = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    let want = ours + "- [ ] T5 filed by the fix-up\n      research: rendering\n";
    assert_eq!(git(p, &["show", &format!("{to}:{TASKS}")]) + "\n", want);
    assert_eq!(git(p, &["show", &format!("{to}:rust/b.rs")]), "b mended");
}

/// A tick on `staging` wins over the fix-up's edit of the open box; two edits of one task's box stop, the path named with why; a
/// tasks.md taken beside a code file in conflict stops naming only the code file where no `hunks` are taken.
#[test]
fn a_tasks_md_the_union_cannot_settle_stops_naming_it() {
    let quiet = || ();
    let ticked = three().replace("- [ ] T2", "- [x] T2");
    let edited = three().replace("the task T2", "the task T2, edited");
    let (dir, fix) = world("lane-end-carry-tick", &ticked, &edited, false);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap();
    assert_eq!(git(p, &["show", &format!("{to}:{TASKS}")]) + "\n", ticked);
    let other = three().replace("the task T2", "the task T2, edited on staging");
    let (dir, fix) = world("lane-end-carry-two-edits", &other, &edited, false);
    let p: &Path = dir.path();
    let why = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap_err();
    assert!(
        why.starts_with(&format!(
            "its carry onto staging stops in conflict on {TASKS} ("
        )),
        "{why}"
    );
    let (dir, fix) = world("lane-end-carry-tasks-code", &ticked, &edited, true);
    let p: &Path = dir.path();
    let why = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap_err();
    assert_eq!(why, "its carry onto staging stops in conflict on rust/b.rs");
}

/// A tasks.md `staging` deleted where the fix-up edited it has no union to take: the carry stops naming it.
#[test]
fn a_tasks_md_one_side_deleted_stops() {
    let edited = three().replace("the task T2", "the task T2, edited");
    let ours = three() + "- [ ] T4 filed on staging\n";
    let (dir, fix) = world("lane-end-carry-tasks-gone", &ours, &edited, false);
    let p: &Path = dir.path();
    let tip = git(p, &["rev-parse", STAGING]);
    git(p, &["checkout", "-q", "--detach", &tip]);
    git(p, &["rm", "-q", TASKS]);
    git(p, &["commit", "-qm", "gone"]);
    git(p, &["update-ref", STAGING, "HEAD"]);
    let quiet = || ();
    let why = super::super::put(p, &fix, &fix.commit, false, "lane-174", "t", &quiet).unwrap_err();
    assert_eq!(
        why,
        format!("its carry onto staging stops in conflict on {TASKS}")
    );
}

/// 468 T177 (f242): with `hunks` (an ejected change's partial carry), a tasks.md the union cannot settle is taken hunk by hunk as
/// before 468 T174, never a stop - two edits of one box take `staging`'s side, and a tasks.md `staging` deleted stays absent.
#[test]
fn with_hunks_a_tasks_md_the_union_cannot_settle_is_taken_hunk_by_hunk() {
    let quiet = || ();
    let edited = three().replace("the task T2", "the task T2, edited");
    let other = three().replace("the task T2", "the task T2, edited on staging");
    let (dir, fix) = world("lane-end-carry-hunks-two-edits", &other, &edited, false);
    let p: &Path = dir.path();
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-174", "t", &quiet).unwrap();
    assert_eq!(git(p, &["rev-parse", STAGING]), to);
    assert_eq!(git(p, &["show", &format!("{to}:{TASKS}")]) + "\n", other);
    assert_eq!(git(p, &["show", &format!("{to}:rust/b.rs")]), "b mended");
    let ours = three() + "- [ ] T4 filed on staging\n";
    let (dir, fix) = world("lane-end-carry-hunks-gone", &ours, &edited, false);
    let p: &Path = dir.path();
    let tip = git(p, &["rev-parse", STAGING]);
    git(p, &["checkout", "-q", "--detach", &tip]);
    git(p, &["rm", "-q", TASKS]);
    git(p, &["commit", "-qm", "gone"]);
    git(p, &["update-ref", STAGING, "HEAD"]);
    let to = super::super::put(p, &fix, &fix.commit, true, "lane-174", "t", &quiet).unwrap();
    let names = git(p, &["ls-tree", "-r", "--name-only", &to]);
    assert!(!names.lines().any(|l| l == TASKS), "{names}");
    assert_eq!(git(p, &["show", &format!("{to}:rust/b.rs")]), "b mended");
}

/// Git's own failure is no conflict: a fix-up with no parent (its merge base `<commit>^` unread) is said as merge-tree's failure; a
/// tree the scratch index cannot read leaves every conflicted path to a hand.
#[test]
fn a_merge_tree_or_index_git_refuses_is_said() {
    let ours = three() + "- [ ] T4 filed on staging\n";
    let theirs = three() + "- [ ] T5 filed by the fix-up\n";
    let (dir, mut fix) = world("lane-end-carry-git-fails", &ours, &theirs, false);
    let p: &Path = dir.path();
    let tree = git(p, &["rev-parse", "HEAD^{tree}"]);
    fix.commit = git(p, &["commit-tree", &tree, "-m", "root"]);
    let quiet = || ();
    let why = super::super::put(p, &fix, &fix.commit, false, "lane-177", "t", &quiet).unwrap_err();
    assert!(why.starts_with("git merge-tree failed ("), "{why}");
    let stop = |path: &str| {
        (
            "100644".to_owned(),
            "0".repeat(40),
            "2".to_owned(),
            path.to_owned(),
        )
    };
    let stops = [stop(TASKS), stop(TASKS), stop("rust/b.rs")];
    let left = super::super::resolve(p, &"f".repeat(40), &stops, false).unwrap_err();
    assert_eq!(left, format!("{TASKS}, rust/b.rs"));
}
