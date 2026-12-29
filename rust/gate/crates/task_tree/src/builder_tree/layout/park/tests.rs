// `make layout-move STEP=park` and `make layout-restore STEP=park` on a scratch world: a mirror (the main checkout), the session
// clone under its `.clones/` that the cutover marked parked-pending, a pool tree of the clone with a commit of its own, every
// commit carried into the mirror, and the cutover's `layout` line on the mirror's lane log. The move and then the restore bring
// the world back; every precondition that does not hold refuses the move, nothing written; a move stopped part way is finished by
// the restore.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_lane::lane_log;
use karo_text::layout::PARKED_PENDING;
use serde_json::json;

use super::super::tests::{files, has};
use crate::builder_tree::run;
use crate::told::world;
use crate::world::{env, words};

fn layout(at: &Path, dir: &Path, verb: &str) -> karo_gate_core::Reply {
    run(&words(&["layout", verb, "park"]), at, &env(dir))
}

// The world after the cutover: the clone `<root>/.clones/sess` and its pool tree `sess-b1` (a commit ahead of the clone), both
// carried into the mirror under `refs/karo` and `staging`, the clone marked parked-pending, the cutover's line on the mirror's lane
// log. Returns (the clone, its tree).
fn after_cutover(root: &Path) -> (PathBuf, PathBuf) {
    let clone = root.join(".clones").join("sess");
    let (r, c) = (root.to_string_lossy(), clone.to_string_lossy());
    git(root, &["clone", "-q", &r, &c]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    commit(&clone, "work.txt", "the clone's own commit\n");
    let b1 = root.join(".clones").join("sess-b1");
    let b = b1.to_string_lossy();
    git(
        &clone,
        &["worktree", "add", "-q", "-b", "b1work", &b, "HEAD"],
    );
    commit(&b1, "b1.txt", "the tree's own commit\n");
    git(
        &clone,
        &["tag", "-a", "v1", "-m", "a tag, peeled to its commit"],
    );
    let tip = git(&b1, &["rev-parse", "HEAD"]);
    git(
        &clone,
        &["update-ref", "refs/karo/done/9001-T01", tip.trim()],
    );
    git(&clone, &["branch", "-q", "staging"]);
    git(
        root,
        &[
            "fetch",
            "-q",
            &c,
            "refs/karo/*:refs/karo/*",
            "staging:staging",
        ],
    );
    put(
        &clone.join(".git"),
        PARKED_PENDING,
        "{\"coordinator\":\"x\"}\n",
    );
    let line = json!({"verb": "move", "step": "cutover", "checkout": root, "clone": clone});
    lane_log::write::append(&root.join(".git"), "2026-11-26T11:00:00Z", "layout", &line).unwrap();
    (clone, b1)
}

fn head(at: &Path) -> String {
    git(at, &["rev-parse", "HEAD"]).trim().to_owned()
}

fn trees_of(clone: &Path) -> String {
    git(clone, &["worktree", "list", "--porcelain"])
}

#[test]
fn a_round_trip_parks_the_clone_and_the_restore_makes_it_again() {
    let (dir, root) = world("park-round-trip");
    let (clone, b1) = after_cutover(&root);
    let (clone_head, b1_head) = (head(&clone), head(&b1));
    let parked = root.join(".worktrees/.parked/sess.git");
    let record = root.join(".worktrees/.parked/sess.json");
    let other = root.join(".clones").join("diagram-research");
    std::fs::create_dir_all(&other).unwrap();
    let e = env(&dir);
    std::fs::create_dir_all(e.cache.join("sess-b1")).unwrap();

    let check = layout(&root, &dir, "check");
    assert_eq!(check.code, 0, "{}{}", check.stdout, check.stderr);
    let b1_said = format!(
        "git -C {} worktree remove {}",
        clone.display(),
        b1.display()
    );
    let moved = format!(
        "move {} to {}",
        clone.join(".git").display(),
        parked.display()
    );
    let left = format!("{} left standing", other.display());
    has(
        &check.stdout,
        &[
            "layout-check: step park (463 step 12) - 6 of 6 preconditions stand",
            "ok   run from a tree of the main checkout",
            "ok   the cutover's clone is",
            "ok   the clone is marked parked-pending",
            "ok   the clone is not parked yet",
            "ok   the clone's tree and its 1 old tree are clean",
            "every commit of the clone and its old trees is reachable from a ref of",
            &b1_said,
            &moved,
            "remove the clone's directory",
            &left,
        ],
    );

    let r = layout(&root, &dir, "move");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &[
            "layout-move: removed the old tree",
            "a `layout` line written",
        ],
    );
    assert!(!clone.exists() && !b1.exists());
    assert!(parked.join("HEAD").is_file() && record.is_file());
    assert!(other.is_dir(), "a clone not the cutover's is left standing");
    let parked_head = git(
        &root,
        &["--git-dir", &parked.to_string_lossy(), "rev-parse", "HEAD"],
    );
    assert_eq!(parked_head.trim(), clone_head);
    let log = lane_log::lines_of(&lane_log::write::path(&root.join(".git")));
    let line = log.iter().rev().find(|l| l["event"] == "layout").unwrap();
    assert_eq!(
        (line["verb"].as_str(), line["step"].as_str()),
        (Some("move"), Some("park"))
    );
    assert!(line["failed"].is_null(), "{line}");
    // parked: the check names it, and a second move is refused
    let again = layout(&root, &dir, "move");
    assert_eq!(again.code, 2, "{}{}", again.stdout, again.stderr);
    has(
        &again.stderr,
        &[
            "the clone is parked already",
            "make layout-restore STEP=park",
        ],
    );

    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 0, "{}{}", back.stdout, back.stderr);
    has(
        &back.stdout,
        &[
            "layout-restore: put the parked",
            "made again",
            "; its build cache warm",
            "1 old tree made again: 0 of its build caches cold",
            "step 11 not yet run, the tools still read the old shape: make layout-restore STEP=cutover follows directly",
            "a `layout` line written",
        ],
    );
    assert_eq!(head(&clone), clone_head);
    assert_eq!(head(&b1), b1_head);
    assert!(clone.join("work.txt").is_file() && b1.join("b1.txt").is_file());
    assert!(git(&clone, &["status", "--porcelain"]).trim().is_empty());
    assert!(trees_of(&clone).contains(&b1.display().to_string()));
    assert!(!parked.exists() && !record.exists());
    // the round trip closes: the move's precondition stands again
    let after = layout(&root, &dir, "check");
    assert_eq!(after.code, 0, "{}{}", after.stdout, after.stderr);
}

