// Under `make pool-run TASKS=` the ranking offers only the listed tasks, in the order given, put forward whatever their feature's
// form; every other piece of work is passed over said as off the list. A lane repair stays offered; and once every listed task is
// ticked or handed in the run is done, said by its line.

use super::*;
use crate::builder_queue::policy;
use crate::builder_queue::policy::run::{mark, Mark};
use l7r_lane::pool_hold::run as pool_run;
use std::fmt::Write as _;

// The run list `tasks` set in the clone's common directory, follow-ups off.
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

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn only_the_run_list_s_tasks_are_offered_in_the_gm_s_order() {
    let (_dir, clone) = world("run-only", "");
    // with no run, the default ranks the owed repair, the bugfix and perf work first; 461 T81 (a share feature) is not offered
    let r = ranked(&clone, "");
    assert!(r.run.is_none());
    assert!(names(&r.work).iter().all(|n| n != "461 T81"));
    // the run: 461 T81 first though its feature is not put forward, then 462's queue entry T533 (the owed repair r1 is answered
    // first, since a lane repair is offered whatever the list)
    answered(&clone);
    run(&clone, "461 T81 462 T533");
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["461 T81", "462 T533"]);
    assert_eq!(r.work[0].why, "place 1 of the run list, make pool-run");
    assert_eq!(why_of(&r, "461 T82").as_deref(), Some(run_mod::OFF));
    // the GM's order, not the policy's: reversed, 462 T533 first
    run(&clone, "462 T533 461 T81");
    assert_eq!(names(&ranked(&clone, "").work), ["462 T533", "461 T81"]);
    let s = ranked(&clone, "").run.unwrap();
    assert_eq!(s.left, ["462 T533", "461 T81"]);
    assert!(s.done().is_none());
    assert!(s.standing().unwrap().contains("2 of 2 left"));
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_listed_task_s_own_repair_stays_offered_first() {
    let (_dir, clone) = world("run-repair", "");
    run(&clone, "461 T81 462 T301");
    let r = ranked(&clone, "");
    // r1 repairs 462 T301, a listed task: an owed repair first, then the list's order
    assert_eq!(names(&r.work), ["462 T301", "461 T81", "462 T301"]);
    assert!(matches!(r.work[0].work.source, Source::Repair(_)));
    // a repair listed by its id is offered too
    run(&clone, "r1 461 T81");
    assert_eq!(names(&ranked(&clone, "").work), ["462 T301", "461 T81"]);
}

// A lane repair owed is the lane's own work, never the run list's to confine: offered first, as an owed repair is with no run.
// Passed over as off the list, it would get no builder from the runner's walk and no pass at the builder count, and the lane would
// stand still behind it.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn an_owed_lane_repair_off_the_list_is_offered_first() {
    let (_dir, clone) = world("run-lane-repair", "");
    run(&clone, "461 T81 462 T533");
    let r = ranked(&clone, "");
    // r1 repairs 462 T301, which the run does not list: offered all the same, ahead of the list's order
    assert_eq!(names(&r.work), ["462 T301", "461 T81", "462 T533"]);
    assert!(matches!(r.work[0].work.source, Source::Repair(_)));
    assert!(r.offered.ready.iter().any(|o| o.id == "r1"));
    assert!(!r.offered.passed.iter().any(|(o, _)| o.id == "r1"));
    // and the handout's owed repairs, which pass the count and take the memory line's yield, name it
    let owed = crate::handout::owed(&clone.join(".git"), &[]);
    assert!(owed.iter().any(|o| o.id == "r1"), "{owed:?}");
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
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

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn the_run_is_done_once_every_listed_task_is_ticked_or_handed_in() {
    let (_dir, clone) = world("run-done", "");
    // the owed repair r1 answered: a lane repair is offered whatever the list
    answered(&clone);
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
    let read = l7r_lane::lane_wake::Reading::new(clone.join(".git"));
    let walk = crate::builder_queue::idle_walk_in(&clone, 3, "", &read, |_| None::<String>);
    assert_eq!(walk.verdict, crate::builder_queue::Verdict::Quiet);
    assert_eq!(walk.run_done, Some(line));
    // its end returns the pool to the policy
    pool_run::clear(&clone.join(".git")).unwrap();
    assert!(!ranked(&clone, "").work.is_empty());
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_follow_up_past_the_cap_is_held_and_the_run_goes_on() {
    let (_dir, clone) = world("run-capped", "");
    answered(&clone);
    let common = clone.join(".git");
    let listed = pool_run::parse("461 T81").unwrap();
    pool_run::set(&common, &listed, ("a set", "t"), (true, 2, 0)).unwrap();
    let line = l7r_lane::pool_hold::hold_filed_by(
        &common,
        "461 T90",
        "t",
        (&["461 T81".to_owned()], None),
    )
    .unwrap()
    .unwrap();
    assert!(line.contains("is past the run's cap of 0"), "{line}");
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["461 T81"]);
    assert!(r.run.unwrap().done().is_none());
}

