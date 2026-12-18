// THE SWITCH END TO END (464 T05, moved from 461 T142; 461 plan D24, FR-012) on a scratch world: the clone, its bare `origin`, the
// lane's tree and the correctness tier's tree in the pool, `staging` and `develop` made by `make tiers-init`'s own function. Each
// way, two pool trees are in flight at the switch (handed out at the start base as the record then named it, handed in after it:
// a tree started at `origin` onto the base the record names by then, one started at `develop` onto `staging` whatever it names,
// 461 plan D18 and D24's way-back row) and a batch is open at it (its runner killed mid-landing); the switch is the verb's
// own (`lane_tier`'s `tiers::switch`), the correctness tier's step and the lane's step and resume the runners' own,
// and at the end every hand-in is on main, its box as its hand-in left it (the landing ticks nothing), and no done ref stands.
//
// The hand-in is a stand-in that reads the record and the tree's registry start as the real one does (`l7r_shared::tiers::hand_in_base`,
// `l7r_shared::builder_pool::started`; the land crate's `followed`): its work picked onto
// `origin/main` after a fetch, or onto `staging`'s tip with `staging` moved by the swap, and its `done` line naming that base. The
// real apply, its conflicts and its first pass are the land crate's (`land/hand_in/tests.rs`, `tests/staged.rs`).

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::builder_pool::{self, Base, Started, Tree};
use l7r_shared::tiers::{self, Start};

use super::*;
use crate::snapshot::{self as check, Seen, Tier};

// Every ground of D24 made to stand: the launcher in the lane's tree (committed to main, the tree brought there), both branches
// at `origin/main`, the correctness tier's tree made by the pool; `review-tier` `builder`, so the snapshot batch asks no tier
// review (464 T09's, `tests/snapshot/review.rs`).
fn ready(w: &World) {
    put(&w.clone, "scripts/gates/l7r-gate.sh", "");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let land = w.land();
    git(&land, &["checkout", "-q", "--detach", "origin/main"]);
    l7r_gate_land::land::branches::init(&w.clone).unwrap();
    check::tree(&w.common, "").unwrap();
    let by = tiers::By {
        why: "the test asks no tier review",
        who: "t",
        utc: "2026-11-29T00:00:00Z",
    };
    tiers::set(&w.clone, tiers::REVIEW_TIER, "builder", by).unwrap();
}

// `make tiers-<way> REASON=` run in the clone: exit 0, nothing on stderr.
fn switched(w: &World, way: &str) -> String {
    let switch = match way {
        "staged" => l7r_gate_lane_tier::tiers::switch::staged,
        _ => l7r_gate_lane_tier::tiers::switch::origin,
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let said = switch(&w.common, &w.clone, "the switch end to end", &now);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    said.stdout
}

// A pool tree handed out for `task` at the start base the record names now, held in the registry with that start recorded (as the
// handout records it, 461 T134), `file` written and committed there.
fn handed_out(w: &World, task: &str, file: &str) -> PathBuf {
    git(&w.clone, &["fetch", "-q", "origin"]);
    let (start, at) = match tiers::start_base(&w.common) {
        Ok(Start::Develop) => ("develop", "refs/heads/develop"),
        _ => ("origin", "origin/main"),
    };
    let tree = w.dir.path().join(format!("p-{task}"));
    let t = tree.to_string_lossy();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &t, at]);
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: tree.clone(),
        feature: "461".to_owned(),
        tasks: vec![task.to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let base = git(&w.clone, &["rev-parse", at]);
    let started = Started {
        start: start.to_owned(),
        base,
    };
    builder_pool::set_started(&w.common, &tree, &started).unwrap();
    put(&tree, file, &format!("{task}\n"));
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", &format!("461 {task}: work")]);
    tree
}

// `make builder-done` of `task` from `tree` at the hand-in base the record names now - `staging` for a tree the registry records
// started at `develop`, whatever the record names: the work picked onto that base, kept under its done ref and on the pool's log
// with the base's word, the tree released; the commit's sha. At `hand-in-ref` `branch` (463 T158) the commit is kept on the task's
// branch `task/461-<task>` in place of its done ref, as `builder_done`'s `kept_in` keeps it, the tree detached before it (463 T163).
pub(super) fn handed_in(w: &World, tree: &Path, task: &str) -> String {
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
        format!(
            "refs/heads/{}",
            l7r_shared::task_refs::branch_of("461", &[task])
        )
    } else {
        format!("refs/l7r/done/461-{task}")
    };
    git(&w.clone, &["update-ref", &kept, &sha]);
    let base_word = if staged { "staged" } else { "origin" };
    let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": base_word, "detail": format!("461 {task}"), "commit": sha});
    let log = w.common.join(l7r_shared::names::POOL_LOG);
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

