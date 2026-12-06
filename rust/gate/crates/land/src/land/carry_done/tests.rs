//! `make land` carrying its tasks' done commits before anything else (451 T397 part (c)): a commit `make builder-done` kept is in HEAD
//! before the first pass asks, two are carried oldest first, a carry that stops lands nothing, and a dirty clone carries before it
//! lands alone.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::builder_pool;

use super::super::tests::{fx, has, Fx, NOTE};

/// The fixture's feature, as `make builder-done` keys its refs.
const F: &str = "449";

/// The landing of the fixture's T1 and T2 closes 449-x, so it writes and commits the feature report after the carry (468 T148).
const REPORT: &str =
    "449-x: its feature report, so T1 T2' tick can close the feature (written by the landing, 468 T148)\n";

/// A builder's linked worktree beside the clone, detached at its HEAD.
fn side(fx: &Fx) -> PathBuf {
    let tree = fx.dir.join("side");
    git(
        &fx.root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    tree
}

/// A commit of `rel` in `tree` from the clone's HEAD, its author's time `at`, kept under `refs/l7r/done/449-<task>`: its sha.
fn kept(fx: &Fx, tree: &Path, task: &str, rel: &str, at: u64) -> String {
    git(tree, &["checkout", "-q", "--detach", "main"]);
    put(tree, rel, &format!("{rel}\n"));
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", rel, &format!("--date=@{at}")]);
    let sha = git(tree, &["rev-parse", "HEAD"]);
    git(
        &fx.root,
        &["update-ref", &format!("refs/l7r/done/{F}-{task}"), &sha],
    );
    sha
}

/// The done refs the clone still keeps.
fn waiting(root: &Path) -> String {
    git(
        root,
        &["for-each-ref", "--format=%(refname)", "refs/l7r/done"],
    )
}

fn landed(fx: &Fx, tasks: &[&str]) -> Result<i32, String> {
    let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
    fx.land.land(&fx.root.join("specs/449-x"), &tasks, NOTE)
}

/// RED FIRST: the session's hand step, gone - `make builder-done` keeps T1's work, and the landing's first step carries it, so the
/// first pass (refusing here on the holding box) reads a HEAD that holds it, and the ref no longer says it waits.
#[test]
fn a_landing_carries_its_tasks_done_commit_before_its_first_pass() {
    let fx = fx("carry-done-first");
    let tree = side(&fx);
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: F.to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&fx.root.join(".git"), &[held]).unwrap();
    // the fixture's coordinator entry (476 T32) kept beside the held tree (476 T82)
    super::super::tests::layout::coordinator(&fx.root);
    put(&tree, "notes/built.txt", "built\n");
    let args = ["T1".to_owned(), F.to_owned()];
    let said = l7r_gate_task::builder_done::cli_with(&args, &fx.root, "449 T1: built", "");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let sha = git(&fx.root, &["rev-parse", "refs/l7r/done/449-T1"]);
    *fx.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&fx, &["T1"]), Ok(2));
    let (out, err) = fx.said();
    has(
        &out,
        "land: carrying 1 done commit(s) of T1 that HEAD does not hold, oldest first (451 T397)\n",
    );
    has(&out, &format!("carry: {} carried into", &sha[..10]));
    has(&err, "land: refused before anything ran");
    has(&err, "held by T9 nine");
    assert_eq!(
        std::fs::read_to_string(fx.root.join("notes/built.txt")).unwrap(),
        "built\n"
    );
    assert_eq!(waiting(&fx.root), "");
}