use super::super::run as run_mod;

// `make pool-run` refuses a name with no open box, read as the ranking reads the boxes; a repair's id is the lane's, always taken.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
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

// `make pool-run`'s reading of a listed name's box - open, ticked or absent, a repair's id open - and a feature whose directory the
// clone's tree lacks found on `staging`, where the ranking reads its tasks at `hand-in-base` `staged`.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_listed_name_s_box_is_read_open_ticked_or_absent_a_feature_staging_alone_holds_too() {
    use run_mod::{mark, Mark};
    let (_dir, clone) = world("run-mark", "");
    assert_eq!(mark(&clone, "461 T81"), Mark::Open);
    assert_eq!(mark(&clone, "461 T09"), Mark::Ticked);
    assert_eq!(mark(&clone, "461 T999"), Mark::Absent);
    assert_eq!(mark(&clone, "r1"), Mark::Open);
    // `make prioritize` reads a feature's open boxes where mark reads a box
    let (open, _queue) = run_mod::feature(&clone, "461").unwrap();
    assert!(open.iter().any(|(id, _)| id == "T81"), "{open:?}");
    assert!(!open.iter().any(|(id, _)| id == "T09"));
    // no staging: a feature the tree lacks is no feature
    assert_eq!(mark(&clone, "9002 T01"), Mark::Absent);
    assert!(run_mod::feature(&clone, "9002").is_none());
    assert!(!run_mod::open(&clone, "9002 T01"));
    // 9002 filed onto staging, its directory gone from the tree
    put(
        &clone.join("specs/9002-new/tasks.md"),
        "- [ ] T01 filed onto staging\n- [x] T02 ticked\n",
    );
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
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

// A listed name with no box read yet - a follow-up joined from its builder's tree, a task a builder holds - is left, so the run
// never reads done while it waits; a ticked one is not.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_listed_name_with_no_box_read_yet_is_left_a_ticked_one_is_not() {
    let (_dir, clone) = world("run-left", "");
    run(&clone, "461 T09 461 T95");
    let s = ranked(&clone, "").run.unwrap();
    assert_eq!(s.left, ["461 T95"]);
    assert!(s.done().is_none());
    // a name whose feature neither the tree nor `staging` holds reads absent, so it is left too
    run(&clone, "461 T09 9999 T01");
    let s = ranked(&clone, "").run.unwrap();
    assert_eq!(s.left, ["9999 T01"]);
}

