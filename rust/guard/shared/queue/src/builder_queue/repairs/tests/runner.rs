// A REPAIR THE LANE'S RUNNER OWNS: at `lane-dispatch` `runner` an entry whose last `owed` line naming it is moved - its builder
// started, or due at its gate's end - is the runner's, passed over; once the runner gives it up (a line naming it written unmoved: its
// builder ended with nothing handed in) it is the session's again.

use super::super::*;
use super::{put, world};
use crate::builder_queue::{idle, Verdict};

const OWED_MOVED: &str = r#"{"utc": "2026-11-28T03:00:10Z", "event": "owed", "batch": "461-7", "repair": "r1", "line": "lane: owed r1", "moved": true, "deferred": true}"#;
const OWED_WOKE: &str = r#"{"utc": "2026-11-28T03:00:20Z", "event": "owed", "batch": "461-7", "repair": "r1", "line": "lane: r1's builder ended with nothing handed in"}"#;

fn runner(common: &std::path::Path, state: &str) {
    karo_os::testkit::knobs::write(
        &super::coordinator(common),
        &format!(r#"{{"lane-dispatch": {{"state": "{state}"}}}}"#),
    );
}

fn lane_with(common: &std::path::Path, extra: &[&str]) {
    let mut text = super::LANE.to_owned();
    for l in extra {
        text.push_str(l);
        text.push('\n');
    }
    put(&common.join("karo-lane/lane.jsonl"), &text);
}

fn ready(common: &std::path::Path) -> Vec<String> {
    offer(common, &[]).ready.into_iter().map(|r| r.id).collect()
}

#[test]
fn a_repair_whose_builder_the_runner_starts_is_never_offered_until_it_gives_it_up() {
    let (_dir, common) = world("runner-owned");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let o = offer(&common, &[]);
    assert!(!o.ready.iter().any(|r| r.id == "r1"));
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r1").unwrap();
    assert_eq!(
        why,
        "the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing"
    );
    // its builder ended with nothing handed in: the runner's line written unmoved - the session's again
    lane_with(&common, &[OWED_MOVED, OWED_WOKE]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
}

#[test]
fn at_the_session_s_dispatch_or_with_no_moved_line_the_repair_is_offered() {
    let (_dir, common) = world("runner-session");
    runner(&common, "session");
    lane_with(&common, &[OWED_MOVED]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
    // the runner's knob, but no owed line naming the repair moved
    runner(&common, "runner");
    lane_with(&common, &[]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
}

// A taking of main's conflict, filed outside the correctness tier's runner, is that runner's from the filing while it lives - its next
// step owes and starts it - and the session's where no such runner lives; its owed line, once written, rules as any other.
#[test]
fn a_taking_of_main_s_conflict_is_the_tier_runner_s_before_its_owed_line_while_it_lives() {
    let (_dir, common) = world("runner-take-main");
    runner(&common, "runner");
    let entries = std::fs::read_to_string(common.join("karo-lane/repairs.jsonl")).unwrap();
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!(
            "{entries}{}\n",
            r#"{"utc": "2026-12-04T13:06:29Z", "repair": "r213", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-0eb5", "why": "main", "units": ["a.rs (a line)"], "attempt": "git merge"}"#
        ),
    );
    let took = r#"{"utc": "2026-12-04T13:06:29Z", "event": "take-main", "main": "0eb5", "conflict": ["a.rs (a line)"], "repair": "r213"}"#;
    lane_with(&common, &[took]);
    // no tier runner lives: no step will come, so the session's
    assert_eq!(ready(&common), ["r1", "r2", "r3", "r213"]);
    assert!(runner_owned(&common).is_empty());
    let lock = std::fs::File::create(
        common
            .join("karo-lane")
            .join(karo_lane::lane_wake::CHECK_LOCK),
    )
    .unwrap();
    assert!(karo_os::tool::flock(&lock, "-x"));
    let o = offer(&common, &[]);
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r213").unwrap();
    assert_eq!(
        why,
        "the correctness tier's runner owns it (lane-dispatch=runner): it starts its builder at its next step, where its taking of main meets this conflict again - it wakes the session if that builder hands in nothing"
    );
    assert_eq!(runner_owned(&common), ["r213"]);
    // a taking's conflict line that names no repair (none filed yet) gives the runner nothing
    let unfiled = r#"{"utc": "2026-12-04T13:06:00Z", "event": "take-main", "main": "0eb4", "conflict": ["b.rs (a line)"], "repair": ""}"#;
    lane_with(&common, &[unfiled, took]);
    assert_eq!(runner_owned(&common), ["r213"]);
    // its builder started: moved, so the runner's
    let moved = r#"{"utc": "2026-12-04T13:12:05Z", "event": "owed", "id": "take-main-0eb5", "repair": "r213", "line": "lane: r213", "moved": true}"#;
    lane_with(&common, &[took, moved]);
    let o = offer(&common, &[]);
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r213").unwrap();
    assert_eq!(why, RUNNER_OWNS);
    // the runner gave it up (its brief refused, or its builder ended with nothing): the session's, though the tier runner lives
    let woke = r#"{"utc": "2026-12-04T13:20:00Z", "event": "owed", "id": "take-main-0eb5", "repair": "r213", "line": "lane: r213 not started"}"#;
    lane_with(&common, &[took, moved, woke]);
    assert_eq!(ready(&common), ["r1", "r2", "r3", "r213"]);
    // at the session's dispatch, none is the runner's
    runner(&common, "session");
    lane_with(&common, &[took]);
    assert!(runner_owned(&common).is_empty());
    drop(lock);
}

// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn the_runner_s_builders_trees_are_named_outside_the_count_until_it_gives_them_up() {
    // a tree held by a repair the runner owns is its builder's, outside the builder count; another tree, a free one, or
    // the same repair given back to the session (its line unmoved) is not
    let (_dir, common) = world("runner-held");
    let tree = |path: &str, tasks: &[&str]| Tree {
        tree: std::path::PathBuf::from(path),
        feature: "461".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    let trees = [
        tree("/b1", &["T13"]),
        tree("/b2", &["T14"]),
        tree("/b3", &[]),
    ];
    let named = |trees: &[Tree]| -> Vec<String> {
        runner_held(&common, trees)
            .iter()
            .map(|t| t.tree.display().to_string())
            .collect()
    };
    // the session's dispatch: no runner, nothing outside the count
    runner(&common, "session");
    lane_with(&common, &[OWED_MOVED]);
    assert!(named(&trees).is_empty());
    runner(&common, "runner");
    assert_eq!(named(&trees), ["/b1"]);
    // each with the repair its builder works, which the status line marks by its kind
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    let with: Vec<String> = runner_held_for(&read, &trees)
        .iter()
        .map(|(t, r)| format!("{} {}", t.tree.display(), r.id))
        .collect();
    assert_eq!(with, ["/b1 r1"]);
    lane_with(&common, &[OWED_MOVED, OWED_WOKE]);
    assert!(named(&trees).is_empty());
}

// A repair the runner is briefing is the runner's, its tree outside the count, before any `owed` line is moved - after one
// written unmoved too (a builder started again) - and named once where one is; once the brief is over, its line alone rules.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn a_repair_the_runner_is_briefing_is_outside_the_count_before_its_moved_line() {
    use karo_lane::lane_wake::briefing;
    let (_dir, common) = world("runner-briefing");
    runner(&common, "runner");
    lane_with(&common, &[]);
    let trees = [held("/b1", "461", &["T13"]), held("/b2", "461", &["T99"])];
    let outside = || runner_held(&common, &trees).len();
    assert_eq!(outside(), 0);
    let turn = briefing::path(&common, "r1");
    let lock = karo_os::tool::flock_within(&turn, 0.0).unwrap().unwrap();
    // the run list's turn of it, unmarked: its tree counts until its `run-dispatch` move
    assert_eq!(outside(), 0);
    std::fs::write(&turn, briefing::MARK).unwrap();
    assert_eq!(outside(), 1);
    assert_eq!(ready(&common), ["r2", "r3"]);
    lane_with(&common, &[OWED_MOVED, OWED_WOKE]);
    assert_eq!(outside(), 1);
    lane_with(&common, &[OWED_MOVED]);
    assert_eq!(runner_owned(&common), ["r1"]);
    // the session's dispatch: no runner briefs
    runner(&common, "session");
    assert_eq!(outside(), 0);
    runner(&common, "runner");
    lane_with(&common, &[]);
    assert!(karo_os::tool::flock(&lock, "-u"));
    assert_eq!(outside(), 0);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
}

// A repair the run list's builder works is outside the count from its `run-dispatch` move, with no moved `owed` line naming it, until
// that builder's `run-ended` - and it is not [`runner_owned`]'s, so the sweep's own brief and resume of it are refused nothing.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn a_repair_the_run_list_started_is_outside_the_count_until_its_builder_ends() {
    let (_dir, common) = world("runner-run-list");
    runner(&common, "runner");
    let trees = [held("/b1", "461", &["T13"]), held("/b2", "461", &["T99"])];
    let outside = || -> Vec<String> {
        runner_held(&common, &trees)
            .iter()
            .map(|t| t.tree.display().to_string())
            .collect()
    };
    let mv = |m: &str, task: &str, log: &str| {
        format!(
            r#"{{"utc": "2026-12-20T02:41:23Z", "event": "move", "move": "{m}", "task": "{task}", "agent_log": "{log}"}}"#
        )
    };
    let (sent, ended) = (
        mv("run-dispatch", "461 T13 (repair r1)", "/a/1.log"),
        mv("run-ended", "461 T13 (repair r1)", "/a/1.log"),
    );
    // a task's own dispatch names no repair: its builder is one of the count
    let own = mv("run-dispatch", "461 T99", "/a/2.log");
    lane_with(&common, &[&own]);
    assert!(outside().is_empty());
    // the filing path's line gave it to the run list, unmoved
    lane_with(&common, &[OWED_WOKE, &own, &sent]);
    assert_eq!(outside(), ["/b1"]);
    assert!(runner_owned(&common).is_empty());
    // its builder ended with its tree still held: the session's again, until the runner briefs it once more
    lane_with(&common, &[&sent, &ended]);
    assert!(outside().is_empty());
    let again = mv("run-dispatch", "461 T13 (repair r1)", "/a/3.log");
    lane_with(&common, &[&sent, &ended, &again]);
    assert_eq!(outside(), ["/b1"]);
    // only the last dispatch speaks, whatever end an earlier one never had
    let last = mv("run-ended", "461 T13 (repair r1)", "/a/3.log");
    lane_with(&common, &[&sent, &again, &last]);
    assert!(outside().is_empty());
}

// The parses of the file named `name` on this thread since the last clear (`lane_log::PARSED`).
fn parsed(name: &str) -> usize {
    karo_lane::lane_log::PARSED.with_borrow(|p| {
        p.iter()
            .filter(|f| f.file_name().is_some_and(|n| n == name))
            .count()
    })
}

#[test]
fn a_stop_s_runner_held_and_lane_rule_parse_each_log_once() {
    // the runners' count and the lane rule each need the lane's log, the pool's log and the repairs; over one reading each file is
    // parsed once
    let (_dir, common) = world("runner-reads");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let trees = [Tree {
        tree: std::path::PathBuf::from("/b1"),
        feature: "461".to_owned(),
        tasks: vec!["T13".to_owned()],
        since: String::new(),
    }];
    karo_lane::lane_log::PARSED.with_borrow_mut(Vec::clear);
    // one reading: the count of the runners' trees, the idle rule's, then the lane rule's logs and waiting hand-ins
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    assert_eq!(runner_held_in(&r, &trees).len(), 1);
    assert_eq!(runner_held_in(&r, &trees).len(), 1);
    let _ = (r.lane().len(), r.waiting().len());
    let counts = (
        parsed("lane.jsonl"),
        parsed(karo_text::names::POOL_LOG.rsplit('/').next().unwrap()),
        parsed("repairs.jsonl"),
    );
    assert_eq!(counts, (1, 1, 1));
}

#[test]
fn a_stop_s_runners_and_ranking_build_the_open_repairs_once() {
    // the runners' count (runners_open) and the ranking's offer (offer_in) both need the lane's open repairs, whose git reads are among the
    // slowest of the reading: built once for the two
    let (_dir, clone, common) = super::coordinator_with_task("runner-offer");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let trees = karo_text::builder_pool::read(&common);
    karo_lane::lane_log::PARSED.with_borrow_mut(Vec::clear);
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    assert!(runner_held_in(&r, &trees).is_empty());
    let ranking = crate::builder_queue::policy::ranked_in(&clone, "", &r);
    assert_eq!(parsed("repairs.jsonl"), 1);
    // the ranking's offer is unchanged by the sharing: r1 the runner's, the rest ready
    let (_, why) = ranking
        .offered
        .passed
        .iter()
        .find(|(o, _)| o.id == "r1")
        .unwrap();
    assert_eq!(why, RUNNER_OWNS);
    assert!(ranking.offered.ready.iter().any(|o| o.id == "r2"));
}

#[test]
fn a_stop_s_offers_and_runners_count_read_the_runner_s_repairs_once() {
    // the runners' count, the ranking's offer and the handout's owed repairs all ask which repairs the runner owns, read once over the lane's
    // log
    let (_dir, clone, common) = super::coordinator_with_task("runner-owned-once");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let trees = karo_text::builder_pool::read(&common);
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    super::super::runner::OWNED_READS.set(0);
    assert!(runner_held_in(&r, &trees).is_empty());
    let ranking = crate::builder_queue::policy::ranked_in(&clone, "", &r);
    let owed: Vec<String> = crate::handout::owed_in(&r, &trees)
        .into_iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(crate::handout::owed_in(&r, &trees).len(), owed.len());
    assert_eq!(super::super::runner::OWNED_READS.get(), 1);
    // the answers are unchanged by the sharing: r1 the runner's, passed over by the ranking and owed by the handout
    let (_, why) = ranking
        .offered
        .passed
        .iter()
        .find(|(o, _)| o.id == "r1")
        .unwrap();
    assert_eq!(why, RUNNER_OWNS);
    assert!(owed.contains(&"r1".to_owned()), "{owed:?}");
}

// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn pool_idle_counts_no_tree_the_runner_s_builder_holds() {
    // at a count of 1 the one tree held is the runner's fix-up builder's, outside the count - a free tree is still idle
    let (_dir, clone, common) = super::coordinator_with_task("runner-idle");
    let b2 = common.parent().unwrap().join(".worktrees/b2");
    std::fs::create_dir_all(&b2).unwrap();
    let mut trees = karo_text::builder_pool::read_all(&common);
    trees.push(karo_text::builder_pool::Tree {
        tree: b2,
        feature: "461".to_owned(),
        tasks: vec!["T13".to_owned()],
        since: "2026-12-05T12:00:00Z".to_owned(),
    });
    karo_text::builder_pool::write(&common, &trees).unwrap();
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    assert!(matches!(idle(&clone, 1), Verdict::Idle(_)));
    // the session's dispatch: the tree counts, the pool is at its count - only the owed repairs r2 and r3 (T16) are named
    runner(&common, "session");
    let Verdict::Idle(i) = idle(&clone, 1) else {
        panic!("{:?}", idle(&clone, 1))
    };
    assert!(i.pick.repair, "{i:?}");
    assert_eq!(i.next, ["461 T16"]);
}

