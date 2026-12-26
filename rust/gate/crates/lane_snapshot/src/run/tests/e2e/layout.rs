// The develop branch layout crossed whole, on a scratch world of its shape: the main checkout (`repo`, the stand-in for the real
// one), its bare `origin`, and every tree a linked worktree under its `.worktrees/` - the coordinator's (the pool registry's reserved
// holder, so the layout resolver answers [`Shape::Layout`]), a builder's `b1`, the correctness tier's `check` (made by the pool
// from the coordinator's tree) and the lane's `land`. At the staged setting and `hand-in-ref` `branch`, switched from the
// coordinator's tree: a handout of `b1` on its task branch at `develop`; two hand-ins onto `staging`, one green and one red; the
// correctness tier moving `develop` over the green one and keeping the red one off it (ejected, a revert on `staging`); the lane
// landing `develop`'s snapshot on `main` and the landed task's branch deleted; and the main checkout left clean, on the commit it
// stood at. No description stands in for it: what five crates each leave in the refs and the linked worktrees is what the next reads.
//
// The handout and the hand-in ([`handed_in`]) are stand-ins: the pool's own `take` runs the live environment (the sampler),
// which a test does not start. The correctness tier's tree, the switch, the tier's step and the lane's step are the real
// ones.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::tiers::{self, Start};
use l7r_lane_facts::knobs;
use l7r_text::builder_pool::{self, Started, Tree};
use l7r_text::layout::{Layout, Shape, WORKTREES};

use super::*;
use l7r_gate_lane_batch::run::done_refs;
use l7r_gate_lane_tier::snapshot::{self as check, Seen, Tier};

// The world of that shape, at the staged setting: the launcher committed to main; the coordinator's tree registered
// ([`world`]); the lane's tree at `.worktrees/land`, where the world made it; `staging` and `develop` made by `make
// tiers-init`'s own function; the correctness tier's tree made by the pool; `review-tier` `builder` (no tier review asked), the
// switch to `staged` and `hand-in-ref` `branch` run from the coordinator's tree, whose `docs/settings/switches.json` is the record. Returns the coordinator's
// tree.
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
    tiers::set(&coordinator, knobs::REVIEW_TIER, "builder", by).unwrap();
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
    let by = tiers::By {
        why: "463 T163: the switch's world",
        who: "t",
        utc: "2026-12-05T00:00:00Z",
    };
    tiers::set(&coordinator, tiers::HAND_IN_REF, "branch", by).unwrap();
    assert!(tiers::hand_in_branch(&w.common));
    coordinator
}

// The handout of `task` to the builder's tree `.worktrees/b1` at `develop`, the start base the staged setting names: the tree added
// (or, freed by an earlier hand-in, brought there), held in the registry with its start recorded as the handout records it, and the
// handout's own task-branch step run there (`builder_tree::task_branch::made`; nothing at `hand-in-ref` `done-ref`); the tree and
// that step's line.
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

// `task`'s work, `<task>.txt`, committed in the builder's `tree`.
fn worked(tree: &Path, task: &str) {
    put(tree, &format!("{task}.txt"), &format!("{task}\n"));
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", &format!("461 {task}: work")]);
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

// The branch `tree` stands on, `HEAD` where it stands detached.
fn on(tree: &Path) -> String {
    git(tree, &["rev-parse", "--abbrev-ref", "HEAD"])
}

const T01: &str = "refs/heads/task/461-T01";

// T01 handed out on its task branch, worked and handed in: the tree and the hand-in's commit. Two rules of a task branch are met on the
// way: one that a worktree stands on is no hand-in, so the handout's branch at its base waits on nothing and wakes no lane; and a
// same-tasks handout leaves an uncarried hand-in on its branch, the tree detached.
fn handed_in_on_its_branch(w: &World, l: &Lane) -> (PathBuf, String) {
    let (b1, said) = taken(w, "T01");
    assert!(
        said.contains("stands on its task branch task/461-T01"),
        "{said}"
    );
    assert_eq!(on(&b1), "task/461-T01");
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert_eq!(git(&w.clone, &["rev-parse", T01]), develop);
    assert_eq!(l7r_lane::task_refs::read(&w.common), Ok(Vec::new()));
    assert_eq!(done_refs(&w.common), Vec::new());
    assert_eq!(step(l), Ok(false));
    // the work committed there moves the branch, still checked out and still no hand-in
    worked(&b1, "T01");
    assert_eq!(done_refs(&w.common), Vec::new());
    // the hand-in: onto staging, kept on the branch in place of a done ref, the tree detached and released
    let one = handed_in(w, &b1, "T01");
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{one}^")]), develop);
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), one);
    assert_eq!(git(&w.clone, &["rev-parse", T01]), one);
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/l7r/done/"]), "");
    assert_eq!(on(&b1), "HEAD");
    assert_eq!(done_refs(&w.common), [(T01.to_owned(), one.clone())]);
    // a same-tasks handout at develop, which lacks the hand-in, leaves the branch where it stands and the tree detached
    let (again, said) = taken(w, "T01");
    assert_eq!(again, b1);
    assert!(
        said.contains("is left detached: task/461-T01 keeps a commit its base lacks"),
        "{said}"
    );
    assert_eq!(on(&b1), "HEAD");
    // that hold released with no hand-in: the commit is still on its branch for the tier and the lane
    released(w, &b1);
    assert_eq!(git(&w.clone, &["rev-parse", T01]), one);
    (b1, one)
}