// At `run-dispatch=runner`, while the lane's runner lives, the session's offers pass over the run list's picks the runner briefs
// itself within its poll - its lane repairs too, said `<name> (repair <id>)` - never a piece that runner gave back (`run-refused`
// under this list); with the knob at `session`, or no runner living, every piece is kept.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_run_list_s_picks_the_runner_takes_are_passed_over_while_it_lives() {
    let (_dir, clone) = world("run-runners", "");
    let common = clone.join(".git");
    run(&clone, "461 T81 462 T301");
    let r = ranked(&clone, "");
    let asked = || {
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        let (kept, passed) = run_mod::runners(&read, r.run.as_ref(), r.work.iter().collect());
        (names_of(&kept), passed)
    };
    // the owed repair r1 (of the listed 462 T301) first, then the list's order
    let all: Vec<String> = ["462 T301", "461 T81", "462 T301"].map(String::from).into();
    // the knob's default (session), the runner living: all kept
    let lane = common.join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let held =
        l7r_os::tool::flock_within(&lane.join(l7r_lane_facts::runner::RUNNER_LOCK), 1.0).unwrap();
    let held = held.unwrap();
    assert_eq!(asked(), (all.clone(), Vec::new()));
    // runner, the runner living: the two listed tasks and the run's repair passed over
    let by = l7r_lane::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let (kept, passed) = asked();
    assert!(kept.is_empty(), "{kept:?}");
    assert_eq!(passed, ["462 T301 (repair r1)", "461 T81", "462 T301"]);
    // a task the runner gave back under this run list is the session's; one refused under another list is not
    let utc = r.run.as_ref().unwrap().run.utc.clone();
    put(
        &lane.join("lane.jsonl"),
        &format!(
            "{}\n{}\n{}\n",
            serde_json::json!({"utc": "t", "event": "move", "move": run_mod::RUNNER_REFUSED, "task": "461 T81", "run": utc}),
            serde_json::json!({"utc": "t", "event": "move", "move": run_mod::RUNNER_REFUSED, "task": "462 T301", "run": "another"}),
            serde_json::json!({"utc": "t", "event": "move", "move": run_mod::RUNNER_REFUSED, "task": "462 T301 (repair r1)", "run": utc}),
        ),
    );
    // the repair given back by its own name, not its task's
    let (kept, passed) = asked();
    assert_eq!(kept, ["462 T301", "461 T81"]);
    assert_eq!(passed, ["462 T301"]);
    // no runner living: all kept
    // let go by `flock -u`: a child another test thread forked keeps a copy of the descriptor past the drop
    assert!(l7r_os::tool::flock(&held, "-u"));
    drop(held);
    assert_eq!(asked(), (all.clone(), Vec::new()));
    // a supervisor restarting the runner (its lock held, the runner's free): the runner's picks passed over still
    let sup = l7r_os::tool::flock_within(&lane.join("supervise-lane.lock"), 1.0).unwrap();
    let sup = sup.unwrap();
    let (kept, passed) = asked();
    assert_eq!(
        (kept, passed),
        (
            vec!["462 T301".to_owned(), "461 T81".to_owned()],
            vec!["462 T301".to_owned()]
        )
    );
    assert!(l7r_os::tool::flock(&sup, "-u"));
    drop(sup);
    assert_eq!(asked(), (all, Vec::new()));
    // no run list standing: nothing asked, all kept
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    let (kept, passed) = run_mod::runners(&read, None, r.work.iter().collect());
    assert_eq!((kept.len(), passed.len()), (3, 0));
}

fn names_of(r: &[&Ranked]) -> Vec<String> {
    r.iter().map(|r| r.work.name()).collect()
}

// The session's walk (the pool-idle Stop's, `make lane-wait`'s offer, the watchdog's) passes the runner's picks over - quiet with a
// tree free where the run list is all the runner's - while the runner's own walk names the list's first; and `make builder-next`
// says each one passed over.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_session_s_walk_passes_the_runner_s_picks_over_and_the_runner_s_walk_names_them() {
    use crate::builder_queue::{idle_walk_in, runner_walk_in, Verdict};
    let (_dir, clone) = world("run-runner-walk", "");
    answered(&clone);
    let common = clone.join(".git");
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    run(&clone, "461 T81");
    let by = l7r_lane::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let walks = || {
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        let session = idle_walk_in(&clone, 3, "", &read, |_| None::<String>).verdict;
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        let runner = runner_walk_in(&clone, (3, 0), &read, |_| None::<String>).verdict;
        (session, runner)
    };
    let is_pick = |v: &Verdict| matches!(v, Verdict::Idle(i) if i.unlisted.first().is_some_and(|u| u.tasks == "461 T81"));
    // no runner living: both walks name it
    let (session, runner) = walks();
    assert!(is_pick(&session) && is_pick(&runner), "{session:?}");
    let held = l7r_os::tool::flock_within(
        &common
            .join("l7r-lane")
            .join(l7r_lane_facts::runner::RUNNER_LOCK),
        1.0,
    )
    .unwrap()
    .unwrap();
    let (session, runner) = walks();
    assert_eq!(session, Verdict::Quiet);
    assert!(is_pick(&runner), "{runner:?}");
    let r = ranked(&clone, "");
    let (kept, said) = run_mod::runners_said(&common, &r);
    assert!(kept.is_empty());
    assert_eq!(
        said,
        [format!("passed over: 461 T81 - {}", run_mod::RUNNER_TAKES)]
    );
    // let go by `flock -u`: a child another test thread forked keeps a copy of the descriptor past the drop
    assert!(l7r_os::tool::flock(&held, "-u"));
    drop(held);
}

