// A BUILD HALF'S HAND-IN NEVER WAITS SILENTLY (465 T12): 461 T236 (refs/l7r/done/461-T236 1a0adc863f) and T248 (ef56e44934) were
// briefed `build-half`, reported the whole task built ("no closing half needed"), and were told `handed in to the lane` - but a
// build half's commit is kept off `staging` until its closing half hands in, and none was ever briefed, so neither reached
// `staging`, `develop` or main. A build half whose message says it completes its task is a fix's hand-in; any other is told, loudly,
// that it waits on its closing half, with that brief; and every done ref whose commit `staging` (or main) lacks is listed.

use super::*;

// A `brief` line for the tree `tree` held by `holder`, of `kind`.
fn briefed(root: &Path, tree: &Path, holder: &str, kind: &str) {
    let line = json!({"event": "brief", "tree": tree, "detail": holder, "kind": kind});
    builder_tree::log_in(&common_of(root), &line);
}

#[test]
fn a_build_half_that_says_it_completes_its_task_is_a_fix_s_hand_in() {
    let (_dir, root, _e, tree) = held("done-whole", "T01");
    briefed(&root, &tree, "9001 T01", "build-half");
    let kind = |msg: &str| {
        super::super::found(&words(&["T01", "9001"]), &tree, msg, "")
            .ok()
            .unwrap()
            .kind()
    };
    assert_eq!(kind("s").as_deref(), Some("build-half"));
    assert_eq!(kind("s\n\nCompletes: T01").as_deref(), Some("fix"));
    assert_eq!(
        kind("s\n\nDecisions:\n- the whole command fit in this half, no closing half needed")
            .as_deref(),
        Some("fix")
    );
    assert_eq!(
        kind("s\n\nNo Closing Half: it all fit").as_deref(),
        Some("fix")
    );
    // a measurement's `Completes:` line keeps its kind
    briefed(&root, &tree, "9001 T01", "measurement");
    assert_eq!(kind("s\n\nCompletes: T01").as_deref(), Some("measurement"));
}

#[test]
fn a_build_half_kept_off_staging_is_told_it_waits_on_its_closing_half_never_handed_in_to_the_lane()
{
    let (_dir, root, _e, tree) = held("done-half", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/a.py", "x = 3\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: the build half"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    let f = super::super::found(&words(&["T01", "9001"]), &tree, "the build half", "").unwrap();
    let said = f.kept(&sha, Some("start"));
    assert_eq!(said.code, 0);
    assert!(
        !said.stdout.contains("handed in to the lane"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains("NOT on refs/heads/staging: a build half's commit waits on its closing half - make builder-brief T=T01 F=9001 KIND=closing-half"),
        "{}",
        said.stdout
    );
    // the check: the done ref staging lacks, named with the brief it waits on
    assert!(
        said.stdout.contains(&format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/l7r/done/9001-T01 {} (a build half) - waits on its closing half: make builder-brief T=T01 F=9001 KIND=closing-half", &sha[..10])),
        "{}",
        said.stdout
    );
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
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &on]);
    assert_eq!(off(), "");
    // a staged hand-in staging lacks (a lost commit): named, and what puts it there
    put(&tree, "scripts/b.py", "y = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T02: lost"]);
    let lost = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T02", &lost]);
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T02", "commit": lost, "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert_eq!(
        off(),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/l7r/done/9001-T02 {} - NEVER REACHED STAGING (lost work): make carry COMMIT={lost} in a tree at staging, then make file-staged\n", &lost[..10])
    );
}