#[test]
fn a_cold_cache_is_counted_on_the_restore() {
    let (dir, root) = world("park-cold");
    let (clone, b1) = after_cutover(&root);
    let b2 = root.join(".clones").join("sess-b2");
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &b2.to_string_lossy(),
            "HEAD",
        ],
    );
    let b2_head = head(&b2);
    assert_eq!(layout(&root, &dir, "move").code, 0);
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 0, "{}{}", back.stdout, back.stderr);
    has(
        &back.stdout,
        &[
            "(on b1work); its build cache cold",
            "(detached); its build cache cold",
            "2 old trees made again: 2 of their build caches cold",
        ],
    );
    assert_eq!(head(&b2), b2_head);
    assert_eq!(
        git(&b1, &["symbolic-ref", "HEAD"]).trim(),
        "refs/heads/b1work"
    );
}

#[test]
fn a_tree_git_cannot_make_again_stops_the_restore_and_a_second_run_finishes_it() {
    let (dir, root) = world("park-restore-stops");
    let (clone, b1) = after_cutover(&root);
    assert_eq!(layout(&root, &dir, "move").code, 0);
    // a dangling link at the tree's place: no path to the grounds (`exists` follows it), one to git
    std::os::unix::fs::symlink("nowhere", &b1).unwrap();
    let r = layout(&root, &dir, "restore");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &[
            "layout-restore: STOPPED",
            "git worktree add",
            "run make layout-restore STEP=park again",
        ],
    );
    assert!(
        clone.join("work.txt").is_file() && root.join(".worktrees/.parked/sess.json").is_file()
    );
    std::fs::remove_file(&b1).unwrap();
    let again = layout(&root, &dir, "restore");
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    has(
        &again.stdout,
        &["stands - left as it is", "1 old tree made again"],
    );
}

