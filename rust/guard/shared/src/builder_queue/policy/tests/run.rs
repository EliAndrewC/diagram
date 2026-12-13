//! 477 T344, red first: the GM (2026-12-10) asked for the pool to be handed a set of tasks to schedule "without just turning back on
//! and scheduling every open task"; until this only deny-lists existed (`make pool-pause`, `make pool-hold`). Under `make pool-run
//! TASKS=` the ranking offers only the listed tasks, in the order given, put forward whatever their feature's form; every other piece
//! of work is passed over said as off the list; a listed task's own repair stays; and once every listed task is ticked or handed in
//! the run is done, said by its line.

use super::*;
use crate::pool_hold::run as pool_run;

/// The run list `tasks` set in the clone's common directory, follow-ups off.
fn run(clone: &Path, tasks: &str) {
    let names = pool_run::parse(tasks).unwrap();
    pool_run::set(
        &clone.join(".git"),
        &names,
        ("the GM's chosen set", "2026-12-10T08:00:00Z"),
        (false, 2, 10),
    )
    .unwrap();
}

fn why_of(r: &Ranking, name: &str) -> Option<String> {
    r.passed
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.why.clone())
}

#[test]
fn only_the_run_list_s_tasks_are_offered_in_the_gm_s_order() {
    let (_dir, clone) = world("run-only", "");
    // with no run, the default ranks the owed repair, the bugfix and perf work first; 461 T81 (a share feature) is not offered
    let r = ranked(&clone, "");
    assert!(r.run.is_none());
    assert!(names(&r.work).iter().all(|n| n != "461 T81"));
    // the run: 461 T81 first though its feature is not put forward, then 462's queue entry T533
    run(&clone, "461 T81 462 T533");
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["461 T81", "462 T533"]);
    assert_eq!(r.work[0].why, "place 1 of the run list, make pool-run");
    assert_eq!(why_of(&r, "461 T82").as_deref(), Some(run_mod::OFF));
    // the owed repair r1 (of 462 T301, not listed) is passed over in the offer, so no handout yields to it
    assert!(r
        .offered
        .passed
        .iter()
        .any(|(o, why)| o.id == "r1" && why == run_mod::OFF));
    // the GM's order, not the policy's: reversed, 462 T533 first
    run(&clone, "462 T533 461 T81");
    assert_eq!(names(&ranked(&clone, "").work), ["462 T533", "461 T81"]);
    let s = ranked(&clone, "").run.unwrap();
    assert_eq!(s.left, ["462 T533", "461 T81"]);
    assert!(s.done().is_none());
    assert!(s.standing().unwrap().contains("2 of 2 left"));
}

#[test]
fn a_listed_task_s_own_repair_stays_offered_first() {
    let (_dir, clone) = world("run-repair", "");
    run(&clone, "461 T81 462 T301");
    let r = ranked(&clone, "");
    // r1 repairs 462 T301, a listed task: an owed repair first, as ever, then the list's order
    assert_eq!(names(&r.work), ["462 T301", "461 T81", "462 T301"]);
    assert!(matches!(r.work[0].work.source, Source::Repair(_)));
    // a repair listed by its id is offered too
    run(&clone, "r1 461 T81");
    assert_eq!(names(&ranked(&clone, "").work), ["462 T301", "461 T81"]);
}

#[test]
fn a_brief_off_the_list_or_out_of_its_order_departs_from_the_pick() {
    let (_dir, clone) = world("run-departs", "");
    answered(&clone);
    run(&clone, "461 T81 462 T533");
    let r = ranked(&clone, "");
    let departs = |key: &str, task: &str| departs(&r, &clone, key, &[task.to_owned()]).is_some();
    assert!(!departs("461", "T81"));
    assert!(departs("462", "T533"));
    assert!(departs("461", "T82"));
}

