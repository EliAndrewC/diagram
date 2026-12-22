// THE DEVELOP BRANCH LAYOUT END TO END (feature 463 T112, step 5 unit E1a; the plan's E1 job 1) on a scratch world of the new
// shape: the main checkout (`repo`, the stand-in for `/diagram`), its bare `origin`, and every tree a linked worktree under its
// `.worktrees/` - the coordinator's (the pool registry's reserved holder, so the layout resolver answers [`Shape::Layout`]), a
// builder's `b1`, the correctness tier's `check` (made by the pool from the coordinator's tree) and the lane's `land`. At the staged
// setting, switched from the coordinator's tree: a handout of `b1` at `develop`; two hand-ins onto `staging`, one green and one red;
// the correctness tier moving `develop` over the green one and keeping the red one off it (ejected, a revert on `staging`); the lane
// landing `develop`'s snapshot on `main`; and the main checkout left clean, on the commit it stood at.
//
// The handout and the hand-in are stand-ins (the hand-in [`handed_in`], from the switch's tests, which 491 T15 removed): the pool's own
// `take` runs the live environment (the sampler, the prewarm), which a test does not start. The correctness tier's tree, the
// switch, the tier's step and the lane's step are the real ones.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Base, Started, Tree};
use l7r_base::layout::{Layout, Shape, WORKTREES};
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::tiers::{self, Start};

use super::*;
use l7r_gate_lane_batch::run::done_refs;
use l7r_gate_lane_tier::snapshot::{self as check, Seen, Tier};

// The world of the new shape, at the staged setting: the launcher committed to main; the coordinator's tree registered
// ([`super::world`]); the lane's tree at `.worktrees/land`, where the world made it (476 T35); `staging` and `develop` made by
// `make tiers-init`'s own function; the correctness tier's tree made by the pool; `review-tier` `builder` (no tier review asked) and
// the switch to `staged` run from the coordinator's tree, whose `docs/settings/switches.json` is the record. The coordinator's tree.
fn new_shape(w: &World) -> PathBuf {
    put(&w.clone, "scripts/gates/l7r-gate.sh", "");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let coordinator = w.clone.clone();
    let layout = Layout::from_common(&w.common);
    let land = layout.role_tree("land");
    assert_eq!(land, w.land());
    git(&land, &["checkout", "-q", "--detach", "origin/main"]);
    l7r_gate_land_base::branches::init(&coordinator).unwrap();
    let made = check::tree(&w.common, "").unwrap();
    assert_eq!(made, w.checkout.join(WORKTREES).join(builder_pool::CHECK));
    let by = tiers::By {
        why: "the test asks no tier review",
        who: "t",
        utc: "2026-12-02T00:00:00Z",
    };
    tiers::set(&coordinator, tiers::REVIEW_TIER, "builder", by).unwrap();
    let said = l7r_gate_lane_tier::tiers::switch::staged(
        &w.common,
        &coordinator,
        "the new shape end to end",
        &l7r_gate_core::record::repo::utc_now(),
    );
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(tiers::start_base(&w.common), Ok(Start::Develop));
    coordinator
}

// The handout of `task` to the builder's tree `.worktrees/b1` at `develop`, the start base the staged setting names: the tree added
// (or, freed by an earlier hand-in, brought there), held in the registry with its start recorded as the handout records it, and the
// handout's own task-branch step run there (`builder_tree::task_branch::made`, 463 T158, T162: nothing at `hand-in-ref` `done-ref`);
// the tree and that step's line.
fn taken(w: &World, task: &str) -> (PathBuf, String) {
    let tree = Layout::from_common(&w.common).role_tree("b1");
    assert_eq!(tree, w.checkout.join(WORKTREES).join("b1"));
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    if tree.exists() {
        git(&tree, &["checkout", "-q", "--detach", &develop]);
    } else {
        let t = tree.to_string_lossy();
        git(
            &w.clone,
            &["worktree", "add", "-q", "--detach", &t, &develop],
        );
    }
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: tree.clone(),
        feature: "461".to_owned(),
        tasks: vec![task.to_owned()],
        since: "2026-12-02T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let started = Started {
        start: "develop".to_owned(),
        base: develop,
    };
    builder_pool::set_started(&w.common, &tree, &started).unwrap();
    let tasks = [task.to_owned()];
    let said =
        l7r_gate_task_tree::builder_tree::task_branch::made(&w.common, &tree, &tasks, "461", None);
    (tree, said)
}

// [`taken`], `file` written and committed in its tree; the tree.
fn handed_out(w: &World, task: &str, file: &str) -> PathBuf {
    let (tree, _) = taken(w, task);
    put(&tree, file, &format!("{task}\n"));
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", &format!("461 {task}: work")]);
    tree
}

// One step of the correctness tier, its wait none, each check red where the snapshot's tree holds `red_file`.
fn checked(w: &World, red_file: &str) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| check::tree(&w.common, c);
    let make = |tree: &Path, _: &str, attempt: &Path| {
        std::fs::write(attempt, "ran\n").unwrap();
        i32::from(tree.join(red_file).exists())
    };
    let tier = Tier {
        common: &w.common,
        now: &now,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
    };
    let mut seen: Option<Seen> = None;
    check::step(&tier, &mut seen).unwrap()
}