#[test]
fn every_ground_not_standing_is_named_and_the_move_writes_nothing() {
    let (dir, root) = world("park-grounds");
    let (clone, b1) = after_cutover(&root);
    std::fs::remove_file(clone.join(".git").join(PARKED_PENDING)).unwrap();
    put(&b1, "b1.txt", "changed\n");
    git(&clone, &["checkout", "-q", "-b", "loose"]);
    commit(&clone, "loose.txt", "carried nowhere\n");
    put(&clone, "stray.txt", "uncommitted\n");
    let gone = root.join(".clones").join("sess-b2");
    let g = gone.to_string_lossy();
    git(&clone, &["worktree", "add", "-q", "--detach", &g, "HEAD"]);
    std::fs::remove_dir_all(&gone).unwrap();
    let before = files(&dir);
    let check = layout(&root, &dir, "check");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    let dirty_b1 = format!("NOT  {} holds 1 uncommitted path", b1.display());
    let dirty_clone = format!("NOT  {} holds 1 uncommitted path", clone.display());
    let missing = format!("NOT  the old tree {} is gone from disk", gone.display());
    has(
        &check.stdout,
        &[
            "3 of 8 preconditions stand",
            "NOT  the clone is not marked parked-pending",
            "make layout-move STEP=cutover (463 step 8) first",
            &dirty_clone,
            &dirty_b1,
            &missing,
            "worktree prune",
            "NOT  1 commit tip of the clone",
            "refs/heads/loose",
            "push or carry it",
        ],
    );
    let r = layout(&root, &dir, "move");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    has(&r.stderr, &["layout-move: refused - nothing written: step park (463 step 12) waits on 5 preconditions"]);
    assert_eq!(files(&dir), before);
    // nothing to restore: no record
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 2, "{}{}", back.stdout, back.stderr);
    has(&back.stderr, &["the park has not run", "sess.json"]);
}

#[test]
fn from_the_clone_or_with_no_cutover_line_the_move_is_refused() {
    let (dir, root) = world("park-where");
    let (clone, _) = after_cutover(&root);
    let here = layout(&clone, &dir, "check");
    assert_eq!(here.code, 1, "{}{}", here.stdout, here.stderr);
    has(
        &here.stdout,
        &[
            "NOT  this tree's common directory is the clone's",
            "run it from the coordinator's tree",
        ],
    );
    let (dir2, root2) = world("park-no-line");
    let bare = layout(&root2, &dir2, "check");
    assert_eq!(bare.code, 1, "{}{}", bare.stdout, bare.stderr);
    has(
        &bare.stdout,
        &[
            "NOT  the checkout's lane log",
            "names no cutover's clone",
            "1 of 2 preconditions",
        ],
    );
    let r = layout(&root2, &dir2, "move");
    assert_eq!(r.code, 2);
    let back = layout(&root2, &dir2, "restore");
    assert_eq!(back.code, 2);
    has(&back.stderr, &["names no cutover's clone"]);
}

#[test]
fn a_move_stopped_part_way_names_the_restore_which_finishes_it() {
    let (dir, root) = world("park-stopped");
    let (clone, b1) = after_cutover(&root);
    git(&clone, &["worktree", "lock", &b1.to_string_lossy()]);
    let r = layout(&root, &dir, "move");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &["layout-move: STOPPED", "make layout-restore STEP=park"],
    );
    assert!(clone.join(".git").is_dir() && b1.is_dir());
    let log = lane_log::lines_of(&lane_log::write::path(&root.join(".git")));
    let line = log.iter().rev().find(|l| l["event"] == "layout").unwrap();
    assert!(line["failed"].is_string(), "{line}");
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 0, "{}{}", back.stdout, back.stderr);
    let left = format!("{} stands - left as it is", clone.join(".git").display());
    let tree_left = format!(
        "{} is a tree of the clone already - left as it is",
        b1.display()
    );
    has(&back.stdout, &[&left, &tree_left, "0 old trees made again"]);
    assert!(!root.join(".worktrees/.parked/sess.json").exists());
}

#[test]
fn a_restore_onto_an_occupied_path_is_refused_and_writes_nothing() {
    let (dir, root) = world("park-occupied");
    let (clone, b1) = after_cutover(&root);
    assert_eq!(layout(&root, &dir, "move").code, 0);
    put(&clone, "squatter.txt", "here first\n");
    put(&b1, "squatter.txt", "here first\n");
    let before = files(&dir);
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 2, "{}{}", back.stdout, back.stderr);
    let c = format!("{} stands and is not empty", clone.display());
    let b = format!("{} stands and is no tree of the clone", b1.display());
    has(
        &back.stderr,
        &["layout-restore: refused - nothing written", &c, &b],
    );
    assert_eq!(files(&dir), before);
    // the parked .git gone too: nothing to put back
    std::fs::remove_dir_all(&clone).unwrap();
    std::fs::remove_dir_all(&b1).unwrap();
    std::fs::remove_dir_all(root.join(".worktrees/.parked/sess.git")).unwrap();
    let lost = layout(&root, &dir, "restore");
    assert_eq!(lost.code, 2, "{}{}", lost.stdout, lost.stderr);
    has(&lost.stderr, &["neither", "sess.git"]);
}