// Catches a session that briefs by hand what promotion's runner is about to start, with no run list standing: the whole ranking is that
// runner's, and a task it was refused is not handed back, save a research task, which its walk leaves to the research places.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_with_no_run_list_gives_nothing_back_to_the_session() {
    let (_dir, clone) = world("run-stand-in", "");
    let common = clone.join(".git");
    let lane = common.join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let r = ranked(&clone, "");
    assert!(r.run.is_none());
    let asked = || {
        let (kept, said) = run_mod::runners_said(&common, &r);
        (names_of(&kept), said)
    };
    let all: Vec<String> = r.work.iter().map(|w| w.work.name()).collect();
    let by = l7r_lane::tiers::By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T00:00:00Z",
    };
    let set = |k: &str, to: &str| l7r_lane::tiers::set(&clone, k, to, by).unwrap();
    set(l7r_lane::tiers::RUN_DISPATCH, "runner");
    set(l7r_lane_facts::knobs::HAND_IN_BASE, "staged");
    // no runner of promotion's lives: the session's
    assert_eq!(asked(), (all.clone(), Vec::new()));
    let held = l7r_os::tool::flock_within(&lane.join(l7r_lane::lane_wake::CHECK_LOCK), 1.0);
    let held = held.unwrap().unwrap();
    let takes = |n: &str| format!("passed over: {n} - {}", run_mod::RUNNER_TAKES);
    let named: Vec<String> = r
        .work
        .iter()
        .map(|w| takes(&run_mod::runner_name(&w.work)))
        .collect();
    assert_eq!(asked(), (Vec::new(), named.clone()));
    let refused = |run: &str| {
        let line = |w: &Ranked| {
            let name = run_mod::runner_name(&w.work);
            serde_json::json!({"utc": "t", "event": "move", "move": run_mod::RUNNER_REFUSED, "task": name, "run": run})
        };
        let lines: Vec<String> = r.work.iter().map(|w| format!("{}\n", line(w))).collect();
        put(&lane.join("lane.jsonl"), &lines.concat());
    };
    refused(pool_run::STAND_IN);
    assert_eq!(asked(), (Vec::new(), named));
    // a documentation task is the runner's as any other; a research task is none of its walk's. Its line is read in the coordinator's tree
    let own = "specs/462-efficiency-backlog/tasks.md";
    let text = std::fs::read_to_string(clone.join(own)).unwrap();
    let tree = l7r_text::layout::Layout::from_common(&common).coordinator();
    let tagged = |kind: &str| {
        let line = format!("- [ ] T533 [kind: docs/{kind}] disk");
        put(&tree.join(own), &text.replace("- [ ] T533 disk", &line));
        asked().0
    };
    assert_eq!(tagged("tooling"), Vec::<String>::new());
    assert_eq!(tagged("map"), ["462 T533"]);
    assert!(l7r_os::tool::flock(&held, "-u"));
}

// Catches a page of lines where the runner takes a ranking of hundreds.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_s_picks_past_the_first_few_are_counted() {
    let taken: Vec<String> = (1..=7).map(|n| format!("477 T{n}")).collect();
    let said = run_mod::taken_said(&taken);
    assert_eq!(said.len(), 6);
    assert_eq!(
        said[5],
        format!("passed over: 2 more - {}", run_mod::RUNNER_TAKES)
    );
    assert_eq!(run_mod::taken_said(&taken[..5]).len(), 5);
}

// With no run standing, a priority set by `make prioritize` ranks first after an owed repair, the rest in the policy's order behind
// it, nothing passed over; cleared, the policy's order again.
#[test]
fn a_priority_with_no_run_standing_ranks_first_after_an_owed_repair() {
    let (_dir, clone) = world("run-priority", "");
    let common = clone.join(".git");
    let before = names(&ranked(&clone, "").work);
    pool_run::write_priority(&common, &["462 T533".to_owned()], "u").unwrap();
    let r = ranked(&clone, "");
    let after = names(&r.work);
    let at = after.iter().position(|n| n == "462 T533").unwrap();
    assert!(
        matches!(r.work[0].work.source, Source::Repair(_)),
        "{after:?}"
    );
    assert_eq!(at, 1, "{after:?}");
    assert_eq!(
        r.work[at].why,
        "place 1 of the priority, make prioritize - first after an owed repair"
    );
    // the rest keep the policy's order, nothing passed over
    let rest: Vec<&String> = after.iter().filter(|n| *n != "462 T533").collect();
    let was: Vec<&String> = before.iter().filter(|n| *n != "462 T533").collect();
    assert_eq!(rest, was);
    assert_eq!(pool_run::standing_priority(&common), ["462 T533"]);
    pool_run::write_priority(&common, &[], "u").unwrap();
    assert_eq!(names(&ranked(&clone, "").work), before);
    assert!(pool_run::standing_priority(&common).is_empty());
}

