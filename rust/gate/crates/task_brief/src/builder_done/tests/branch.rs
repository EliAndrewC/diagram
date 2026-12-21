// A hand-in kept on a task branch (463 T151, step 9's unit B2d): the hand-in's own readers read it by T148's reader
// (`l7r_lane::task_refs`) as they read a done ref - a handout waits on it, `make builder-trees` lists it under each
// of its tasks, a landing carries it once, and a later hand-in deletes it once carried.

use super::*;

const BRANCH: &str = "refs/heads/task/9001-T01+T02";

#[test]
fn a_two_task_branch_at_an_uncarried_commit_is_waited_on_listed_carried_once_and_deleted_once_carried(
) {
    let (_dir, root, e, b1) = held("done-branch", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: on a branch", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // the commit kept on its handout's branch alone, as the knob `hand-in-ref` at `branch` keeps it (T158)
    git(&root, &["update-ref", BRANCH, &sha]);
    git(&root, &["update-ref", "-d", "refs/l7r/done/9001-T01"]);
    // each of its tasks' handouts waits on it, the branch named
    for task in ["T01", "T02"] {
        let took = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        assert_eq!(took.code, 2, "{}", took.stdout);
        let named = format!("refused - no tree handed out: {BRANCH} ({}, \"9001 T01: on a branch\") is done and not yet carried", &sha[..10]);
        assert!(took.stderr.contains(&named), "{}", took.stderr);
    }
    // a done ref beside it for one of its tasks: listed under both its tasks, each once
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    let listed = list(&root, &e);
    let line = format!(
        "  {}  9001-T01, 9001-T02  9001 T01: on a branch\n",
        &sha[..10]
    );
    assert!(listed.contains(&line), "{listed}");
    assert!(
        listed.contains("kept each under refs/l7r/done/ or refs/heads/task/): 1\n"),
        "{listed}"
    );
    // a landing of both carries it once, under each ref once
    let tasks = ["T01".to_owned(), "T02".to_owned()];
    let carried = super::super::build_on::to_carry(&root, "9001", &tasks).unwrap();
    let kept = vec![BRANCH.to_owned(), "refs/l7r/done/9001-T01".to_owned()];
    assert_eq!(carried, [(sha.clone(), kept)]);
    // carried: the next hand-in deletes the branch with the carried done ref
    git(&root, &["cherry-pick", &sha]);
    let next = builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(next.code, 0, "{}", next.stderr);
    put(&b1, "scripts/m.py", "m = 1\n");
    assert_eq!(done(&root, &e, "T03", "9001 T03: the next", "").code, 0);
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
    assert_eq!(refs(&root), "refs/l7r/done/9001-T03");
}

// The clone's knob `hand-in-ref` set to `value`, as `make tiers SET=` sets it.
pub(super) fn hand_in_ref(root: &Path, value: &str) {
    let by = l7r_lane::tiers::By {
        why: "463 T158's test",
        who: "test",
        utc: "2026-12-05T04:00:00Z",
    };
    l7r_lane::tiers::set(root, l7r_lane::tiers::HAND_IN_REF, value, by).unwrap();
}

// The ref `tree`'s HEAD names, "" where it stands detached.
fn on(tree: &Path) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(tree).args(["symbolic-ref", "-q", "HEAD"]);
    let out = l7r_gate_core::spawn::output(&mut cmd).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const TWO: &str = "refs/heads/task/9001-T01+T02";

// 463 T158 (step 9, unit B1): at `hand-in-ref` `branch` a handout stands on its task branch at its base, a hand-in keeps its
// commit there in place of the done refs, and its release leaves the tree detached.
#[test]
fn at_branch_a_handout_stands_on_its_branch_and_a_hand_in_keeps_its_commit_there() {
    let (dir, root) = layout_world("done-at-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), TWO);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["rev-parse", TWO]), head);
    assert!(
        took.stderr.contains("on its task branch task/9001-T01+T02"),
        "{}",
        took.stderr
    );
    put(&tree, "scripts/n.py", "n = 1\n");
    let said = done(&root, &e, "T01,T02", "9001 T01: on its branch", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let sha = git(&root, &["rev-parse", TWO]);
    assert_ne!(sha, head);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &sha]),
        "9001 T01: on its branch"
    );
    assert!(
        said.stdout.contains(&format!("kept at {TWO}\n")),
        "{}",
        said.stdout
    );
    assert_eq!(refs(&root), "");
    assert_eq!(on(&tree), "");
}