// The pool makes a tree for each fix beyond the builders' own, or a repair at work would leave a builder's place empty with no tree
// free. With no tree free, a fix's tree outside the count is room for a new one, so the walk names its pick; the same tree counted (the
// session's dispatch) or no tree held leaves it quiet.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn with_no_tree_free_a_fix_s_tree_outside_the_count_is_room_for_a_new_one() {
    let (_dir, clone, common) = super::coordinator_with_task("runner-fix-room");
    crate::builder_queue::light::record(&common, 0);
    let b2 = common.parent().unwrap().join(".worktrees/b2");
    std::fs::create_dir_all(&b2).unwrap();
    // no tree free, none held: quiet
    super::registry(&common, &[]);
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    assert_eq!(idle(&clone, 1), Verdict::Quiet);
    // b2 holds r1's task for the runner's builder: outside the count, so a tree beyond it is room
    let mut trees = karo_text::builder_pool::read_all(&common);
    trees.push(held(&b2.to_string_lossy(), "461", &["T13"]));
    karo_text::builder_pool::write(&common, &trees).unwrap();
    let Verdict::Idle(i) = idle(&clone, 1) else {
        panic!("{:?}", idle(&clone, 1))
    };
    assert_eq!(i.tree, std::path::PathBuf::new(), "{i:?}");
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    let pool = karo_text::builder_pool::read(&common);
    assert!(crate::builder_queue::fix_room(&read, &pool, 1));
    // a tree for the builders and one for the fix already stand: no more room
    assert!(!crate::builder_queue::fix_room(&read, &pool, 0));
    // the session's dispatch, no brief naming r1: b2 is no fix's tree but an ordinary builder's, the pool at its count
    runner(&common, "session");
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    assert!(!crate::builder_queue::fix_room(&read, &pool, 1));
    assert_eq!(idle(&clone, 1), Verdict::Quiet);
    // the same dispatch, r1 briefed by hand into b2: a fix's tree, so a tree beyond it is room again
    let brief = format!(
        r#"{{"utc": "2026-12-21T05:50:00Z", "event": "brief", "tree": "{}", "detail": "461 T13", "kind": "fix", "repair": "r1", "hand": true}}"#,
        b2.display()
    );
    put(
        &common.join("builder-pool.log"),
        &format!("{}{brief}\n", super::DONES),
    );
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    assert!(crate::builder_queue::fix_room(&read, &pool, 1));
    assert!(matches!(idle(&clone, 1), Verdict::Idle(_)));
}