// Whether `path` stands in the tree of `rev`.
fn holds(w: &World, rev: &str, path: &str) -> bool {
    !git(&w.clone, &["ls-tree", "--name-only", rev, path]).is_empty()
}

#[test]
fn the_new_shape_hands_out_hands_in_checks_and_lands_with_the_checkout_left_clean() {
    let w = world("end-to-end-layout");
    let coordinator = new_shape(&w);
    let layout = Layout::from_common(&w.common);
    assert_eq!(layout.shape(), Shape::Layout);
    assert_eq!(layout.main_checkout(), w.checkout);
    assert_eq!(layout.switch_home(), coordinator);
    assert!(coordinator.join("docs/settings/switches.json").is_file());
    let checkout_at = git(&w.checkout, &["rev-parse", "HEAD"]);
    // a handout of b1 at develop and its hand-in onto staging, the tree released; then a second, red, from the same tree
    let b1 = handed_out(&w, "T01", "T01.txt");
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    let one = handed_in(&w, &b1, "T01");
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{one}^")]), develop);
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), one);
    assert!(builder_pool::read_all(&w.common)
        .iter()
        .all(|t| t.tree != b1));
    let b1_again = handed_out(&w, "T02", "T02.txt");
    assert_eq!(b1_again, b1);
    let two = handed_in(&w, &b1, "T02");
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{two}^")]), one);
    // nothing on develop yet: the lane forms no batch of staging's hand-ins
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    // the correctness tier, in .worktrees/check: develop moves over T01 and the red T02 is kept off it, ejected on staging
    assert!(checked(&w, "T02.txt"));
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert!(holds(&w, &develop, "T01.txt"));
    assert!(!holds(&w, &develop, "T02.txt"));
    assert!(!holds(&w, "refs/heads/staging", "T02.txt"));
    let lines = l7r_gate_lane_base::tier::lines(&w.common);
    assert!(lines.iter().any(|x| x["event"] == "moved"), "{lines:?}");
    let lane = w.lane();
    let ejected = lane.iter().filter(|x| x["event"] == "eject");
    assert!(
        ejected.clone().any(|x| x.to_string().contains(&two)),
        "{lane:?}"
    );
    // the lane, in .worktrees/land, lands develop's snapshot on main: T01 there, T02 not, neither box ticked by the landing
    assert_eq!(step(&l), Ok(true));
    let last = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(last.lines[0]["mode"], l7r_gate_lane_base::lines::MODE);
    assert_eq!(w.origin_holds("T01.txt"), "T01");
    assert!(!holds(&w, "origin/main", "T02.txt"));
    let boxes = w.origin_holds("specs/461-x/tasks.md");
    assert!(boxes.contains("- [ ] T01 "), "{boxes}");
    assert!(boxes.contains("- [ ] T02 "), "{boxes}");
    let lane_tree = w.checkout.join(WORKTREES).join("land");
    // the landing pushed from the lane's tree, which then took main into staging: it holds origin/main
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    assert_eq!(git(&lane_tree, &["merge-base", "HEAD", &main]), main);
    assert!(holds_main(&w, "refs/heads/staging"));
    // the main checkout, the stand-in for /diagram: no tool ran in it - clean, on the commit it stood at, its trees under .worktrees/
    assert_eq!(git(&w.checkout, &["status", "--porcelain"]), "");
    assert_eq!(git(&w.checkout, &["rev-parse", "HEAD"]), checkout_at);
    let listed = git(&w.checkout, &["worktree", "list", "--porcelain"]);
    for role in ["coordinator", "b1", "check", "land"] {
        let at = format!(
            "worktree {}",
            w.checkout.join(WORKTREES).join(role).display()
        );
        assert!(listed.contains(&at), "{role}: {listed}");
    }
    assert_eq!(listed.matches("worktree ").count(), 5, "{listed}");
}

// The branch `tree` stands on, `HEAD` where it stands detached.
fn on(tree: &Path) -> String {
    git(tree, &["rev-parse", "--abbrev-ref", "HEAD"])
}