// A lane repair the session's offers pass over as the runner's is named by the runner's own walk at a full builder count too: the
// handout's own rule lets an owed repair past the count (`handout::own`), and the runner's walk asks it of each pick. Going quiet
// at the count before asking, it would leave the repair to nobody, since the session was told it is the runner's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_the_session_passes_to_the_runner_is_named_by_the_runner_s_walk_at_a_full_count() {
    use crate::builder_queue::{runner_walk_in, Verdict};
    let (_dir, clone) = world("run-runner-count", "");
    let common = clone.join(".git");
    run(&clone, "461 T81 462 T301");
    let by = l7r_lane::tiers::By {
        why: "477 T496's test",
        who: "test",
        utc: "2026-12-13T17:00:00Z",
    };
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    let held = l7r_os::tool::flock_within(
        &common
            .join("l7r-lane")
            .join(l7r_lane_facts::runner::RUNNER_LOCK),
        1.0,
    )
    .unwrap()
    .unwrap();
    // one builder counted, its tree held by a run-list task (no repair of the runners'), one tree free
    let at = |b: &str| {
        let p = clone.join(".worktrees").join(b);
        std::fs::create_dir_all(&p).unwrap();
        p.to_string_lossy().into_owned()
    };
    let busy = tree(&at("b2"), "461", &["T81"]);
    l7r_text::builder_pool::write(&common, &[busy, tree(&at("b1"), "", &[])]).unwrap();
    // the session's offer passes the run's repair over as the runner's
    let (_, said) = run_mod::runners_said(&common, &ranked(&clone, ""));
    let repair = "462 T301 (repair r1)";
    assert!(
        said.contains(&format!(
            "passed over: {repair} - {}",
            run_mod::RUNNER_TAKES
        )),
        "{said:?}"
    );
    // the runner's walk at the count: the handout refuses every pick but the owed repair, which it lets past the count
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    let count = |p: &crate::handout::Pick| (!p.repair).then(|| "count".to_owned());
    let walk = runner_walk_in(&clone, (1, 0), &read, count);
    let named =
        matches!(&walk.verdict, Verdict::Idle(i) if i.pick.repair && i.tasks.starts_with(repair));
    assert!(named, "{:?}", walk.verdict);
    assert!(l7r_os::tool::flock(&held, "-u"));
    drop(held);
}

// At a full builder count, a tree free, the session's walk names the owed lane repair `make builder-tree` serves past it - alone,
// no ordinary pick after it - and is quiet with that repair passed over. Quiet at the count unasked, the watchdog would wake no
// session for a repair `make builder-next` names.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn an_owed_repair_is_named_by_the_session_s_walk_at_a_full_count() {
    use crate::builder_queue::{idle_walk_in, Verdict};
    let (_dir, clone) = world("run-session-count", "");
    let common = clone.join(".git");
    crate::builder_queue::light::record(&common, 0);
    let at = |b: &str| {
        let p = clone.join(".worktrees").join(b);
        std::fs::create_dir_all(&p).unwrap();
        p.to_string_lossy().into_owned()
    };
    let busy = tree(&at("b2"), "461", &["T81"]);
    l7r_text::builder_pool::write(&common, &[busy, tree(&at("b1"), "", &[])]).unwrap();
    let walk = |builders: usize| {
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        match idle_walk_in(&clone, builders, "", &read, |_| None::<String>).verdict {
            Verdict::Idle(i) => (i.pick.repair, i.tasks, i.next),
            _ => (false, String::new(), Vec::new()),
        }
    };
    let (repair, tasks, next) = walk(1);
    assert!(
        repair && tasks.starts_with("462 T301 (repair r1)"),
        "{tasks}"
    );
    assert_eq!(next, [""; 0]);
    // under the count the ordinary picks follow it
    let (repair, _, next) = walk(3);
    assert!(repair && !next.is_empty(), "{next:?}");
    // the repair passed over: nothing passes the count
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    let none = idle_walk_in(&clone, 1, "462 T301 (repair r1)", &read, |_| None::<String>);
    assert_eq!(none.verdict, Verdict::Quiet);
}