#[test]
fn a_lane_fix_up_staging_lacks_waits_on_its_batch_never_lost_work() {
    // lane-53's finding f90: r88's fix-up 05e00b3437 (a `done` line with `repair_of` and no base) stood on neither staging nor
    // origin/main while lane-50 ran, and the batch's end carries it onto staging itself - LOST WORK ordered a duplicate carry
    let (_dir, root, _e, tree) = held("done-fixup-off", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/c.py", "z = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T03: the batch's fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T03", &fix]);
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T03", "commit": fix, "repair_of": "r88"});
    builder_tree::log_in(&common_of(&root), &line);
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/l7r/done/9001-T03 {} (the lane's repair r88) - waits on its batch, which carries it: make lane\n", &fix[..10])
    );
    // a repair handed in to staging (`base` `staged`) that staging lacks is lost work as before
    let line = json!({"event": "done", "tree": tree, "detail": "9001 T03", "commit": fix, "repair_of": "r89", "handed_in": true, "base": "staged"});
    builder_tree::log_in(&common_of(&root), &line);
    assert!(super::super::off_staging(&root).contains("NEVER REACHED STAGING (lost work)"));
}

#[test]
fn a_fix_up_whose_batch_the_lane_ended_is_named_closable_by_repair_moot_not_waiting_on_its_batch() {
    // 468 T63 (lane-78's r124): lane-78 ended superseded at 04:17Z, and 468 T62's hand-in still listed r124's 02c17b77dc as
    // "waits on its batch, which carries it" - no batch would; make repair-moot closes it (468 T62)
    let (_dir, root, _e, tree) = held("done-fixup-ended", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/d.py", "w = 1\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-qm", "9001 T04: the ended batch's fix-up"],
    );
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T04", &fix]);
    let done = json!({"event": "done", "tree": tree, "detail": "9001 T04", "commit": fix, "repair_of": "r124"});
    builder_tree::log_in(&common_of(&root), &done);
    let lane = common_of(&root).join("l7r-lane");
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
    // its batch still awaiting it: it waits on its batch, as before
    assert!(super::super::off_staging(&root)
        .contains("(the lane's repair r124) - waits on its batch, which carries it: make lane"));
    // its batch ended: no batch carries it, and the command that closes it is named
    let ended = json!({"event": "landed", "batch": "lane-78", "landed": [], "ended": {"why": "superseded"}});
    log = format!("{log}{ended}\n");
    std::fs::write(lane.join("lane.jsonl"), &log).unwrap();
    assert_eq!(
        super::super::off_staging(&root),
        format!("builder-done: 1 done commit(s) refs/heads/staging does not hold:\n  refs/l7r/done/9001-T04 {} (the lane's repair r124) - its batch lane-78 has ended, so none carries it: close it with make repair-moot R=r124 REASON=\"<why it is moot, two words or more>\"\n", &fix[..10])
    );
}

#[test]
fn a_hand_in_names_each_task_built_here_after_its_handed_in_line() {
    // 468 T161: an `ALSO=` task is named where `handed in to the lane` stands, so the session sees it passed over until its tick
    let also = ["T115".to_owned(), "T116".to_owned()];
    let got = super::super::whole::lane_line(Some("staged"), "470", &["T122".to_owned()], &also);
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
    // 463 T152 (step 9, unit B2e): a hand-in kept on a two-task branch is one ref, named in full, not `refs/l7r/done/` and a name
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
fn a_build_half_s_branch_across_two_features_names_the_other_s_task_with_its_feature() {
    // 463 T152: a task branch's second task of another feature is named `<feature>:<task>` in the closing half's brief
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
    // 468 T196: 470 T125's hand-in named task/463-T035+T190 at 01670440b3, a take-main merge, NEVER REACHED STAGING (lost work) -
    // its builder was mid-hand-in (its tree held, detached), and its own hand-in 992e0eccd2 reached staging a minute later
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
    // 468 T196: a take-main merge's content reaches staging through the hand-in; only a change neither staging nor main holds is lost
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

#[test]
fn an_ended_batch_s_fix_up_the_lane_carried_onto_staging_is_held_by_its_carried_copy() {
    // RED FIRST (477 T40, lane-254's r299): `make lane-end` carried 00a315b30e onto staging as bdebc2702d - its delta committed on
    // staging's tip, under the lane's own subject and a new author time - yet 477 T39's hand-in named 00a315b30e "its batch lane-254
    // has ended, so none carries it" and owed make repair-moot: the carried rule (author time and subject) never meets the copy
    let (_dir, root, _e, tree) = held("done-fixup-carried", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&tree, "scripts/d.py", "w = 1\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-qm", "lane-254 fix-up r299: lint reds mended"],
    );
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T05", &fix]);
    let done = json!({"event": "done", "tree": tree, "detail": "9001 T05", "commit": fix, "repair_of": "r299"});
    builder_tree::log_in(&common_of(&root), &done);
    let lane = common_of(&root).join("l7r-lane");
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
    // a carry of ANOTHER commit is no carry of this one: named as before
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