// Catches a raised count filled only as a builder hands in: with every tree held and fewer trees than the count, the walk said nothing.
// Asserts MEASURED_MAX_BUILDERS.filled_to_count.
#[test]
fn with_fewer_trees_than_the_count_there_is_room_for_a_new_one() {
    let (_dir, clone, common) = super::coordinator_with_task("pool-short-of-count");
    crate::builder_queue::light::record(&common, 0);
    let b2 = common.parent().unwrap().join(".worktrees/b2");
    std::fs::create_dir_all(&b2).unwrap();
    runner(&common, "session");
    lane_with(&common, &[OWED_MOVED]);
    super::registry(&common, &[]);
    let mut trees = karo_text::builder_pool::read_all(&common);
    trees.push(held(&b2.to_string_lossy(), "461", &["T13"]));
    karo_text::builder_pool::write(&common, &trees).unwrap();
    let read = karo_lane::lane_wake::Reading::new(common.clone());
    let pool = karo_text::builder_pool::read(&common);
    let room = |n| crate::builder_queue::fix_room(&read, &pool, n);
    assert_eq!((room(1), room(2)), (false, true));
    assert_eq!(crate::builder_queue::at_work(&read, &pool), 1);
    assert_eq!(idle(&clone, 1), Verdict::Quiet);
    assert!(matches!(idle(&clone, 2), Verdict::Idle(_)));
    // a clone whose pool never made a tree offers none
    assert!(!crate::builder_queue::fix_room(&read, &[], 2));
}