// A listed task built and ticked inside another task's hand-in (`make builder-done ALSO=`) is never offered, whatever the tree's
// own tasks.md still says: at `hand-in-base` `staged` its box is read as `staging` holds it - archived there - and its done ref
// passes it over while it stands and after the carry deletes it; a listed task whose done ref stands, its box still open on
// `staging`, is passed over too.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_listed_task_ticked_on_staging_or_kept_by_its_done_ref_is_never_offered() {
    let (_dir, clone) = world("run-ticked-on-staging", "");
    answered(&clone);
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    // staging: T81 ticked and archived by another task's hand-in, T82 open with a done ref of its own (a hand-in owed its carry)
    let tasks = clone.join("specs/461-landing-lane/tasks.md");
    let open = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &open.replace("- [ ] T81 phase 3, its policy\n", ""));
    put(
        &clone.join("specs/461-landing-lane/tasks-done.md"),
        "- [x] T81 phase 3, its policy\n",
    );
    git(&["add", "specs"]);
    git(&["commit", "-qm", "461 T83: T81 built here"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    git(&["update-ref", "refs/l7r/done/461-T81", "HEAD"]);
    git(&["update-ref", "refs/l7r/done/461-T82", "HEAD"]);
    // the tree's own copy, taken before that hand-in, still reads both open
    put(&tasks, &open);
    std::fs::remove_file(clone.join("specs/461-landing-lane/tasks-done.md")).unwrap();
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    run(&clone, "461 T81 461 T82 462 T533");
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["462 T533"]);
    assert_eq!(r.run.unwrap().left, ["462 T533"]);
    // the carry deletes T81's done ref: its box, ticked on staging, still holds it back
    git(&["update-ref", "-d", "refs/l7r/done/461-T81"]);
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["462 T533"]);
    assert_eq!(r.run.unwrap().left, ["462 T533"]);
}

