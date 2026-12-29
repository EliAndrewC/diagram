// A done commit `staging` lacks is listed with what it waits on: a lost hand-in, a fix-up its batch carries or that its ended batch
// leaves, a task branch, a build half's branch. A held tree's branch, a take-main merge and a fix-up whose carried copy `staging`
// holds are not listed. And the hand-in's line names the tasks built here.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use serde_json::json;

use crate::builder_tree::{self, Env};
use crate::told::{layout_world, Told};
use crate::world::{common_of, env, words};

// The fixture's coordinator's tree in the new layout, `*.profraw` ignored, its environment, and the tree `tasks` took.
pub(super) fn held(tag: &str, tasks: &str) -> (Told, PathBuf, Env, PathBuf) {
    held_with(tag, tasks, "")
}

// [`held`], the task map's text being `map`: written before the take, since a process reads the map once.
pub(super) fn held_with(tag: &str, tasks: &str, map: &str) -> (Told, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    commit(&root, ".gitignore", "*.profraw\n");
    if !map.is_empty() {
        commit(&root, "specs/task-map.tsv", map);
    }
    crate::world::develops(&root);
    let e = env(&dir);
    let took = builder_tree::run(&words(&["take", tasks, "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

#[test]
fn every_done_ref_staging_lacks_is_listed_with_what_it_waits_on() {
    let (_dir, root, _e, tree) = held("done-off-staging", "T01");
    let off = || super::super::off_staging(&root);
    // no staging (the origin setting): nothing asked
    assert_eq!(off(), "");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(off(), "");
    // a hand-in staging holds: nothing said
    let on = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T01", &on]);
    assert_eq!(off(), "");
    // a staged hand-in staging lacks (a lost commit): named, and what puts it there
    put(&tree, "scripts/b.py", "y = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T02: lost"]);
    let lost = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T02", &lost]);
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T02", "commit": lost, "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert_eq!(
        off(),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/karo/done/9001-T02 {} - NEVER REACHED STAGING (lost work): make carry COMMIT={lost} in a tree at staging, then make file-staged\n", &lost[..10])
    );
}

#[test]
fn a_lane_fix_up_staging_lacks_waits_on_its_batch_never_lost_work() {
    // a fix-up (a `done` line with `repair_of` and no base) stands on neither staging nor origin/main while its batch runs, and the
    // batch's end carries it onto staging: called lost work, it would be carried twice
    let (_dir, root, _e, tree) = held("done-fixup-off", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/c.py", "z = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T03: the batch's fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T03", &fix]);
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T03", "commit": fix, "repair_of": "r88"});
    builder_tree::log_in(&common_of(&root), &line);
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/karo/done/9001-T03 {} (the lane's repair r88) - waits on its batch, which carries it: make lane\n", &fix[..10])
    );
    // a repair handed in to staging (`base` `staged`) that staging lacks is lost work
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T03", "commit": fix, "repair_of": "r89", "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert!(super::super::off_staging(&root).contains("NEVER REACHED STAGING (lost work)"));
}

#[test]
fn a_fix_up_whose_batch_the_lane_ended_is_named_closable_by_repair_moot_not_waiting_on_its_batch() {
    // no batch carries a fix-up whose batch has ended, so make repair-moot is what closes it
    let (_dir, root, _e, tree) = held("done-fixup-ended", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/d.py", "w = 1\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-qm", "9001 T04: the ended batch's fix-up"],
    );
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T04", &fix]);
    let done = json!({"event": "done", "tree": tree, "detail": "9001 T04", "commit": fix, "repair_of": "r124"});
    builder_tree::log_in(&common_of(&root), &done);
    let lane = common_of(&root).join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let entry =
        json!({"repair": "r124", "kind": "fixup", "batch": "lane-78", "tasks": ["9001:T04"]});
    std::fs::write(lane.join("repairs.jsonl"), format!("{entry}\n")).unwrap();
    let mut log = [
        json!({"event": "batch", "batch": "lane-78", "changes": []}),
        json!({"event": "fixup", "batch": "lane-78", "repair": "r124"}),
    ]
    .map(|l| format!("{l}\n"))
    .concat();
    std::fs::write(lane.join("lane.jsonl"), &log).unwrap();
    // its batch still awaiting it: it waits on its batch
    assert!(super::super::off_staging(&root)
        .contains("(the lane's repair r124) - waits on its batch, which carries it: make lane"));
    // its batch ended: no batch carries it, and the command that closes it is named
    let ended = json!({"event": "landed", "batch": "lane-78", "landed": [], "ended": {"why": "superseded"}});
    log = format!("{log}{ended}\n");
    std::fs::write(lane.join("lane.jsonl"), &log).unwrap();
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/karo/done/9001-T04 {} (the lane's repair r124) - its batch lane-78 has ended, so none carries it: close it with make repair-moot R=r124 REASON=\"<why it is moot, two words or more>\"\n", &fix[..10])
    );
}

#[test]
fn a_hand_in_names_each_task_built_here_after_its_handed_in_line() {
    // an `ALSO=` task is named where `handed in to the lane` stands, so that the session sees it passed over until its tick
    let also = ["T115".to_owned(), "T116".to_owned()];
    let got = super::super::whole::lane_line(false, "470", &["T122".to_owned()], &also);
    let line = |t: &str| {
        format!("builder-done: 470 {t} built in full by this hand-in (ALSO=): its own done ref and the commit's `Built here: {t}` line pass it over, its box open until its tick\n")
    };
    let want = format!(
        "handed in to the lane (make lane for its place)\n{}{}",
        line("T115"),
        line("T116")
    );
    assert_eq!(got, want);
}

#[test]
fn a_task_branch_staging_lacks_is_listed_once_by_its_full_name() {
    // a hand-in on a two-task branch is one ref, named in full, not `refs/karo/done/` and a name
    let (_dir, root, _e, tree) = held("done-off-branch", "T09");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/e.py", "v = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01, T02: lost"]);
    let lost = git(&tree, &["rev-parse", "HEAD"]);
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T01+T02", &lost],
    );
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T01,T02", "commit": lost, "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/heads/task/9001-T01+T02 {} - NEVER REACHED STAGING (lost work): make carry COMMIT={lost} in a tree at staging, then make file-staged\n", &lost[..10])
    );
    // a build half's branch waits on the closing half of both its tasks
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T01,T02", "commit": lost, "base": "start"});
    builder_tree::log_in(&common_of(&root), &line);
    assert!(
        super::super::off_staging(&root).contains(&format!("  refs/heads/task/9001-T01+T02 {} (a build half) - waits on its closing half: make builder-brief T=T01,T02 F=9001 KIND=closing-half\n", &lost[..10])),
        "{}",
        super::super::off_staging(&root)
    );
}

#[test]
fn work_kept_on_the_branch_of_an_open_task_is_named_for_its_next_handout_never_lost() {
    // a builder stopped at its context cap leaves its work committed on its task's branch, no hand-in logged: called lost, each
    // later hand-in would print a carry of unreviewed work onto staging
    let (_dir, root, _e, tree) = held("done-off-kept", "T09");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/g.py", "t = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T02 WIP: kept"]);
    let kept = git(&tree, &["rev-parse", "HEAD"]);
    let at = |task: &str| {
        let branch = format!("refs/heads/task/9001-{task}");
        git(&root, &["update-ref", &branch, &kept]);
        let said = super::super::off_staging(&root);
        git(&root, &["update-ref", "-d", &branch]);
        said
    };
    assert_eq!(
        at("T02"),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/heads/task/9001-T02 {} - kept, not handed in: the next handout of 9001 T02, still open, builds on it\n", &kept[..10])
    );
    // the open task of a branch of two, the other in no tasks.md
    assert!(at("T77+T02").contains("the next handout of 9001 T02, still open"));
    // no open task holds it: lost
    assert!(at("T77").contains("NEVER REACHED STAGING (lost work)"));
    // handed in, so its tick went with it and its box is open still: lost
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T02", "commit": kept, "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert!(at("T02").contains("NEVER REACHED STAGING (lost work)"));
}

#[test]
fn a_build_half_s_branch_across_two_features_names_the_other_s_task_with_its_feature() {
    // a task branch's second task of another feature is named `<feature>:<task>` in the closing half's brief
    let (_dir, root, _e, tree) = held("done-off-two-features", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/e.py", "v = 2\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01, 9002 T05: half"]);
    let half = git(&tree, &["rev-parse", "HEAD"]);
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T01+9002-T05", &half],
    );
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T01", "commit": half, "base": "start"});
    builder_tree::log_in(&common_of(&root), &line);
    let said = super::super::off_staging(&root);
    assert!(
        said.contains(&format!("  refs/heads/task/9001-T01+9002-T05 {} (a build half) - waits on its closing half: make builder-brief T=T01,9002:T05 F=9001 KIND=closing-half\n", &half[..10])),
        "{said}"
    );
}

// A take-main merge commit in `root`: `staging`'s tip merged with a commit `origin/main` holds (its subject `subject`), as a task
// branch's tip stands at its handout's base.
fn take_main(root: &Path, tag: &str) -> String {
    let base = git(root, &["rev-parse", "refs/heads/staging"]);
    let tree = git(root, &["rev-parse", "HEAD^{tree}"]);
    let main = git(
        root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-m",
            &format!("main's own {tag}"),
        ],
    );
    git(root, &["update-ref", "refs/remotes/origin/main", &main]);
    git(
        root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-p",
            &main,
            "-m",
            "take main: origin/main merged into develop",
        ],
    )
}