#[test]
fn a_lint_only_early_fix_up_is_the_runner_s_while_its_head_start_runs_and_pool_idle_names_no_session_brief(
) {
    // at lane-dispatch=runner an early fix-up's `fixup` line comes minutes before any `owed` line names it, the lint head start running
    // between; were it named the session's pick meanwhile, the session would brief it beside the runner
    let (_dir, clone, common) = super::coordinator_with_task("runner-head-start");
    runner(&common, "runner");
    // the lane's runner lives through its head start
    let lock = std::fs::File::create(
        common
            .join("karo-lane")
            .join(karo_lane_facts::runner::RUNNER_LOCK),
    )
    .unwrap();
    assert!(karo_os::tool::flock(&lock, "-x"));
    let fixup = r#"{"utc": "2026-12-05T23:48:34Z", "event": "fixup", "batch": "461-7", "n": 1, "repair": "r1", "base": "b", "ref": "refs/karo/batch/461-7"}"#;
    lane_with(&common, &[fixup]);
    let o = offer(&common, &[]);
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r1").unwrap();
    assert_eq!(why, RUNNER_OWNS);
    let Verdict::Idle(pick) = idle(&clone, 3) else {
        panic!("a free tree and READY work: idle")
    };
    assert!(!pick.tasks.contains("repair r1"), "{}", pick.tasks);
    assert!(!pick.command.contains("REPAIR=r1"), "{}", pick.command);
    lane_with(&common, &[fixup, fixup]);
    assert_eq!(runner_owned(&common), ["r1"]);
    // its head start ended with no owed line yet: nothing marks it the runner's any longer
    let linted = r#"{"utc": "2026-12-05T23:56:30Z", "event": "linted", "batch": "461-7", "repair": "r1", "commit": "c"}"#;
    lane_with(&common, &[fixup, linted]);
    assert!(runner_owned(&common).is_empty());
    // its owed line, moved: the runner's by its owed line, named once
    lane_with(&common, &[fixup, linted, OWED_MOVED]);
    assert_eq!(runner_owned(&common), ["r1"]);
    lane_with(&common, &[fixup, OWED_MOVED]);
    assert_eq!(runner_owned(&common), ["r1"]);
    // a fix-up line naming no repair gives the runner nothing; at the session's dispatch none is the runner's
    let bare =
        r#"{"utc": "2026-12-05T23:48:00Z", "event": "fixup", "batch": "461-6", "repair": ""}"#;
    lane_with(&common, &[bare]);
    assert!(runner_owned(&common).is_empty());
    runner(&common, "session");
    lane_with(&common, &[fixup]);
    assert!(runner_owned(&common).is_empty());
    drop(lock);
}