// 463 T158: a release at `branch` detaches the tree even where it is left holding uncommitted work, so no free tree stands on a
// branch the carry deletes.
#[test]
fn a_release_detaches_a_tree_left_on_its_branch() {
    let (dir, root) = layout_world("release-at-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), "refs/heads/task/9001-T01");
    put(&tree, "scripts/a.py", "x = 9\n");
    let freed = builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(freed.stdout.contains("left as it is"), "{}", freed.stdout);
    assert_eq!(on(&tree), "");
    assert_eq!(git(&tree, &["status", "--porcelain"]), "M scripts/a.py");
}

// 477 T13: a release drops a task branch still at its hold's start - no hand-in on it - so the next handout of those tasks reads no
// done commit there (2026-12-06: `make builder-brief T=T11,T12 F=477` tried to carry the staging merge 74970b15a7 such a branch was
// left at); a branch holding a hand-in's commit is kept.
#[test]
fn a_release_drops_a_task_branch_still_at_its_start_and_keeps_one_holding_a_hand_in() {
    let (dir, root) = layout_world("release-drops-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), "refs/heads/task/9001-T01");
    let freed = builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert_eq!(on(&tree), "");
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
    // a hand-in's commit on the branch outlives the release its hand-in makes
    let took = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    put(&tree, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01,T02", "9001 T01: kept", "").code, 0);
    let kept = git(
        &root,
        &["for-each-ref", "--format=%(refname)", "refs/heads/task/"],
    );
    assert_eq!(kept, TWO);
}

// 463 T158: at `done-ref`, the knob's default, today's - the tree detached, the commit under its done refs, no task branch.
#[test]
fn at_done_ref_a_handout_is_detached_and_a_hand_in_keeps_its_done_refs() {
    let (_dir, root, e, tree) = held("done-at-done-ref", "T01,T02");
    assert_eq!(on(&tree), "");
    put(&tree, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01,T02", "9001 T01: today's", "").code, 0);
    assert_eq!(
        refs(&root),
        "refs/l7r/done/9001-T01\nrefs/l7r/done/9001-T02"
    );
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
}

// 463 T161: at `branch` a held tree's task branch at its base is no hand-in - another tree's hand-in, reading it carried (the base
// is the clone's HEAD), leaves it and the tree on it; its own hand-in (`dones`) passes it over too; once handed in, it is read.
#[test]
fn a_task_branch_a_held_tree_stands_on_is_no_hand_in_and_is_never_deleted_under_it() {
    let (dir, root) = layout_world("branch-held");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let b1 = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&b1), "refs/heads/task/9001-T01");
    let names = |root: &Path| -> Vec<String> {
        super::super::dones(root)
            .unwrap()
            .into_iter()
            .map(|d| d.name)
            .collect()
    };
    assert!(names(&root).is_empty(), "{:?}", names(&root));
    let took = builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    let b2 = PathBuf::from(took.stdout.trim());
    put(&b2, "scripts/m.py", "m = 1\n");
    let said = done(&root, &e, "T03", "9001 T03: beside a held tree", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(on(&b1), "refs/heads/task/9001-T01");
    let base = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["rev-parse", "refs/heads/task/9001-T01"]), base);
    assert_eq!(names(&root), ["9001-T03"]);
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = done(&root, &e, "T01", "9001 T01: its own", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(names(&root), ["9001-T01", "9001-T03"]);
}

// 463 T162 (f246, the tier review of lane-182): a same-tasks handout at `branch` never moves a task branch holding an uncarried
// hand-in back to its new base - the handout builds on the commit, uncommitted, and leaves its tree detached, the commit still on
// the branch until this hold's hand-in replaces it, as a done ref is replaced.
#[test]
fn a_same_tasks_handout_leaves_an_uncarried_commit_on_its_task_branch() {
    let (dir, root) = layout_world("branch-kept-at-handout");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    let took = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    put(&tree, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01,T02", "9001 T01: kept", "").code, 0);
    let sha = git(&root, &["rev-parse", TWO]);
    let again = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(git(&root, &["rev-parse", TWO]), sha);
    let tree = PathBuf::from(again.stdout.trim());
    assert_eq!(on(&tree), "");
    assert!(
        again
            .stderr
            .contains("is left detached: task/9001-T01+T02 keeps a commit its base lacks"),
        "{}",
        again.stderr
    );
    // its hand-in replaces the branch with its own commit
    assert_eq!(done(&root, &e, "T01,T02", "9001 T01: again", "").code, 0);
    let next = git(&root, &["rev-parse", TWO]);
    assert_ne!(next, sha);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &next]),
        "9001 T01: again"
    );
}

// 463 T158: a task branch git cannot check out (its ref locked) leaves the handout detached, said on its line, the handout given.
#[test]
fn a_branch_git_cannot_check_out_leaves_the_handout_detached_and_says_so() {
    let (dir, root) = layout_world("locked-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let lock = common_of(&root).join("refs/heads/task/9001-T01.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), "");
    let said = "could NOT be checked out on its task branch task/9001-T01 (git checkout -b failed)";
    assert!(took.stderr.contains(said), "{}", took.stderr);
}