#[test]
fn a_task_branch_whose_builder_still_holds_its_tree_is_no_lost_work() {
    // a task branch whose tree is held is not lost work: its builder may be in the middle of the hand-in, the tree detached
    let (_dir, root, _e, tree) = held("done-off-held", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/f.py", "u = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: not yet handed in"]);
    let tip = git(&tree, &["rev-parse", "HEAD"]);
    git(&tree, &["checkout", "-q", "--detach"]);
    git(&root, &["update-ref", "refs/heads/task/9001-T01+T07", &tip]);
    assert_eq!(super::super::off_staging(&root), "");
}

#[test]
fn a_released_task_branch_at_a_take_main_merge_carries_no_change_of_its_own() {
    // a take-main merge's content reaches staging through the hand-in; only a change neither staging nor main holds is lost
    let (_dir, root, _e, _tree) = held("done-off-merge", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let merge = take_main(&root, "one");
    git(&root, &["update-ref", "refs/heads/task/9001-T05", &merge]);
    assert_eq!(super::super::off_staging(&root), "");
    // a merge whose side carries a commit neither holds still names it lost
    let base = git(&root, &["rev-parse", "refs/heads/staging"]);
    let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let own = git(
        &root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-m",
            "9001 T05: its own work",
        ],
    );
    let lost = git(
        &root,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-p",
            &own,
            "-m",
            "take main: again",
        ],
    );
    git(&root, &["update-ref", "refs/heads/task/9001-T05", &lost]);
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/heads/task/9001-T05 {} - NEVER REACHED STAGING (lost work): make carry COMMIT={lost} in a tree at staging, then make file-staged\n", &lost[..10])
    );
}