/// Two tasks' commits carried OLDEST FIRST by their author's time, whatever order they were made in; a task with no done ref and a
/// commit HEAD already holds carry nothing.
#[test]
fn done_commits_are_carried_oldest_first_and_a_held_one_is_left() {
    let fx = fx("carry-done-order");
    let tree = side(&fx);
    kept(&fx, &tree, "T1", "notes/newer.txt", 1_700_000_000);
    kept(&fx, &tree, "T2", "notes/older.txt", 1_600_000_000);
    *fx.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&fx, &["T1", "T2"]), Ok(2));
    assert_eq!(
        fx.subjects(),
        format!("{REPORT}notes/newer.txt\nnotes/older.txt")
    );
    has(&fx.said().0, "land: carrying 2 done commit(s) of T1 T2");
    // a ref whose commit HEAD holds (finished by hand, its author's time and subject in HEAD) carries nothing and is left
    let again = super::super::tests::fx("carry-done-held");
    git(&again.root, &["update-ref", "refs/l7r/done/449-T1", "HEAD"]);
    assert_eq!(landed(&again, &["T1"]), Ok(0));
    assert!(!again.said().0.contains("carrying"));
    assert_eq!(waiting(&again.root), "refs/l7r/done/449-T1");
}

/// A carry that stops - a code conflict no rule resolves - lands nothing: the first pass and the gate never run, and the refusal names
/// the commit, its hand command and the carry before it that stands.
#[test]
fn a_carry_that_stops_lands_nothing_and_names_its_hand_command() {
    let fx = fx("carry-done-stops");
    let tree = side(&fx);
    let first = kept(&fx, &tree, "T1", "notes/first.txt", 1_600_000_000);
    let stops = kept(&fx, &tree, "T2", "code.rs", 1_700_000_000);
    fx.in_delta("code.rs", "fn ours() {}\n");
    assert_eq!(landed(&fx, &["T1", "T2"]), Ok(2));
    let err = fx.said().1;
    has(&err, &format!("carry: STOPPED - {}", &stops[..10]));
    has(&err, &format!("land: refused before anything ran - nothing landed, nothing ticked: the done commit {} (refs/l7r/done/449-T2) did not carry", &stops[..10]));
    has(
        &err,
        &format!("carried before it, in HEAD and verified: {}", &first[..10]),
    );
    has(&err, &format!("`make carry COMMIT={stops}`"));
    assert!(!fx.log().contains("stamp --check"));
    assert!(fx.answers.asked.borrow().is_empty());
    assert_eq!(waiting(&fx.root), "refs/l7r/done/449-T2");
}

/// A dirty clone carries first, then its first pass refuses the uncommitted work, naming it (the dirty-clone route that landed it
/// alone retired, 461 T30): the carried commit is in HEAD either way.
#[test]
fn a_dirty_clone_carries_then_its_uncommitted_work_is_refused() {
    let fx = fx("carry-done-dirty");
    let tree = side(&fx);
    kept(&fx, &tree, "T1", "notes/built.txt", 1_600_000_000);
    put(&fx.root, "untracked.txt", "x");
    assert_eq!(landed(&fx, &["T1"]), Ok(2));
    has(&fx.said().0, "carry: ");
    has(
        &fx.said().1,
        "uncommitted changes in the clone, not this landing's: ?? untracked.txt",
    );
    assert!(fx.root.join("notes/built.txt").is_file());
}

/// The lane's batch line `449-1` naming `changes`, in the clone's `l7r-lane/lane.jsonl`, after a line of another batch and a torn
/// line, and followed by a `stop` of it, which ends no batch (the lane resumes it).
fn batch_line(fx: &Fx, changes: &[&str]) {
    let dir = fx.root.join(".git/l7r-lane");
    std::fs::create_dir_all(&dir).unwrap();
    let lines = [
        serde_json::json!({"event": "batch", "batch": "449-0", "changes": ["0000000000"]})
            .to_string(),
        "not json".to_owned(),
        serde_json::json!({"event": "batch", "batch": "449-1", "changes": changes}).to_string(),
        serde_json::json!({"event": "stop", "batch": "449-1", "why": "red"}).to_string(),
    ];
    std::fs::write(dir.join("lane.jsonl"), lines.join("\n") + "\n").unwrap();
}