#[test]
fn the_run_is_done_once_every_listed_task_is_ticked_or_handed_in() {
    let (_dir, clone) = world("run-done", "");
    // T09 is ticked; T83 is handed in (its done ref); nothing of the run is left, and nothing else is offered
    run(&clone, "461 T09 T83");
    let r = ranked(&clone, "");
    assert!(r.work.is_empty(), "{:?}", names(&r.work));
    let s = r.run.unwrap();
    assert!(s.left.is_empty());
    let line = s.done().unwrap();
    assert!(
        line.starts_with("the run list is done (461 T09, 461 T83): nothing else is handed out"),
        "{line}"
    );
    assert!(s.standing().is_none());
    // the pool-idle Stop's walk says it, with a tree free
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    let read = crate::lane_wake::Reading::new(clone.join(".git"));
    let walk = crate::builder_queue::idle_walk_in(&clone, 3, "", &read, |_| None::<String>);
    assert_eq!(walk.verdict, crate::builder_queue::Verdict::Quiet);
    assert_eq!(walk.run_done, Some(line));
    // its end returns the pool to the policy
    pool_run::clear(&clone.join(".git")).unwrap();
    assert!(!ranked(&clone, "").work.is_empty());
}

#[test]
fn a_follow_up_past_the_cap_is_held_and_the_run_goes_on() {
    let (_dir, clone) = world("run-capped", "");
    let common = clone.join(".git");
    let listed = pool_run::parse("461 T81").unwrap();
    pool_run::set(&common, &listed, ("a set", "t"), (true, 2, 0)).unwrap();
    let line =
        crate::pool_hold::hold_filed_by(&common, "461 T90", "t", (&["461 T81".to_owned()], None))
            .unwrap()
            .unwrap();
    assert!(line.contains("is past the run's cap of 0"), "{line}");
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["461 T81"]);
    assert!(r.run.unwrap().done().is_none());
}

use super::super::run as run_mod;

/// A plan review of 477 T344: `make pool-run` refuses a name with no open box, read as the ranking reads the boxes; a repair's id is
/// the lane's, always taken.
#[test]
fn a_listed_name_is_open_where_its_box_is() {
    let (_dir, clone) = world("run-open", "");
    assert!(pool_run_open(&clone, "461 T81"));
    assert!(!pool_run_open(&clone, "461 T9999"));
    assert!(!pool_run_open(&clone, "9999 T81"));
    assert!(pool_run_open(&clone, "r224"));
}

fn pool_run_open(clone: &Path, name: &str) -> bool {
    super::super::run::open(clone, name)
}

/// 477 T424: `make pool-run`'s reading of a listed name's box - open, ticked or absent, a repair's id open - and a feature whose
/// directory the clone's tree lacks found on `staging`, where the ranking reads its tasks at `hand-in-base` `staged`.
#[test]
fn a_listed_name_s_box_is_read_open_ticked_or_absent_a_feature_staging_alone_holds_too() {
    use run_mod::{mark, Mark};
    let (_dir, clone) = world("run-mark", "");
    assert_eq!(mark(&clone, "461 T81"), Mark::Open);
    assert_eq!(mark(&clone, "461 T09"), Mark::Ticked);
    assert_eq!(mark(&clone, "461 T999"), Mark::Absent);
    assert_eq!(mark(&clone, "r1"), Mark::Open);
    // no staging: a feature the tree lacks is no feature
    assert_eq!(mark(&clone, "9002 T01"), Mark::Absent);
    assert!(!run_mod::open(&clone, "9002 T01"));
    // 9002 filed onto staging, its directory gone from the tree
    put(
        &clone.join("specs/9002-new/tasks.md"),
        "- [ ] T01 filed onto staging\n- [x] T02 ticked\n",
    );
    let git = |args: &[&str]| {
        let ran = crate::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{args:?}");
    };
    git(&["add", "specs/9002-new/tasks.md"]);
    git(&["commit", "-qm", "9002 filed onto staging"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    std::fs::remove_dir_all(clone.join("specs/9002-new")).unwrap();
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    assert_eq!(mark(&clone, "9002 T01"), Mark::Open);
    assert_eq!(mark(&clone, "9002 T02"), Mark::Ticked);
    assert!(run_mod::open(&clone, "9002 T01"));
}

/// 477 T424: a listed name with no box read yet - a follow-up joined from its builder's tree, a task a builder holds - is left,
/// so the run never reads done while it waits; a ticked one is not.
#[test]
fn a_listed_name_with_no_box_read_yet_is_left_a_ticked_one_is_not() {
    let (_dir, clone) = world("run-left", "");
    run(&clone, "461 T09 461 T95");
    let s = ranked(&clone, "").run.unwrap();
    assert_eq!(s.left, ["461 T95"]);
    assert!(s.done().is_none());
}