// `path` given the Unix mode `mode` (a test's way to make one step of the move or the restore fail: the tests run unprivileged).
fn mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_ref_to_no_commit_is_no_tip_and_a_tree_git_cannot_read_is_named() {
    let (dir, root) = world("park-unreadable");
    let (clone, b1) = after_cutover(&root);
    put(&clone.join(".git"), "blob.txt", "a blob a ref names\n");
    let sha = git(&clone, &["hash-object", "-w", ".git/blob.txt"]);
    git(&clone, &["update-ref", "refs/blobs/one", sha.trim()]);
    put(&b1, ".git", "gitdir: /nowhere/at/all\n");
    let check = layout(&root, &dir, "check");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    let unread = format!("NOT  git status could not read {}", b1.display());
    has(
        &check.stdout,
        &[
            &unread,
            "the park removes only a tree it can read clean",
            "every commit of the clone and its old trees is reachable",
        ],
    );
}

#[test]
fn a_lane_log_that_cannot_be_written_is_said_and_the_move_stands() {
    let (dir, root) = world("park-log-locked");
    let (clone, _) = after_cutover(&root);
    let log = lane_log::write::path(&root.join(".git"));
    mode(&log, 0o444);
    let r = layout(&root, &dir, "move");
    mode(&log, 0o644);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(&r.stdout, &["the `layout` line could NOT be written"]);
    assert!(!clone.exists());
}

#[test]
fn a_record_that_cannot_be_written_stops_the_move_before_anything_is_removed() {
    let (dir, root) = world("park-no-record");
    let (clone, b1) = after_cutover(&root);
    put(
        &root.join(".worktrees"),
        ".parked",
        "a file where the directory goes\n",
    );
    let r = layout(&root, &dir, "move");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(&r.stderr, &["layout-move: STOPPED", "sess.json"]);
    assert!(clone.join(".git").is_dir() && b1.is_dir());
}

#[test]
fn a_git_dir_that_cannot_move_stops_the_move_and_the_restore_finishes_it() {
    let (dir, root) = world("park-no-rename");
    let (clone, b1) = after_cutover(&root);
    mode(&clone, 0o555);
    let r = layout(&root, &dir, "move");
    mode(&clone, 0o755);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let said = format!("{} to ", clone.join(".git").display());
    has(&r.stdout, &["removed the old tree"]);
    has(&r.stderr, &["layout-move: STOPPED", &said]);
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 0, "{}{}", back.stdout, back.stderr);
    has(
        &back.stdout,
        &["stands - left as it is", "1 old tree made again"],
    );
    assert!(b1.join("b1.txt").is_file());
}

#[test]
fn a_clone_that_cannot_be_removed_stops_the_move_after_its_git_dir_is_parked() {
    let (dir, root) = world("park-no-remove");
    let (clone, _) = after_cutover(&root);
    put(&clone.join(".git/info"), "exclude", "kept/\n");
    let kept = clone.join("kept");
    put(&kept, "ignored.txt", "ignored, so the tree reads clean\n");
    mode(&kept, 0o555);
    let r = layout(&root, &dir, "move");
    mode(&kept, 0o755);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(&r.stdout, &["layout-move: moved"]);
    has(
        &r.stderr,
        &["layout-move: STOPPED", "make layout-restore STEP=park"],
    );
    assert!(root.join(".worktrees/.parked/sess.git/HEAD").is_file());
}