// 463 T163 (T159's step 1): the same world at `hand-in-ref` `branch` - a handout on its task branch, its hand-in onto `staging`
// kept on that branch, the correctness tier, the lane landing `main` and the branch deleted at the carry - with T161's fix (a task
// branch a worktree stands on is no hand-in, so the handout's branch at its base waits on nothing and wakes no lane) and T162's (a
// same-tasks handout leaves an uncarried hand-in on its branch, the tree detached) working in it.
#[test]
fn at_hand_in_ref_branch_a_task_branch_is_handed_out_handed_in_checked_landed_and_deleted() {
    let w = world("end-to-end-branch");
    let coordinator = new_shape(&w);
    let by = tiers::By {
        why: "463 T163: the switch's world",
        who: "t",
        utc: "2026-12-05T00:00:00Z",
    };
    tiers::set(&coordinator, tiers::HAND_IN_REF, "branch", by).unwrap();
    assert!(tiers::hand_in_branch(&w.common));
    let branch = "refs/heads/task/461-T01";
    // the handout stands on task/461-T01 at develop: T161 - checked out, it is no hand-in to any reader, the lane's included
    let (b1, said) = taken(&w, "T01");
    assert!(
        said.contains("stands on its task branch task/461-T01"),
        "{said}"
    );
    assert_eq!(on(&b1), "task/461-T01");
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert_eq!(git(&w.clone, &["rev-parse", branch]), develop);
    assert_eq!(l7r_lane::task_refs::read(&w.common), Ok(Vec::new()));
    assert_eq!(done_refs(&w.common), Vec::new());
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    // the work committed there moves the branch, still checked out and still no hand-in
    put(&b1, "T01.txt", "T01\n");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "461 T01: work"]);
    assert_eq!(done_refs(&w.common), Vec::new());
    // the hand-in: onto staging, kept on the branch in place of a done ref, the tree detached and released
    let one = handed_in(&w, &b1, "T01");
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), one);
    assert_eq!(git(&w.clone, &["rev-parse", branch]), one);
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/l7r/done/"]), "");
    assert_eq!(on(&b1), "HEAD");
    assert_eq!(done_refs(&w.common), [(branch.to_owned(), one.clone())]);
    // T162: a same-tasks handout at develop, which lacks the hand-in, leaves the branch where it stands and the tree detached
    let (again, said) = taken(&w, "T01");
    assert_eq!(again, b1);
    assert!(
        said.contains("is left detached: task/461-T01 keeps a commit its base lacks"),
        "{said}"
    );
    assert_eq!(on(&b1), "HEAD");
    assert_eq!(git(&w.clone, &["rev-parse", branch]), one);
    // that hold released with no hand-in: the commit is still on its branch for the tier and the lane
    let held: Vec<Tree> = builder_pool::read_all(&w.common)
        .into_iter()
        .filter(|t| t.tree != b1)
        .collect();
    builder_pool::write(&w.common, &held).unwrap();
    assert_eq!(git(&w.clone, &["rev-parse", branch]), one);
    // the correctness tier moves develop over T01
    assert!(checked(&w, "none.txt"));
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert!(holds(&w, &develop, "T01.txt"));
    // the lane lands develop's snapshot on main, T01's box left open by it, and its branch is deleted at the carry
    assert_eq!(step(&l), Ok(true));
    let last = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(last.lines[0]["mode"], l7r_gate_lane_base::lines::MODE);
    assert_eq!(w.origin_holds("T01.txt"), "T01");
    let boxes = w.origin_holds("specs/461-x/tasks.md");
    assert!(boxes.contains("- [ ] T01 "), "{boxes}");
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/heads/task/"]), "");
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/l7r/done/"]), "");
    // the main checkout, the stand-in for /diagram: clean
    assert_eq!(git(&w.checkout, &["status", "--porcelain"]), "");
}

// `make builder-done` of `task` from `tree` at the hand-in base the record names now - `staging` for a tree the registry records
// started at `develop`, whatever the record names: the work picked onto that base, kept under its done ref and on the pool's log
// with the base's word, the tree released; the commit's sha. At `hand-in-ref` `branch` (463 T158) the commit is kept on the task's
// branch `task/461-<task>` in place of its done ref, as `builder_done`'s `kept_in` keeps it, the tree detached before it (463 T163).
fn handed_in(w: &World, tree: &Path, task: &str) -> String {
    let work = git(tree, &["rev-parse", "HEAD"]);
    let from_develop = builder_pool::started(&w.common, tree).is_some_and(|s| s.start == "develop");
    let staged = from_develop || matches!(tiers::hand_in_base(&w.common), Ok(Base::Staged));
    git(&w.clone, &["fetch", "-q", "origin"]);
    let base = if staged {
        git(&w.clone, &["rev-parse", "refs/heads/staging"])
    } else {
        git(&w.clone, &["rev-parse", "origin/main"])
    };
    git(tree, &["checkout", "-q", "--detach", &base]);
    git(tree, &["cherry-pick", &work]);
    let sha = git(tree, &["rev-parse", "HEAD"]);
    if staged {
        git(&w.clone, &["update-ref", "refs/heads/staging", &sha, &base]);
    }
    let kept = if tiers::hand_in_branch(&w.common) {
        format!("refs/heads/{}", l7r_base::names::branch_of("461", &[task]))
    } else {
        format!("refs/l7r/done/461-{task}")
    };
    git(&w.clone, &["update-ref", &kept, &sha]);
    let base_word = if staged { "staged" } else { "origin" };
    let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": base_word, "detail": format!("461 {task}"), "commit": sha});
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    let held: Vec<Tree> = builder_pool::read_all(&w.common)
        .into_iter()
        .filter(|t| t.tree != tree)
        .collect();
    builder_pool::write(&w.common, &held).unwrap();
    sha
}

// Whether `branch` holds `origin/main` as fetched.
fn holds_main(w: &World, branch: &str) -> bool {
    git(&w.clone, &["fetch", "-q", "origin"]);
    let base = git(&w.clone, &["merge-base", "origin/main", branch]);
    base == git(&w.clone, &["rev-parse", "origin/main"])
}