// A listed name is read from the ranking's own reads: the git starts a ranking makes do not grow with the run list's ticked names.
// Each name asking git for its feature's tasks afresh would start thousands of git processes in one `make queue`.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_run_list_s_ticked_names_start_no_git_of_their_own() {
    let (_dir, clone) = world("run-ticked-reads", "");
    answered(&clone);
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    // staging: twelve of 461's boxes ticked and archived
    let ticked: Vec<String> = (40..52).map(|n| format!("461 T{n}")).collect();
    let done: String = (40..52).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "- [x] T{n} ticked");
        folded
    });
    put(&clone.join("specs/461-landing-lane/tasks-done.md"), &done);
    git(&["add", "specs"]);
    git(&["commit", "-qm", "461's ticked boxes"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    let starts = |list: &str| {
        run(&clone, list);
        let before = l7r_os::testkit::git::asked();
        let r = ranked(&clone, "");
        let n = l7r_os::testkit::git::asked() - before;
        assert_eq!(r.run.unwrap().left, ["462 T533"], "{list}");
        n
    };
    let few = format!("{} 462 T533", ticked[..2].join(" "));
    // the first ranking alone asks what the commit's own tree is, an answer kept for good (`l7r_os::ref_tips`)
    assert!(starts(&few) > 0);
    let two = starts(&few);
    let twelve = starts(&format!("{} 462 T533", ticked.join(" ")));
    assert!(two > 0);
    assert_eq!(twelve, two);
}

// Each listed task above the pick that the ranking does not offer is named by its place, with the reason that holds it, so that the
// list's head cannot stand unoffered with nobody told.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn each_listed_task_passed_over_above_the_pick_is_named_with_its_reason() {
    let (_dir, clone) = world("run-passed", "");
    answered(&clone);
    // no run stands: nothing to name
    assert!(run_mod::passed_over(&ranked(&clone, ""), None).is_empty());
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T1 in flight\n- [ ] T2 waits\n- [ ] T3 clashes\n- [ ] T4 free\n- [ ] T5 oversized\n- [ ] T6 later\n- [x] T7 done\n- [ ] T8 clashes after the pick\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T1 fix crates=rust/a files=-\nT2 fix crates=- files=b waits=T4\nT3 fix crates=rust/a files=-\nT4 fix crates=- files=c\nT5 measurement measures=8 crates=- files=d\nT6 fix crates=- files=e\nT8 fix crates=rust/a/src files=-\n",
    );
    let at = clone.join(".worktrees/b0").to_string_lossy().into_owned();
    l7r_text::builder_pool::write(&clone.join(".git"), &[tree(&at, "462", &["T1"])]).unwrap();
    let over = |tasks: &str, pick: Option<&str>| {
        run(&clone, tasks);
        let r = ranked(&clone, "");
        let pick = pick.map(|n| r.work.iter().find(|w| w.work.name() == n).unwrap());
        run_mod::passed_over(&r, pick.map(|w| &w.work))
            .into_iter()
            .map(|(n, p)| format!("{n}. {}: {}", p.name, p.why))
            .collect::<Vec<_>>()
    };
    let all = "462 T1 T7 T2 T3 T8 T99 T5 T4 T6";
    let said = over(all, None);
    // T1 holds its tree and T7 is ticked, so neither is passed over; T6 stands below the pick
    assert_eq!(said.len(), 5, "{said:#?}");
    assert_eq!(said[0], "3. 462 T2: its queue line waits on T4");
    for (n, task) in [(1, "4. 462 T3"), (2, "5. 462 T8")] {
        let want = format!("{task}: it overlaps T1 in flight at rust/a");
        assert_eq!(said[n], want);
    }
    assert_eq!(said[3], format!("6. 462 T99: {}", run_mod::UNSAID));
    let sizing = "7. 462 T5: its own brief is refused by the sizing rule: ";
    assert!(said[4].starts_with(sizing), "{said:#?}");
    // a pick lower in the list than its first offered: what stands between them is named, the offered T4 not
    let said = over("462 T4 T2 T6", Some("462 T6"));
    assert_eq!(said, ["2. 462 T2: its queue line waits on T4"]);
    // the list's head is the pick: nothing above it
    assert!(over("462 T4 T2 T6", None).is_empty());
    // nothing of the list is offered: the whole of what is left is named
    assert_eq!(over("462 T3 T2", None).len(), 2);
    // a task the ranking itself passed over is named with the ranking's reason
    let held = ["462 T4".to_owned()];
    l7r_lane::pool_hold::set(&clone.join(".git"), &held, "the GM's go", "t").unwrap();
    let said = over("462 T4 T6", Some("462 T6"));
    assert_eq!(said.len(), 1, "{said:#?}");
    assert!(said[0].starts_with("1. 462 T4: ") && said[0].contains("the GM's go"));
    // a bundle in flight by its other task's tree: its queue line names no wait
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T1,T2 fix crates=rust/a files=-\nT6 fix crates=- files=e\n",
    );
    let said = over("462 T2 T6", None);
    assert_eq!(said, [format!("1. 462 T2: {}", run_mod::UNSAID)]);
}

// An owed repair is ranked ahead of the list, so it marks no place: the list's first offered task does.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn an_owed_repair_as_the_pick_cuts_the_list_at_its_first_offered_task() {
    let (_dir, clone) = world("run-passed-repair", "");
    run(&clone, "462 T99 461 T81 462 T301");
    let r = ranked(&clone, "");
    assert!(matches!(r.work[0].work.source, Source::Repair(_)));
    let over = run_mod::passed_over(&r, Some(&r.work[0].work));
    let named: Vec<(usize, &str)> = over.iter().map(|(n, p)| (*n, p.name.as_str())).collect();
    assert_eq!(named, [(1, "462 T99")]);
}