/// RED FIRST (461 T52, D14): a lane batch's landing carries only the shas its batch line named - T1's, named short, is carried; T2's
/// ref, moved by a hand-in after the batch formed, is left waiting for the next batch, its commit never in this one.
#[test]
fn a_lane_batch_carries_only_the_commits_its_batch_line_names() {
    let mut fx = fx("carry-done-lane");
    let tree = side(&fx);
    let named = kept(&fx, &tree, "T1", "notes/named.txt", 1_600_000_000);
    let later = kept(&fx, &tree, "T2", "notes/later.txt", 1_700_000_000);
    batch_line(&fx, &[&named[..10]]);
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    *fx.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&fx, &["T1", "T2"]), Ok(2));
    assert_eq!(fx.subjects(), format!("{REPORT}notes/named.txt"));
    let out = fx.said().0;
    has(&out, &format!("land: lane batch 449-1: left 1 done commit(s) its batch line does not name, for a later batch (461 T52, D14): {}\n", &later[..10]));
    has(&out, "land: carrying 1 done commit(s) of T1 T2");
    assert_eq!(waiting(&fx.root), "refs/l7r/done/449-T2");
    // every waiting commit named: nothing left, nothing said of it
    let mut all = super::super::tests::fx("carry-done-lane-all");
    let tree = side(&all);
    let one = kept(&all, &tree, "T1", "notes/one.txt", 1_600_000_000);
    batch_line(&all, &[&one]);
    all.land.root = l7r_shared::env::Rooted::with(all.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    *all.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&all, &["T1"]), Ok(2));
    assert!(!all.said().0.contains("lane batch"));
    assert_eq!(all.subjects(), "notes/one.txt");
}

/// A batch no line of `lane.jsonl` names (the variable exported by hand, or no log), or one a `landed` line ended, is no lane batch:
/// the landing carries as before.
#[test]
fn a_batch_no_line_names_carries_as_before() {
    let mut fx = fx("carry-done-lane-none");
    let tree = side(&fx);
    kept(&fx, &tree, "T1", "notes/a.txt", 1_600_000_000);
    kept(&fx, &tree, "T2", "notes/b.txt", 1_700_000_000);
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-9")]);
    *fx.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&fx, &["T1", "T2"]), Ok(2));
    assert_eq!(fx.subjects(), format!("{REPORT}notes/b.txt\nnotes/a.txt"));
    assert!(!fx.said().0.contains("lane batch"));
    // a batch a `landed` line ended is no lane batch either: a by-hand run naming it carries every waiting commit
    let mut done = super::super::tests::fx("carry-done-lane-landed");
    let tree = side(&done);
    let one = kept(&done, &tree, "T1", "notes/one.txt", 1_600_000_000);
    kept(&done, &tree, "T2", "notes/two.txt", 1_700_000_000);
    batch_line(&done, &[&one]);
    let log = done.root.join(".git/l7r-lane/lane.jsonl");
    let landed_line =
        serde_json::json!({"event": "landed", "batch": "449-1", "landed": [&one]}).to_string();
    std::fs::write(
        &log,
        std::fs::read_to_string(&log).unwrap() + &landed_line + "\n",
    )
    .unwrap();
    done.land.root =
        l7r_shared::env::Rooted::with(done.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    *done.answers.holding.borrow_mut() = "T9 nine  <- the active task\n".to_owned();
    assert_eq!(landed(&done, &["T1", "T2"]), Ok(2));
    assert_eq!(
        done.subjects(),
        format!("{REPORT}notes/two.txt\nnotes/one.txt")
    );
    assert!(!done.said().0.contains("lane batch"));
}

/// 462 T650: done refs git could not read stop the landing with the reason, never read as no done commit to carry (a git given a
/// path with a NUL byte fails to start, as no fixture's git can be made to); the reason names both prefixes a hand-in ref is kept
/// under since 463 T151 (the task branches beside the done refs).
#[test]
fn done_refs_git_could_not_read_stop_the_landing() {
    let root = PathBuf::from("/r155\0root");
    let land = super::super::Land::new_in(
        &l7r_shared::env::Rooted::with(root, &[]),
        Path::new("/r155-scripts"),
    );
    let said = land.carry_done(Path::new("specs/449-x"), &["T1".to_owned()]);
    let why = said.unwrap_err();
    let head = format!(
        "land: the done commits (refs/l7r/done/, {}) could not be read in /r155",
        l7r_shared::builder_queue::task_refs::TASK_BRANCHES
    );
    assert!(
        why.starts_with(&head)
            && why.contains("git did not start (")
            && why.ends_with(") - run it again")
    );
}