// One question of git serves every ref: each is still told by its own history, and a question git cannot answer calls none reached.
#[test]
fn each_ref_is_told_apart_in_the_one_reading_of_all() {
    let (_dir, root, _e, tree) = held("done-off-two", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let merge = take_main(&root, "one");
    git(&root, &["update-ref", "refs/heads/task/9001-T05", &merge]);
    put(&tree, "scripts/h.py", "s = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T77: lost"]);
    let lost = git(&tree, &["rev-parse", "HEAD"]);
    for task in ["T77", "T78"] {
        let branch = format!("refs/heads/task/9001-{task}");
        git(&root, &["update-ref", &branch, &lost]);
    }
    let said = super::super::off_staging(&root);
    assert!(said.starts_with("builder-done: 2 done commit(s)"), "{said}");
    assert_eq!(said.matches("NEVER REACHED STAGING").count(), 2, "{said}");
    assert!(!said.contains("9001-T05"), "{said}");
    let none = super::super::whole::Ahead::of(Path::new("/no/such/clone"), &[]);
    assert!(none.work(&lost));
}

#[test]
fn an_ended_batch_s_fix_up_the_lane_carried_onto_staging_is_held_by_its_carried_copy() {
    // the lane's end carries a fix-up onto staging as a commit of its own, under another subject and author's time, so the carried
    // rule (author's time and subject) never finds the copy, and the fix-up would be named as one that nothing carries
    let (_dir, root, _e, tree) = held("done-fixup-carried", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/d.py", "w = 1\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-qm", "lane-254 fix-up r299: lint reds mended"],
    );
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T05", &fix]);
    let done = json!({"event": "done", "tree": tree, "detail": "9001 T05", "commit": fix, "repair_of": "r299"});
    builder_tree::log_in(&common_of(&root), &done);
    let lane = common_of(&root).join("karo-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let entry =
        json!({"repair": "r299", "kind": "fixup", "batch": "lane-254", "tasks": ["9001:T05"]});
    std::fs::write(lane.join("repairs.jsonl"), format!("{entry}\n")).unwrap();
    let log = [
        json!({"event": "batch", "batch": "lane-254", "changes": []}),
        json!({"event": "fixup", "batch": "lane-254", "repair": "r299"}),
        json!({"event": "stop", "batch": "lane-254"}),
    ]
    .map(|l| format!("{l}\n"))
    .concat();
    std::fs::write(lane.join("lane.jsonl"), &log).unwrap();
    // staging moves on (another hand-in), then the lane's end carries the fix-up's delta onto its tip as `lane_batch::fixup_carry::put` does
    commit(&root, "scripts/e.py", "v = 1\n");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let base = format!("--merge-base={fix}^");
    let merged = git(
        &root,
        &[
            "merge-tree",
            "--write-tree",
            &base,
            "refs/heads/staging",
            &fix,
        ],
    );
    let subject = format!("lane-end: batch lane-254's fix-up r299 ({}) carried onto staging - lane-254 fix-up r299: lint reds mended", &fix[..10]);
    let copy = git(
        &root,
        &[
            "commit-tree",
            merged.lines().next().unwrap(),
            "-p",
            "refs/heads/staging",
            "-m",
            &subject,
        ],
    );
    git(&root, &["update-ref", "refs/heads/staging", &copy]);
    assert_eq!(super::super::off_staging(&root), "");
    // a carry of another commit is no carry of this one: named
    git(
        &root,
        &["update-ref", "refs/heads/staging", &format!("{copy}^")],
    );
    let other = subject.replace(&fix[..10], "0123456789");
    let not_it = git(
        &root,
        &[
            "commit-tree",
            merged.lines().next().unwrap(),
            "-p",
            "refs/heads/staging",
            "-m",
            &other,
        ],
    );
    git(&root, &["update-ref", "refs/heads/staging", &not_it]);
    assert!(super::super::off_staging(&root)
        .contains("its batch lane-254 has ended, so none carries it"));
}

// Catches a moved task's kept work not named by the task it is now, or called lost while a tree is held under the old name.
#[test]
fn a_moved_task_s_kept_work_is_its_present_task_s_and_a_tree_under_the_old_name_holds_it() {
    let (_dir, root, e, tree) =
        held_with("done-off-moved", "T77", "9001 T77\t9001 T02\t2026-12-25\n");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/g.py", "t = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T77 WIP: kept"]);
    let kept = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/task/9001-T77", &kept]);
    assert_eq!(super::super::off_staging(&root), "");
    git(&tree, &["checkout", "-q", "--detach", "HEAD~1"]);
    let freed = builder_tree::run(&words(&["release", "T77", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    let said = super::super::off_staging(&root);
    assert!(
        said.contains("the next handout of 9001 T02, still open"),
        "{said}"
    );
}
