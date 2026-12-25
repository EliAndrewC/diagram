// A refused brief of the runner's is said once: only when the same task has been refused past the bound, or at its first where no
// time clears the refusal. A builder started for the task begins the count again. Also what tells the watchdog that the runner
// hands out the list, or is making a brief now.

use l7r_lane::lane_wake::take_unread_split;
use serde_json::json;

use super::super::tests::{moves_named, run_list};
use super::super::{heads, held_back, next, DISPATCHED, REFUSED};
use super::{briefing, hands_out, overdue, standing, Standing, FREE_KNOB, STANDS, TOLD};
use crate::dispatch::stand::repo;
use crate::dispatch::PROGRAM;

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_refused_past_the_bound_is_said_once_owing_nothing() {
    let (_t, common) = repo("t16-past-bound");
    run_list(&common, &["497 T16"], "2026-12-19T19:00:00Z");
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let refused = |now: &str| {
        let cmd = "echo 'builder-tree: refused - its builder still lives'; exit 2";
        next(
            &common,
            &env,
            now,
            Some(("497 T16".to_owned(), cmd.to_owned())),
        )
    };
    // refused, and again inside ten minutes: its moves alone
    assert_eq!(refused("2026-12-19T19:46:00Z").len(), 1);
    assert_eq!(refused("2026-12-19T19:55:59Z").len(), 1);
    assert!(take_unread_split(&common).is_empty());
    // past them: said, as a line that owes nothing
    let made = refused("2026-12-19T19:56:00Z");
    assert_eq!(made.len(), 2, "{made:?}");
    assert_eq!(made[1][TOLD], true);
    let said = take_unread_split(&common);
    assert_eq!(said.len(), 1);
    assert!(said[0].1, "{said:?}");
    assert!(said[0].0.contains("497 T16 has started no builder in 10 minutes - refused: builder-tree: refused - its builder still lives"), "{said:?}");
    // once
    assert_eq!(refused("2026-12-19T20:30:00Z").len(), 1);
    assert!(take_unread_split(&common).is_empty());
    assert_eq!(moves_named(&common, REFUSED).len(), 4);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_bound_is_its_knob_s() {
    let (_t, common) = repo("t16-knob");
    run_list(&common, &["497 T16"], "2026-12-19T19:00:00Z");
    let env = |k: &str| match k {
        PROGRAM => Some("/no/such/claude".to_owned()),
        FREE_KNOB => Some("0".to_owned()),
        _ => None,
    };
    let pick = Some(("497 T16".to_owned(), "exit 3".to_owned()));
    assert_eq!(next(&common, &env, "2026-12-19T19:46:00Z", pick).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_s_refusals_are_counted_from_its_last_builder_under_the_standing_list() {
    let mv = |utc: &str, kind: &str, task: &str, run: &str, said: &str| json!({"utc": utc, "event": "move", "move": kind, "task": task, "run": run, "said": said});
    let mut lines = vec![
        mv("2026-12-19T19:00:00Z", REFUSED, "497 T16", "r", "old"),
        mv("2026-12-19T19:01:00Z", DISPATCHED, "497 T16", "r", ""),
        mv("2026-12-19T19:02:00Z", REFUSED, "497 T16", "another", "x"),
        mv("2026-12-19T19:03:00Z", REFUSED, "497 T9", "r", "y"),
        mv("2026-12-19T19:04:00Z", "run-ended", "497 T16", "r", "z"),
    ];
    let ours = |n: &str| n == "497 T16";
    assert_eq!(standing(&lines, "r", &ours), None);
    lines.push(mv("2026-12-19T19:10:00Z", REFUSED, "497 T16", "r", "first"));
    let mut told = mv("2026-12-19T19:20:00Z", REFUSED, "497 T16", "r", "second");
    told[TOLD] = json!(true);
    let since = l7r_base::iso::parse("2026-12-19T19:10:00Z").unwrap();
    let want = |said: &str, told: bool| Standing {
        since,
        said: said.to_owned(),
        told,
    };
    assert_eq!(standing(&lines, "r", &ours), Some(want("first", false)));
    lines.push(told);
    assert_eq!(standing(&lines, "r", &ours), Some(want("second", true)));
    // owed its line past the bound, unless it was said
    assert_eq!(overdue(Some(&want("a", false)), since + 599.0, 600.0), None);
    assert_eq!(
        overdue(Some(&want("a", false)), since + 660.0, 600.0),
        Some(11.0)
    );
    assert_eq!(overdue(Some(&want("a", true)), since + 660.0, 600.0), None);
    assert_eq!(overdue(None, since, 0.0), None);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_hands_out_only_with_its_knob_and_its_process() {
    let (t, common) = repo("t16-hands-out");
    t.real_locks();
    run_list(&common, &["497 T16"], "2026-12-19T19:00:00Z");
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let path = lane.join(l7r_lane_facts::runner::RUNNER_LOCK);
    let held = l7r_base::tool::flock_within(&path, 1.0).unwrap().unwrap();
    // the knob at the session's, its default
    assert_eq!(hands_out(&common), None);
    l7r_lane::tiers::set(
        t.path(),
        l7r_lane::tiers::RUN_DISPATCH,
        "runner",
        super::super::tests::BY,
    )
    .unwrap();
    assert_eq!(hands_out(&common).unwrap().tasks, ["497 T16"]);
    // the runner stopped
    assert!(l7r_base::tool::flock(&held, "-u"));
    assert_eq!(hands_out(&common), None);
    // no list standing: the ranking, under the list's stand-in, and that only while the runner lives
    l7r_lane::pool_hold::run::clear(&common).unwrap();
    assert_eq!(hands_out(&common), None);
    assert!(l7r_base::tool::flock(&held, "-n"));
    assert!(hands_out(&common).unwrap().stands_in());
    assert!(l7r_base::tool::flock(&held, "-u"));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_brief_under_way_is_a_fresh_lock_held() {
    let (t, common) = repo("t16-briefing");
    t.real_locks();
    let now = || {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        at.unwrap().as_secs_f64()
    };
    // no brief ever made
    assert!(!briefing(&common, now(), 600.0));
    let under = l7r_gate_task_base::run_held::briefing(&common, "497 T16", 7);
    assert!(briefing(&common, now(), 600.0));
    // one taken longer ago than the bound hangs
    assert!(!briefing(&common, now() + 601.0, 600.0));
    drop(under);
    assert!(!briefing(&common, now(), 600.0));
}

// A refusal no time clears is said at once and only once, and holds the task back past its minute until the heads move, so that
// the runner briefs the next task in its place.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_refusal_no_time_clears_is_said_at_once_and_passed_over_until_the_heads_move() {
    let (_t, common) = repo("t17-stands");
    let run = "2026-12-20T15:00:00Z";
    run_list(&common, &["494 T98"], run);
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let refused = |now: &str| {
        let cmd = "echo \"builder-brief: refused - T98's line names a new mechanism (x)\"; exit 2";
        let pick = Some(("494 T98".to_owned(), cmd.to_owned()));
        next(&common, &env, now, pick)
    };
    let made = refused("2026-12-20T15:36:43Z");
    assert_eq!(made.len(), 2, "{made:?}");
    assert_eq!(
        (&made[1][STANDS], &made[1][TOLD]),
        (&json!(true), &json!(true))
    );
    let said = take_unread_split(&common);
    assert_eq!(said.len(), 1);
    assert!(said[0].1, "{said:?}");
    assert!(said[0].0.contains("names a new mechanism (x); no time clears it, so it is passed over and the next tasks briefed: mend its task or queue line, or split it"), "{said:?}");
    // an hour on it is held back still, till the heads move
    let held = |heads: &str| {
        let lines = crate::log::read(&common);
        let hour = l7r_base::iso::parse("2026-12-20T16:36:43Z").unwrap();
        held_back(&lines, run, hour, 60.0, heads)
    };
    assert_eq!(held(&heads(&common)), ["494 T98"]);
    assert!(held("moved").is_empty());
    // tried then, and refused again: its move alone
    assert_eq!(refused("2026-12-20T16:40:00Z").len(), 1);
    assert!(take_unread_split(&common).is_empty());
}