// A task `make prioritize` puts first with no run standing and no queue line still waits on the `(waits: <task> lands)` clause
// ending its line while that task's box is open: the priority reorders the offers, never one a wait held back. A clause at the
// line's end is read as one after the tags is (`l7r_records::features::waits`).
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_prioritized_task_with_no_queue_line_still_waits_on_its_line() {
    let (_dir, clone) = world("run-priority-waits", &format!("461 all{WORDS}\n"));
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T32 the measurement\n- [ ] T37 [kind: local/tooling] step 1 (waits: T32 lands)\n- [ ] T38 later\n",
    );
    let at = |b: &str| {
        clone
            .join(".worktrees")
            .join(b)
            .to_string_lossy()
            .into_owned()
    };
    l7r_text::builder_pool::write(
        &clone.join(".git"),
        &[tree(&at("b0"), "461", &["T32"]), tree(&at("b1"), "", &[])],
    )
    .unwrap();
    let first = ["461 T32".to_owned(), "461 T37".to_owned()];
    pool_run::write_priority(&clone.join(".git"), &first, "u").unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    assert!(!all.contains(&"461 T37".to_owned()), "{all:?}");
    assert_eq!(why_of(&r, "461 T37").as_deref(), Some("it waits on T32"));
    // T32 landed, its box ticked: T37 is offered, first of the priority left
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [x] T32 the measurement\n- [ ] T37 [kind: local/tooling] step 1 (waits: T32 lands)\n- [ ] T38 later\n",
    );
    let r = ranked(&clone, "");
    let p = r.work.iter().find(|w| w.work.name() == "461 T37").unwrap();
    assert!(p.why.starts_with("place 2 of the priority"), "{}", p.why);
}

// With no run standing, each prioritized task left out is named by its place, wherever the pick stands, so that its absence does
// not go unsaid; a ticked one is not; one whose feature is not put forward is offered.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn every_prioritized_task_left_out_is_named_with_its_reason() {
    let (_dir, clone) = world("run-priority-over", "");
    let common = clone.join(".git");
    answered(&clone);
    // no priority: nothing to name, and 461 T81's feature is not put forward
    let r = ranked(&clone, "");
    assert!(run_mod::priority_over(&r).is_empty());
    assert!(!names(&r.work).contains(&"461 T81".to_owned()));
    l7r_lane::pool_hold::set(&common, &["462 T533".to_owned()], "the GM's go", "t").unwrap();
    let first = [
        "461 T81", "461 T09", "461 T76", "462 T533", "461 T83", "461 T99", "461 T82",
    ]
    .map(str::to_owned);
    pool_run::write_priority(&common, &first, "u").unwrap();
    let mut r = ranked(&clone, "");
    assert_eq!(names(&r.work)[..2], ["461 T81", "461 T82"]);
    let said = |r: &Ranking| -> Vec<String> {
        run_mod::priority_over(r)
            .into_iter()
            .map(|(n, p)| format!("{n}. {}: {}", p.name, p.why))
            .collect()
    };
    let b0 = clone.join(".worktrees/b0");
    let held =
        "held for the GM's go, make pool-hold (the GM's go; make pool-hold CLEAR=1 lifts it)";
    let want = [
        format!("3. 461 T76: in flight ({})", b0.display()),
        format!("4. 462 T533: {held}"),
        format!("5. 461 T83: {}", run_mod::HANDED),
        format!("6. 461 T99: {}", run_mod::UNSAID),
    ];
    assert_eq!(said(&r), want);
    // one whose hand-in is on a branch, its box open, is said by that
    r.owed.push(policy::on_main::Owed {
        key: "461".to_owned(),
        task: "T99".to_owned(),
        commit: "0123456789abcdef".to_owned(),
        at: policy::on_main::At::Staging,
        inside: None,
        rest: Vec::new(),
    });
    assert_eq!(
        said(&r)[3],
        "6. 461 T99: handed in: its done line's 0123456789 is on staging, not yet on develop"
    );
    // a run list standing says its own (`passed_over`), the priority none
    run(&clone, "462 T301");
    assert!(run_mod::priority_over(&ranked(&clone, "")).is_empty());
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Would catch: a task's box read from the archive where `tasks.md` holds it too, or a feature's task files read again for each task asked.
#[test]
fn a_ranking_reads_a_features_box_lines_once() {
    let (_dir, clone) = world("run-marks-once", "");
    let feature = clone.join("specs/461-landing-lane");
    let write = |file: &str, text: &str| std::fs::write(feature.join(file), text).unwrap();
    write("tasks.md", "- [ ] T90 open here\n");
    write("tasks-done.md", "- [x] T90 done once\n- [x] T91 done\n");
    let marks = || ["461 T90", "461 T91", "461 T92"].map(|n| mark(&clone, n));
    let want = [Mark::Open, Mark::Ticked, Mark::Absent];
    assert_eq!(marks(), want);
    {
        let _ranking = crate::builder_queue::memo::Scope::begin();
        assert_eq!(marks(), want);
        write("tasks.md", "- [x] T90 done now\n");
        assert_eq!(marks(), want);
    }
    assert_eq!(marks()[0], Mark::Ticked);
}