// A fix-up's `fixup` line makes it the runner's only while the lane's runner lives (its lock, `karo_lane_facts::runner::RUNNER_LOCK`) and until an
// UNBUILT `owed` line of its batch (`stuck::reowe`, which names no repair). A runner dead or stopped with `NOW=1` mid head start
// writes no `linted` or `owed` line naming it, and nothing else gives the repair back.
#[test]
fn a_fix_up_s_head_start_is_the_runner_s_only_while_it_lives_and_until_its_batch_is_owed_unbuilt() {
    let (_dir, common) = world("runner-fixup-dead");
    runner(&common, "runner");
    let fixup = r#"{"utc": "2026-12-05T23:48:34Z", "event": "fixup", "batch": "461-7", "n": 1, "repair": "r1", "base": "b", "ref": "refs/karo/batch/461-7"}"#;
    lane_with(&common, &[fixup]);
    // no lane runner lives: no `linted` or `owed` line will come, so the session's
    assert!(runner_owned(&common).is_empty());
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
    let lock = std::fs::File::create(
        common
            .join("karo-lane")
            .join(karo_lane_facts::runner::RUNNER_LOCK),
    )
    .unwrap();
    assert!(karo_os::tool::flock(&lock, "-x"));
    assert_eq!(runner_owned(&common), ["r1"]);
    // the batch's fix-up owed unbuilt past the ceiling: the session's to brief, the runner alive
    let unbuilt = r#"{"utc": "2026-12-06T00:33:40Z", "event": "owed", "batch": "461-7", "why": "fixup-unbuilt", "at": 1.0, "line": "lane: batch 461-7's fix-up r1 is owed 45 minutes"}"#;
    lane_with(&common, &[fixup, unbuilt]);
    assert!(runner_owned(&common).is_empty());
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
    // another batch's unbuilt line, or one before the `fixup` line, gives nothing back
    let other = unbuilt.replace("\"batch\": \"461-7\"", "\"batch\": \"461-6\"");
    lane_with(&common, &[fixup, &other]);
    assert_eq!(runner_owned(&common), ["r1"]);
    lane_with(&common, &[unbuilt, fixup]);
    assert_eq!(runner_owned(&common), ["r1"]);
    drop(lock);
}