#[test]
fn a_clone_path_the_restore_cannot_make_or_fill_stops_it() {
    let (dir, root) = world("park-restore-blocked");
    let (clone, _) = after_cutover(&root);
    assert_eq!(layout(&root, &dir, "move").code, 0);
    // a file where the clone's directory goes: no directory made
    put(clone.parent().unwrap(), "sess", "a file\n");
    let r = layout(&root, &dir, "restore");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let said = format!("layout-restore: STOPPED - {}", clone.display());
    has(&r.stderr, &[&said]);
    // an empty directory nobody may write to: the parked .git not put back
    std::fs::remove_file(&clone).unwrap();
    std::fs::create_dir(&clone).unwrap();
    mode(&clone, 0o555);
    let r = layout(&root, &dir, "restore");
    mode(&clone, 0o755);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let said = format!("sess.git to {}", clone.join(".git").display());
    has(&r.stderr, &["layout-restore: STOPPED", &said]);
    let again = layout(&root, &dir, "restore");
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
}

#[test]
fn a_record_the_restore_cannot_remove_stops_it() {
    let (dir, root) = world("park-record-stays");
    let (clone, b1) = after_cutover(&root);
    git(&clone, &["worktree", "lock", &b1.to_string_lossy()]);
    assert_eq!(layout(&root, &dir, "move").code, 1);
    let parked = root.join(".worktrees/.parked");
    mode(&parked, 0o555);
    let r = layout(&root, &dir, "restore");
    mode(&parked, 0o755);
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(&r.stderr, &["layout-restore: STOPPED", "sess.json"]);
    assert!(parked.join("sess.json").is_file());
}

// A stash below the top of the clone's stash list is on no ref (`refs/stash` names only the top), so the check of what is
// reachable reads the list's reflog too. Without that, an older stash would be lost with the clone and never named.
#[test]
fn every_entry_of_the_clones_stash_list_is_a_tip() {
    let (dir, root) = world("park-stash");
    let (clone, _) = after_cutover(&root);
    put(&clone, "work.txt", "set aside first\n");
    git(&clone, &["stash", "push", "-q", "-m", "older"]);
    put(&clone, "work.txt", "set aside second\n");
    git(&clone, &["stash", "push", "-q", "-m", "newer"]);
    let older = git(&clone, &["rev-parse", "stash@{1}"]).trim().to_owned();
    let check = layout(&root, &dir, "check");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    let named = format!("{} (stash@{{1}})", &older[..10]);
    has(
        &check.stdout,
        &["NOT  2 commit tips of the clone", "refs/stash", &named],
    );
    // carried into the checkout, both stashes are reached
    let r = root.to_string_lossy();
    git(
        &clone,
        &[
            "push",
            "-q",
            &r,
            "refs/stash:refs/kept/top",
            &format!("{older}:refs/kept/older"),
        ],
    );
    let kept = layout(&root, &dir, "check");
    assert_eq!(kept.code, 0, "{}{}", kept.stdout, kept.stderr);
}

#[test]
fn after_step_13_deleted_the_park_the_check_reads_it_done_and_the_move_and_restore_refuse() {
    let (dir, root) = world("park-deleted");
    let (clone, _) = after_cutover(&root);
    let r = layout(&root, &dir, "move");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    // the park's deletion: the parked `.git`, the record and `.parked/` itself, removed by hand (no command deletes)
    std::fs::remove_dir_all(root.join(".worktrees/.parked")).unwrap();
    let before = files(&dir);
    let check = layout(&root, &dir, "check");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    let gone = format!(
        "neither the clone {}, its parked .git nor its record stands",
        clone.display()
    );
    has(
        &check.stdout,
        &[
            "2 of 3 preconditions stand",
            "ok   the cutover's clone is",
            "NOT  the park ran (its `layout` line of 2026-",
            &gone,
            "step 12 is done and step 13 deleted its park",
            "- nothing: step 12 is done and step 13 deleted its park",
        ],
    );
    for stale in [
        "parked-pending",
        "gone from disk",
        "not parked yet",
        "worktree remove",
        "remove the clone's directory",
    ] {
        assert!(!check.stdout.contains(stale), "{stale}: {}", check.stdout);
    }
    let again = layout(&root, &dir, "move");
    assert_eq!(again.code, 2, "{}{}", again.stdout, again.stderr);
    has(
        &again.stderr,
        &["waits on 1 precondition", "step 13 deleted its park"],
    );
    let back = layout(&root, &dir, "restore");
    assert_eq!(back.code, 2, "{}{}", back.stdout, back.stderr);
    has(
        &back.stderr,
        &["the park ran and step 13 deleted it", "a clone of origin"],
    );
    assert!(!back.stderr.contains("has not run"), "{}", back.stderr);
    assert_eq!(files(&dir), before);
}