// 477 T513: a batch's fix-up handout (`at=refs/l7r/batch/<id>`) stands on a branch named by its repair, `task/<repair>` - lane-468's
// r512 named its 43 tasks, `task/477-T468+485-T20+...+T511`, whose ref lock passed git's 255-byte name and could not be checked
// out - and its release drops that branch, still at its start; a fix-up with no open entry is named by its batch.
#[test]
fn a_fix_up_s_handout_stands_on_a_branch_named_by_its_repair_and_its_release_drops_it() {
    let (dir, root) = layout_world("fixup-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let base = git(&root, &["rev-parse", "HEAD"]);
    let at = "refs/l7r/batch/lane-9";
    git(&root, &["update-ref", at, &base]);
    let tasks: Vec<String> = (400..443).map(|n| format!("T{n}")).collect();
    let tasks = tasks.join(",");
    let common = common_of(&root);
    put(&common, "l7r-lane/repairs.jsonl", &format!(
        "{{\"repair\": \"r7\", \"feature\": \"9001\", \"tasks\": {:?}, \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"lane-9\", \"why\": \"fixup\", \"units\": [\"rust/a lint\"], \"attempt\": \"/l/lane-9-1.log\"}}\n",
        tasks.split(',').collect::<Vec<_>>()
    ));
    put(&common, "l7r-lane/lane.jsonl", &format!(
        "{{\"event\": \"batch\", \"batch\": \"lane-9\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"lane-9\", \"n\": 1, \"repair\": \"r7\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\"]}}\n"
    ));
    let took = builder_tree::run(
        &words(&["take", &tasks, "9001", &format!("at={at}")]),
        &root,
        &e,
    );
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), "refs/heads/task/r7", "{}", took.stderr);
    let said = took.stderr;
    assert!(said.contains("on its task branch task/r7 "), "{said}");
    let freed = builder_tree::run(&words(&["release", &tasks, "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert_eq!(on(&tree), "");
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
    // no open entry for the batch: the branch is named by the batch's id
    std::fs::remove_file(common.join("l7r-lane/repairs.jsonl")).unwrap();
    let took = builder_tree::run(
        &words(&["take", "T01", "9001", &format!("at={at}")]),
        &root,
        &e,
    );
    assert_eq!(took.code, 0, "{}", took.stderr);
    assert_eq!(
        on(&PathBuf::from(took.stdout.trim())),
        "refs/heads/task/lane-9"
    );
}

// 494 T81 (the loss seen 2026-12-19, 13:04:08Z): a hand-in that read another task's branch at its start, that task's own hand-in under
// way with its tree detached, deletes it only while it still stands there - never once that hand-in has kept its commit on it.
// 495 T23's hand-in deleted `task/494-T49` by name alone, and the build half's fcf29caeea was on no ref.
#[test]
fn a_hand_in_never_deletes_a_branch_that_moved_after_it_read_the_refs() {
    let (dir, root) = layout_world("branch-moved");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = |task: &str| {
        let r = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        PathBuf::from(r.stdout.trim())
    };
    let (b1, b2) = (took("T01"), took("T03"));
    put(&b1, "scripts/n.py", "n = 1\n");
    put(&b2, "scripts/m.py", "m = 1\n");
    // T01's hand-in has detached its tree, and T03's begins: it reads T01's branch at its start, held by the clone's HEAD
    git(&b1, &["checkout", "-q", "--detach"]);
    let args = words(&["T03", "9001"]);
    let other = super::super::found(&args, &root, "9001 T03: beside it", "").unwrap();
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let one = "refs/heads/task/9001-T01";
    let sha = git(&root, &["rev-parse", one]);
    assert_ne!(sha, git(&root, &["rev-parse", "HEAD"]));
    let said = super::super::commit(&other, &e);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(git(&root, &["rev-parse", one]), sha);
}

// 497 T25 (494 T41's b5, 2026-12-19 about 23:00Z): a held tree's task branch at a commit of its base with none of its own, read
// while the tree stood detached (`ONTO_STAGING=1` and the hand-in each detach it), is never deleted once the tree stands on it
// again - every sweep asks again at its delete, the worktree and the pool's holds (`l7r_lane::task_refs::delete`). The other
// hand-in had read `task/494-T41` carried and deleted it under the tree, so the tree's own hand-in died on `git rev-parse HEAD`.
#[test]
fn a_hand_in_never_deletes_the_branch_of_a_held_tree_read_while_it_stood_detached() {
    let (dir, root) = layout_world("branch-detached-read");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = |task: &str| {
        let r = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        PathBuf::from(r.stdout.trim())
    };
    let (b1, b2) = (took("T01"), took("T03"));
    put(&b2, "scripts/m.py", "m = 1\n");
    let one = "refs/heads/task/9001-T01";
    let base = git(&root, &["rev-parse", one]);
    assert_eq!(base, git(&root, &["rev-parse", "HEAD"]));
    // T01's tree detached for a moment: T03's hand-in reads its branch then, at a commit the clone's HEAD holds
    git(&b1, &["checkout", "-q", "--detach"]);
    let args = words(&["T03", "9001"]);
    let other = super::super::found(&args, &root, "9001 T03: beside it", "").unwrap();
    git(&b1, &["checkout", "-q", "task/9001-T01"]);
    let said = super::super::commit(&other, &e);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(git(&root, &["rev-parse", one]), base);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), base);
}