// A repair the runner owns is owed a tree while no held tree carries its tasks, and owed none once one does (its brief took that tree).
#[test]
fn a_runner_owned_repair_is_owed_a_tree_until_a_tree_holds_its_tasks() {
    let (_dir, common) = world("runner-owed-tree");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let owed = |held: &[karo_text::builder_pool::Tree]| -> Vec<String> {
        crate::handout::owed(&common, held)
            .into_iter()
            .map(|r| r.id)
            .collect()
    };
    assert_eq!(owed(&[]), ["r2", "r3", "r1"]);
    let r1 = offer(&common, &[])
        .passed
        .into_iter()
        .find(|(r, _)| r.id == "r1")
        .unwrap()
        .0;
    let tree = |feature: &str| karo_text::builder_pool::Tree {
        tree: "/karo/.worktrees/b1".into(),
        feature: feature.to_owned(),
        tasks: r1.tasks.clone(),
        since: "2026-11-28T03:00:30Z".to_owned(),
    };
    // another feature's tree with the same task ids holds none of r1's
    assert_eq!(owed(&[tree("999")]), ["r2", "r3", "r1"]);
    assert_eq!(owed(&[tree(&r1.key)]), ["r2", "r3"]);
}

// A tree of `feature` at `path` held by `tasks`.
fn held(path: &str, feature: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: std::path::PathBuf::from(path),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

// The runners' count asks only the entries a held tree could hold - the runner's own, of a held tree's feature (or
// `main`, every open repair's key being one of the two) - not every entry of the ledger, since each costs git reads, which are slow on a
// loaded machine; a later count over a feature not yet asked reads them again.
#[test]
fn the_runners_count_asks_only_the_entries_a_held_tree_could_hold() {
    let (_dir, common) = world("runner-narrow");
    runner(&common, "runner");
    let other = r#"{"utc": "2026-11-28T03:00:11Z", "event": "owed", "batch": "461-9", "repair": "r3", "line": "lane: owed r3", "moved": true}"#;
    lane_with(&common, &[OWED_MOVED, other]);
    // r3 the runner's too, but of 999 as filed here
    let entries = std::fs::read_to_string(common.join("karo-lane/repairs.jsonl")).unwrap();
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &entries.replace(
            r#""repair": "r3", "feature": "461-landing-lane""#,
            r#""repair": "r3", "feature": "999-other""#,
        ),
    );
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    let named = |trees: &[Tree]| -> Vec<String> {
        runner_held_in(&r, trees)
            .iter()
            .map(|t| t.tree.display().to_string())
            .collect()
    };
    super::super::OPENED.set(0);
    let first = [held("/b1", "461", &["T13"]), held("/b2", "", &[])];
    assert_eq!(named(&first), ["/b1"]);
    assert_eq!(super::super::OPENED.get(), 1, "r1 alone asked");
    // the same features again: the count kept
    assert_eq!(named(&first), ["/b1"]);
    assert_eq!(super::super::OPENED.get(), 1);
    // a feature the first count did not ask: read for it, the answer the whole ledger's
    let both = [held("/b1", "461", &["T13"]), held("/b3", "999", &["T16"])];
    assert_eq!(named(&both), ["/b1", "/b3"]);
    assert_eq!(super::super::OPENED.get(), 3);
}

