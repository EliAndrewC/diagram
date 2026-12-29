// The pick `make builder-next` names is the one the brief takes, or the offer would name work the brief refuses: a pick the brief
// refuses as built is passed over by both, and a session's brief does not depart from a run-list pick that the runner takes (the
// runner's own brief still ranks it).

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::{common_of, env, run, words, world};

const KEY: &str = "ff8983905809d86d";

// The world with feature 9002 given every builder: T05 first, its line naming a guard message key the record holds PASS, T06 after.
fn given(tag: &str) -> (crate::told::Told, std::path::PathBuf) {
    let (dir, root) = world(tag);
    task_files(&root.join("specs/open/features/9002-y"), &format!("- [ ] T05 a refusal renders unreviewed: red on key {KEY}; bundle it\n- [ ] T06 more of it\n"));
    karo_gate_task_tree::world::filed_on_develop(&root);
    put(
        &common_of(&root),
        "pool-features.txt",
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
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T05 F=9002 KIND=fix"),
        "{next}"
    );
    put(
        &root,
        ".tooling/logs/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n"),
    );
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T06 F=9002 KIND=fix"),
        "{next}"
    );
    let said = format!("  passed over: 9002 T05 - make builder-brief refuses it as built already (9002 T05: its line names guard message key {KEY}, which .tooling/logs/guard-messages.tsv records PASS); withdraw it (make task-withdraw F=9002 T=T05) or brief it on BUILT_OK\n");
    assert!(next.contains(&said), "{next}");
    // the brief of the offered pick departs from nothing
    let taken = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    drop(dir);
}

#[test]
fn a_run_list_pick_the_runner_takes_is_no_pick_a_session_s_brief_departs_from() {
    let (dir, root) = given("offered-runner");
    dir.real_locks();
    let common = common_of(&root);
    let names = karo_lane::pool_hold::run::parse("9002 T05 9002 T06").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = karo_lane::tiers::By {
        why: "477 T602's test",
        who: "test",
        utc: "2026-12-16T12:00:00Z",
    };
    karo_lane::tiers::set(&root, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    // the runner gave T06 back; T05 is still its own
    put(
        &lane,
        karo_text::names::LANE_LOG,
        &format!(
            "{}\n",
            serde_json::json!({"utc": "t", "event": "move", "move": karo_queue::builder_queue::policy::run::RUNNER_REFUSED, "task": "9002 T06", "run": "t"})
        ),
    );
    let lock = lane.join(karo_lane::lane_wake::CHECK_LOCK);
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
    assert_eq!(
        first_brief(&next),
        Some("make builder-brief T=T06 F=9002 KIND=fix"),
        "{next}"
    );
    // the session's brief of the offered pick departs from nothing
    let e = env(&dir);
    let taken = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    assert!(karo_os::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    drop(dir);
}

// Catches the runner's own brief ranked a second time, which read every closed feature's tasks again before its tree was taken.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn a_brief_by_hand_past_the_pick_is_refused_and_the_runner_s_own_is_not_ranked_again() {
    let (dir, root) = given("offered-own");
    let names = karo_lane::pool_hold::run::parse("9002 T05 9002 T06").unwrap();
    karo_lane::pool_hold::run::set(&common_of(&root), &names, ("a set", "t"), (false, 2, 10))
        .unwrap();
    let mut e = env(&dir);
    let by_hand = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(by_hand.code, 2, "{}", by_hand.stderr);
    assert!(by_hand.stderr.contains("its pick is 9002 T05"));
    e.lane_agent = true;
    let runner = run(&words(&["T06", "9002", "fix"]), &root, &e, "");
    assert_eq!(runner.code, 0, "{}", runner.stderr);
}

// Catches a built run-list pick said to be the lane runner's to take, when the runner passes it over as built and nobody works it.
// A pick the brief refuses as built is said so, with its two ways on, runner or no.
#[test]
fn a_run_list_pick_the_brief_refuses_as_built_is_said_so_not_as_the_runner_s() {
    let (dir, root) = given("offered-runner-built");
    dir.real_locks();
    let common = common_of(&root);
    task_files(&root.join("specs/open/features/9002-y"), &format!("- [ ] T05 a refusal renders unreviewed: red on key {KEY}; bundle it\n- [ ] T06 more of it\n- [ ] T07 the rest\n"));
    karo_gate_task_tree::world::filed_on_develop(&root);
    let names = karo_lane::pool_hold::run::parse("9002 T05 9002 T06 9002 T07").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = karo_lane::tiers::By {
        why: "497 T04's test",
        who: "test",
        utc: "2026-12-21T12:00:00Z",
    };
    karo_lane::tiers::set(&root, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    put(
        &root,
        ".tooling/logs/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n"),
    );
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    // the runner gave T06 back, so it is the session's pick; T07 is the runner's
    put(
        &lane,
        karo_text::names::LANE_LOG,
        &format!(
            "{}\n",
            serde_json::json!({"utc": "t", "event": "move", "move": karo_queue::builder_queue::policy::run::RUNNER_REFUSED, "task": "9002 T06", "run": "t"})
        ),
    );
    let lock = lane.join(karo_lane::lane_wake::CHECK_LOCK);
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let next = crate::builder_queue::run("builder-next", &[], &root, 3).stdout;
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
    assert!(karo_os::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    drop(dir);
}