#[test]
fn a_task_branch_is_handed_out_handed_in_checked_and_landed_and_a_red_one_kept_off_main() {
    let w = world("end-to-end-layout");
    let coordinator = new_shape(&w);
    let layout = Layout::from_common(&w.common);
    assert_eq!(layout.shape(), Shape::Layout);
    assert_eq!(layout.main_checkout(), w.checkout);
    assert_eq!(layout.switch_home(), coordinator);
    assert!(coordinator.join("docs/settings/switches.json").is_file());
    let checkout_at = git(&w.checkout, &["rev-parse", "HEAD"]);
    let l = lane_of(&w);
    let (b1, one) = handed_in_on_its_branch(&w, &l);
    // a second hand-in, red, from the same tree
    let (b1_again, _) = taken(&w, "T02");
    assert_eq!(b1_again, b1);
    worked(&b1, "T02");
    let two = handed_in(&w, &b1, "T02");
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{two}^")]), one);
    // nothing on develop yet: the lane forms no batch of staging's hand-ins
    assert_eq!(step(&l), Ok(false));
    // the correctness tier, in .worktrees/check: develop moves over T01 and the red T02 is kept off it, ejected on staging
    assert!(checked(&w, "T02.txt"));
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert!(holds(&w, &develop, "T01.txt"));
    assert!(!holds(&w, &develop, "T02.txt"));
    assert!(!holds(&w, "refs/heads/staging", "T02.txt"));
    let lines = l7r_gate_lane_base::tier::lines(&w.common);
    assert!(lines.iter().any(|x| x["event"] == "moved"), "{lines:?}");
    let ejected = of(&w, "eject");
    assert!(
        ejected.iter().any(|x| x.to_string().contains(&two)),
        "{ejected:?}"
    );
    // the lane, in .worktrees/land, lands develop's snapshot on main: T01 there, T02 not, neither box ticked by the landing, and
    // T01's branch deleted at the carry
    assert_eq!(step(&l), Ok(true));
    let last = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(last.lines[0]["mode"], l7r_gate_lane_base::lines::MODE);
    assert_eq!(w.origin_holds("T01.txt"), "T01");
    assert!(!holds(&w, "origin/main", "T02.txt"));
    let boxes = w.origin_holds("specs/open/features/461-x/tasks.md");
    assert!(boxes.contains("- [ ] T01 "), "{boxes}");
    assert!(boxes.contains("- [ ] T02 "), "{boxes}");
    assert_eq!(git(&w.clone, &["for-each-ref", T01]), "");
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/l7r/done/"]), "");
    // the landing pushed from the lane's tree, which then took main into staging: it holds origin/main
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let lane_tree = w.checkout.join(WORKTREES).join("land");
    assert_eq!(git(&lane_tree, &["merge-base", "HEAD", &main]), main);
    assert!(w.holds_main("refs/heads/staging"));
    the_checkout_is_left_clean(&w, &checkout_at);
}

// The main checkout: no tool ran in it - clean, on the commit `at` it stood at, its trees under `.worktrees/`.
fn the_checkout_is_left_clean(w: &World, at: &str) {
    assert_eq!(git(&w.checkout, &["status", "--porcelain"]), "");
    assert_eq!(git(&w.checkout, &["rev-parse", "HEAD"]), at);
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

// `tree`'s hold taken out of the pool's registry.
fn released(w: &World, tree: &Path) {
    let held: Vec<Tree> = builder_pool::read_all(&w.common)
        .into_iter()
        .filter(|t| t.tree != tree)
        .collect();
    builder_pool::write(&w.common, &held).unwrap();
}

// `make builder-done` of `task` from `tree`, started at `develop`: the work picked onto `staging`, kept on the task's branch
// `task/461-<task>` as `builder_done`'s `kept_in` keeps it, the tree detached before it, and on the pool's log with the base's word,
// the tree released; the commit's sha.
fn handed_in(w: &World, tree: &Path, task: &str) -> String {
    let work = git(tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let base = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    git(tree, &["checkout", "-q", "--detach", &base]);
    git(tree, &["cherry-pick", &work]);
    let sha = git(tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &sha, &base]);
    let kept = format!("refs/heads/{}", l7r_text::names::branch_of("461", &[task]));
    git(&w.clone, &["update-ref", &kept, &sha]);
    let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": "staged", "detail": format!("461 {task}"), "commit": sha});
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    released(w, tree);
    sha
}