// Where no tree is free the idle rule is quiet before it counts the runners' trees, so no repair is read: that count is the slowest part
// of the reading, and the verdict does not need it.
#[test]
fn with_no_tree_free_the_idle_rule_reads_no_repair() {
    // no light builder's place either: at the default count the walk reads on for one
    let (_dir, clone, common) = super::coordinator_with_task("runner-none-free");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    super::registry(&common, &[]);
    crate::builder_queue::light::record(&common, 0);
    let r = karo_lane::lane_wake::Reading::new(common.clone());
    super::super::OPENED.set(0);
    super::super::runner::OWNED_READS.set(0);
    // asked through idle_past_in, as the other tests ask it: a generic instantiated here alone would leave lines uncovered
    let verdict = crate::builder_queue::idle_past_in(&clone, 3, "", &r);
    assert_eq!(verdict, Verdict::Quiet);
    let reads = (
        super::super::OPENED.get(),
        super::super::runner::OWNED_READS.get(),
    );
    assert_eq!(reads, (0, 0));
}

// A repair briefed by hand - at the session's dispatch, or past the runner's on `REPAIR_HAND_OK` - stands outside the count in the tree
// its brief holds, as the runner's own does; a later brief naming no repair, or the tree taken again, counts it, and another tree
// holding the repair's task under a plain brief is never passed over for it.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn a_repair_briefed_by_hand_is_outside_the_count_in_the_tree_its_brief_holds() {
    let (_dir, common) = world("runner-hand");
    let trees = [
        held("/b1", "461", &["T13"]),
        held("/b2", "461", &["T14"]),
        held("/b3", "461", &["T17"]),
    ];
    let outside = || -> Vec<String> {
        runner_held(&common, &trees)
            .iter()
            .map(|t| t.tree.display().to_string())
            .collect()
    };
    let pool = |extra: &[&str]| {
        let mut text = super::DONES.to_owned();
        for l in extra {
            text.push_str(l);
            text.push('\n');
        }
        put(&common.join("builder-pool.log"), &text);
    };
    let brief = |tree: &str, detail: &str, repair: &str| {
        let named = if repair.is_empty() {
            String::new()
        } else {
            format!(r#", "repair": "{repair}""#)
        };
        format!(
            r#"{{"utc": "2026-12-21T03:56:11Z", "event": "brief", "tree": "{tree}", "detail": "{detail}", "kind": "fix"{named}, "hand": true}}"#
        )
    };
    let take = |tree: &str| {
        format!(
            r#"{{"utc": "2026-12-21T04:00:00Z", "event": "take", "tree": "{tree}", "detail": "461 T13"}}"#
        )
    };
    // the session's dispatch, no runner: a plain brief counts
    runner(&common, "session");
    lane_with(&common, &[]);
    pool(&[&brief("/b2", "461 T14", "")]);
    assert!(outside().is_empty());
    // r1 briefed by hand into b1: outside; b2's plain brief of r2's task still counts
    pool(&[&brief("/b1", "461 T13", "r1"), &brief("/b2", "461 T14", "")]);
    assert_eq!(outside(), ["/b1"]);
    // past the runner's ownership too (REPAIR_HAND_OK, its builder gone): the hand brief's tree is outside
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED, OWED_WOKE]);
    assert_eq!(outside(), ["/b1"]);
    // the same tree briefed again for no repair, or taken again: counted
    pool(&[&brief("/b1", "461 T13", "r1"), &brief("/b1", "461 T13", "")]);
    assert!(outside().is_empty());
    pool(&[&brief("/b1", "461 T13", "r1"), &take("/b1")]);
    assert!(outside().is_empty());
    // a brief naming a repair no longer open (r4: never ejected) leaves its tree counted
    pool(&[&brief("/b3", "461 T17", "r4")]);
    assert!(outside().is_empty());
}