// One step of the correctness tier, its checks green and its wait none.
fn checked(w: &World) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| check::tree(&w.common, c);
    let make = |_: &Path, _: &str, attempt: &Path| {
        std::fs::write(attempt, "green\n").unwrap();
        0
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

// The lane's next batch run with its `make land` killed: the runner stopped with the batch open, the kill file gone.
fn killed(w: &World) -> Batch {
    std::fs::write(w.common.join("kill"), "").unwrap();
    let err = step(&lane_of(w)).unwrap_err();
    assert!(err.contains("make land ended with no exit code"), "{err}");
    std::fs::remove_file(w.common.join("kill")).unwrap();
    open(w)
}

// Whether `branch` holds `origin/main` as fetched.
pub(super) fn holds_main(w: &World, branch: &str) -> bool {
    git(&w.clone, &["fetch", "-q", "origin"]);
    let base = git(&w.clone, &["merge-base", "origin/main", branch]);
    base == git(&w.clone, &["rev-parse", "origin/main"])
}

// The end each way: every task's file on main and its box left open by the landing (the stand-in hand-in ticks none), no done ref standing, no batch open.
fn all_on_main(w: &World, tasks: &[&str]) {
    for t in tasks {
        assert_eq!(w.origin_holds(&format!("{t}.txt")), *t);
    }
    let boxes = w.origin_holds("specs/461-x/tasks.md");
    for t in tasks {
        assert!(boxes.contains(&format!("- [ ] {t} ")), "{t}: {boxes}");
    }
    assert_eq!(w.refs(), "");
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
}

#[test]
fn origin_to_staged_with_two_trees_in_flight_and_a_batch_open_lands_every_hand_in_on_main() {
    let w = world("switch-to-staged");
    ready(&w);
    // at origin: T01 handed in, its batch open at the switch; T02 and T03 handed out at origin/main
    let t01 = handed_out(&w, "T01", "T01.txt");
    let one = handed_in(&w, &t01, "T01");
    let b = killed(&w);
    assert_eq!(b.changes, [one.clone()]);
    let t02 = handed_out(&w, "T02", "T02.txt");
    let t03 = handed_out(&w, "T03", "T03.txt");
    let said = switched(&w, "staged");
    assert!(
        said.starts_with(
            "tiers: hand-in-base origin -> staged\ntiers: start-base origin -> develop\n"
        ),
        "{said}"
    );
    assert_eq!(tiers::start_base(&w.common), Ok(Start::Develop));
    // the trees in flight hand in onto staging's tip, not main
    let two = handed_in(&w, &t02, "T02");
    let three = handed_in(&w, &t03, "T03");
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), three);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{three}^")]), two);
    assert!(!git(&w.clone, &["show", "origin/main:specs/461-x/tasks.md"]).contains("[x]"));
    // the open batch resumed by the runner's start: its origin change lands
    let l = lane_of(&w);
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(w.origin_holds("T01.txt"), "T01");
    // nothing on develop yet: the lane forms no batch of staging's hand-ins
    assert_eq!(step(&l), Ok(false));
    // the correctness tier takes main into staging and runs it green: develop moves; then develop's snapshot lands
    assert!(checked(&w));
    assert!(holds_main(&w, "refs/heads/develop"));
    assert_eq!(step(&l), Ok(true));
    let last = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(last.lines[0]["mode"], crate::lines::MODE);
    assert_eq!(last.changes, [two, three]);
    all_on_main(&w, &["T01", "T02", "T03"]);
    // staging holds main after the push
    assert!(holds_main(&w, "refs/heads/staging"));
}

#[test]
fn staged_to_origin_with_two_trees_in_flight_and_a_batch_open_lands_every_hand_in_on_main() {
    let w = world("switch-to-origin");
    ready(&w);
    switched(&w, "staged");
    // staged: T01 handed in and run green, so on develop; its snapshot batch open at the switch
    let t01 = handed_out(&w, "T01", "T01.txt");
    let one = handed_in(&w, &t01, "T01");
    assert!(checked(&w));
    let b = killed(&w);
    assert_eq!(b.lines[0]["mode"], crate::lines::MODE);
    assert_eq!(b.changes, [one]);
    // T02 handed in onto staging, not yet run; T03 and T04 handed out at develop
    let t02 = handed_out(&w, "T02", "T02.txt");
    handed_in(&w, &t02, "T02");
    let t03 = handed_out(&w, "T03", "T03.txt");
    let t04 = handed_out(&w, "T04", "T04.txt");
    let said = switched(&w, "origin");
    assert!(
        said.starts_with(
            "tiers: start-base develop -> origin\ntiers: hand-in-base staged -> origin\n"
        ),
        "{said}"
    );
    assert!(
        said.contains("tiers: staging and develop stand; both tiers keep running"),
        "{said}"
    );
    // the trees in flight, handed out at develop, hand in onto staging all the same (D18, D24's way-back row): their work may rest
    // on code main lacks
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    let three = handed_in(&w, &t03, "T03");
    let four = handed_in(&w, &t04, "T04");
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{three}^")]), staging);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{four}^")]), three);
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), four);
    // the open snapshot batch resumed: T01 lands
    let l = lane_of(&w);
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(w.origin_holds("T01.txt"), "T01");
    // the lane at origin takes every hand-in still waiting - T02, T03 and T04 from staging - as one batch
    assert_eq!(step(&l), Ok(true));
    all_on_main(&w, &["T01", "T02", "T03", "T04"]);
    // staging and develop drain: the correctness tier takes main into staging and moves develop, so all three hold the same
    assert!(checked(&w));
    assert!(holds_main(&w, "refs/heads/staging"));
    assert!(holds_main(&w, "refs/heads/develop"));
    assert_eq!(step(&l), Ok(false));
}

// A SWITCH RECORD MISSING FROM THE COORDINATOR'S TREE STOPS THE STEP (477 T176): read as the default, it batched staged hand-ins
// one commit at a time as `origin` hand-ins (lane-321 onward, 2026-12-08), the record moved by 484 T13 out of the build's reach.
#[test]
fn a_switch_record_missing_from_the_coordinators_tree_stops_the_step() {
    let w = world("switch-missing");
    w.hand_in("461", "T01", "a.txt", "a\n");
    put(&w.clone, "rust/Cargo.toml", "");
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("docs/settings/switches.json is missing"),
        "{err}"
    );
    assert!(w.events().is_empty(), "{:?}", w.events());
}
