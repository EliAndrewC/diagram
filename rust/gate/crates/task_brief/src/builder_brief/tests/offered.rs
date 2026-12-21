// 477 T602, red first: at 2026-12-16 ~04:14Z `make builder-next` and the watchdog offered 477 T587 (place 134 of the run list) while
// `make builder-brief` refused it for 477 T600 (place 2): the offer passed T600 over as the lane's runner's and named T599, which the
// brief refuses as already built, while the brief's departure test ranked the ranking whole. The pick `make builder-next` names is
// the one the brief takes: a pick the brief refuses as built is passed over by both, and a run-list pick the runner takes is the
// session's departure from nothing (the runner's own brief still ranks it).

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, run, words, world};

const KEY: &str = "ff8983905809d86d";

// The world with feature 9002 given every builder: T05 first, its line naming a guard message key the record holds PASS, T06 after.
fn given(tag: &str) -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = world(tag);
    put(
        &root,
        "specs/9002-y/tasks.md",
        &format!("- [ ] T05 a refusal renders unreviewed: red on key {KEY}; bundle it\n- [ ] T06 more of it\n"),
    );
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    (dir, root)
}

fn first_brief(next: &str) -> Option<&str> {
    next.lines()
        .map(str::trim)
        .find(|l| l.starts_with("make builder-brief"))
}

#[test]
fn a_pick_the_brief_refuses_as_built_is_passed_over_by_the_offer_and_the_departure_test() {
    let (dir, root) = given("offered-built");
    let e = env(&dir);
    // unreviewed: T05 is the pick of both
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T05 F=9002 KIND=fix"),
        "{next}"
    );
    put(
        &root,
        "docs/records/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n"),
    );
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T06 F=9002 KIND=fix"),
        "{next}"
    );
    let said = format!("  passed over: 9002 T05 - make builder-brief refuses it as built already (9002 T05: its line names guard message key {KEY}, which docs/records/guard-messages.tsv records PASS); withdraw it (make task-withdraw F=9002 T=T05) or brief it on BUILT_OK\n");
    assert!(next.contains(&said), "{next}");
    // the brief of the offered pick departs from nothing
    let taken = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    drop(dir);
}

#[test]
fn a_run_list_pick_the_runner_takes_is_no_pick_a_session_s_brief_departs_from() {
    let (dir, root) = given("offered-runner");
    let common = common_of(&root);
    let names = l7r_lane::pool_hold::run::parse("9002 T05 9002 T06").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = l7r_lane::tiers::By {
        why: "477 T602's test",
        who: "test",
        utc: "2026-12-16T12:00:00Z",
    };
    l7r_lane::tiers::set(&root, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    // the runner gave T06 back; T05 is still its own
    put(
        &lane,
        l7r_base::names::LANE_LOG,
        &format!(
            "{}\n",
            serde_json::json!({"utc": "t", "event": "move", "move": l7r_queue::builder_queue::policy::run::RUNNER_REFUSED, "task": "9002 T06", "run": "t"})
        ),
    );
    let lock = lane.join(l7r_lane::lane_wake::RUNNER_LOCK);
    let held = l7r_base::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T06 F=9002 KIND=fix"),
        "{next}"
    );
    // the runner's own brief ranks its pick still: T06 departs from T05
    let mut e = env(&dir);
    e.lane_agent = true;
    let runner = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(runner.code, 2, "{}", runner.stderr);
    assert!(
        runner.stderr.contains("its pick is 9002 T05"),
        "{}",
        runner.stderr
    );
    // the session's brief of the offered pick departs from nothing
    e.lane_agent = false;
    let taken = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    assert!(l7r_base::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    drop(dir);
}

// 497 T04, red first: on 2026-12-19 the lane's runner passed 495 T29 over as built already (its line named a repair on `staging`)
// and `make builder-next` said nothing of it - a run-list pick the runner takes was said `the lane's runner takes it`, so the
// built pick was named as the runner's own. A pick the brief refuses as built is said so, with its two ways on, runner or no.
#[test]
fn a_run_list_pick_the_brief_refuses_as_built_is_said_so_not_as_the_runner_s() {
    let (dir, root) = given("offered-runner-built");
    let common = common_of(&root);
    put(
        &root,
        "specs/9002-y/tasks.md",
        &format!("- [ ] T05 a refusal renders unreviewed: red on key {KEY}; bundle it\n- [ ] T06 more of it\n- [ ] T07 the rest\n"),
    );
    let names = l7r_lane::pool_hold::run::parse("9002 T05 9002 T06 9002 T07").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = l7r_lane::tiers::By {
        why: "497 T04's test",
        who: "test",
        utc: "2026-12-21T12:00:00Z",
    };
    l7r_lane::tiers::set(&root, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    put(
        &root,
        "docs/records/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n"),
    );
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    // the runner gave T06 back, so it is the session's pick; T07 is the runner's
    put(
        &lane,
        l7r_base::names::LANE_LOG,
        &format!(
            "{}\n",
            serde_json::json!({"utc": "t", "event": "move", "move": l7r_queue::builder_queue::policy::run::RUNNER_REFUSED, "task": "9002 T06", "run": "t"})
        ),
    );
    let lock = lane.join(l7r_lane::lane_wake::RUNNER_LOCK);
    let held = l7r_base::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T06 F=9002 KIND=fix"),
        "{next}"
    );
    let built = "  passed over: 9002 T05 - make builder-brief refuses it as built already (9002 T05: its line names guard message key";
    assert!(next.contains(built), "{next}");
    assert!(
        next.contains("withdraw it (make task-withdraw F=9002 T=T05) or brief it on BUILT_OK"),
        "{next}"
    );
    assert!(
        !next.contains("9002 T05 - the lane's runner takes it"),
        "{next}"
    );
    // T07 is the runner's still
    assert!(
        next.contains("passed over: 9002 T07 - the lane's runner takes it"),
        "{next}"
    );
    assert!(l7r_base::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    drop(dir);
}
