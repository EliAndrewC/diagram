// `make builder-next`'s lines past the pick: the lane's runners' builders said outside the count (468 T219), and (477 T240) the
// `SCHED_OK` set-asides kept over an hour, whatever its pick, so one outliving its reason is seen before its bound (477 T193, T197
// and T206 sat passed over ~12 hours, unnamed while other picks were named) - only those the ranking still sets aside (477 T247).

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, queued, run, words};
use crate::builder_tree;

// The epoch seconds now, as a pass's `utc` is read.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds"
)]
fn now() -> u64 {
    l7r_base::iso::now() as u64
}

// The queue with T02 on its own path, clear of T01 in flight, so the ranking offers it.
const FREE_T02: &str = "# the order\nT01 fix crates=rust/guard files=-\nT02 fix files=docs/c.md\nT03 fix files=docs/a.md waits=T05\nT05 measurement measures=2 files=- waits=GM\nT08 fix files=docs/b.md\n";

// The state a `SCHED_OK` keeps for 9001 T02, the fixture's READY entry: its handout command (no hand-in, no repair named).
fn t02_state(root: &std::path::Path) -> String {
    put(root, "specs/9001-x/queue.txt", FREE_T02);
    let r = l7r_queue::builder_queue::policy::ranked(root, "9001");
    let w = r.work.iter().find(|w| w.work.tasks == ["T02"]).unwrap();
    w.work.command.clone()
}

// `name` kept by a `SCHED_OK` at `state` under `common`, its line `line`, at `utc`.
fn pass(common: &std::path::Path, name: &str, state: &str, line: &str, utc: &str) {
    l7r_queue::sched_pass::record(common, &[(name.to_owned(), state.to_owned())], line, utc)
        .unwrap();
}

// RED FIRST (477 T240): a pass kept two hours is listed with its age, its line and the command that ends it; one kept a minute is not.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_the_set_asides_kept_over_an_hour() {
    let (_dir, root, _e, _tree) = queued("queue-next-stale");
    let common = common_of(&root);
    let two = l7r_base::iso::utc(now() - 7200);
    let fresh = l7r_base::iso::utc(now() - 60);
    pass(
        &common,
        "9001 T02",
        &t02_state(&root),
        "T02 waits on b9",
        &two,
    );
    pass(&common, "9001 T06", "s", "T06 waits", &fresh);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    let want = format!("builder-next: set aside by a SCHED_OK over an hour, 9001 T02 since {two} (2 h) - T02 waits on b9; make pool-hold CLEAR=1 TASKS=\"9001 T02\" ends it, or it lapses at its bound\n");
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("9001 T06"), "{said}");
}

// RED FIRST (477 T247, the tier review of lane-355's finding f419): a pass kept two hours whose pick's state has changed since
// stands no more - the ranking offers the pick - so it is not listed as set aside beside it; nor is one over work not offered.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_no_set_aside_whose_pick_has_changed() {
    let (_dir, root, _e, _tree) = queued("queue-next-changed");
    let common = common_of(&root);
    let two = l7r_base::iso::utc(now() - 7200);
    put(&root, "specs/9001-x/queue.txt", FREE_T02);
    pass(&common, "9001 T02", "an older command", "waits on b9", &two);
    pass(&common, "9001 T05", "s", "waits on b9", &two);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    assert!(
        !said.contains("set aside by a SCHED_OK over an hour"),
        "{said}"
    );
    assert!(said.contains("T02"), "{said}");
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn the_lane_s_runners_builders_are_said_outside_the_count() {
    // 468 T219: a tree the runner's fix-up builder holds is no place of the count's, said apart
    let (_dir, root, e, _tree) = queued("queue-next-runner");
    l7r_lane::tiers::set(
        &root,
        l7r_lane::tiers::LANE_DISPATCH,
        "runner",
        l7r_lane::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
    put(&common_of(&root), "l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common_of(&root), "l7r-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true}\n");
    let took = builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    let name = took.stdout.trim().rsplit('/').next().unwrap().to_owned();
    assert!(said.contains(&format!("builder-next: 1 of 1 builders in flight (L7R_BUILDERS) (+1 repairs and fix-ups, outside the count: {name} repair r1), 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1")), "{said}");
    // 497 T09: such a tree that is a light one is said once, among the light
    let common = common_of(&root);
    let mut trees = l7r_base::builder_pool::read_all(&common);
    for t in trees.iter_mut().filter(|t| t.tasks == ["T07"]) {
        t.tree = root.join("light1");
    }
    let (_, line) = crate::builder_queue::in_flight(&common, &trees, 1);
    assert!(line.contains("(+1 light, by their own count)"), "{line}");
    assert!(!line.contains("repairs and fix-ups"), "{line}");
}

// 477 T247's other reading (lane-357's coverage red, repair r417): a lane repair a `SCHED_OK` set aside two hours ago, its entry
// reading the same, is passed over by the repairs' offer rather than the ranking - and still listed as set aside.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_a_repair_set_aside_over_an_hour() {
    let (_dir, root, _e, _tree) = queued("queue-next-repair-aside");
    let common = common_of(&root);
    put(&common, "l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common, "l7r-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n");
    let offer = l7r_queue::builder_queue::repairs::offer(&common, &[]);
    let r1 = offer
        .ready
        .iter()
        .chain(offer.passed.iter().map(|(r, _)| r))
        .find(|r| r.id == "r1")
        .unwrap();
    let two = l7r_base::iso::utc(now() - 7200);
    pass(&common, "r1", &r1.state(), "r1 waits on b9", &two);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    let want = format!("builder-next: set aside by a SCHED_OK over an hour, r1 since {two} (2 h) - r1 waits on b9; make pool-hold CLEAR=1 TASKS=\"r1\" ends it, or it lapses at its bound\n");
    assert!(said.contains(&want), "{said}");
}

// 477 T344: a run list standing is said by `make builder-next` with what is left of it, the pick its first left; done (every
// listed task ticked), it is said done and nothing is picked.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn builder_next_says_the_run_list_left_and_done() {
    let (_dir, root, _e, _tree) = queued("queue-next-run");
    let common = common_of(&root);
    put(&root, "specs/9001-x/queue.txt", FREE_T02);
    let names = l7r_lane::pool_hold::run::parse("9001 T02").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, "", 4).stdout;
    assert!(
        said.contains(
            "builder-next: the run list stands, 1 of 1 left: 9001 T02 (make pool-run lists it"
        ),
        "{said}"
    );
    assert!(said.contains("T=T02 F=9001"), "{said}");
    let names = l7r_lane::pool_hold::run::parse("9001 T08").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, "", 4).stdout;
    assert!(
        said.contains("builder-next: the run list is done (9001 T08): nothing else is handed out"),
        "{said}"
    );
    assert!(said.contains("builder-next: no pick"), "{said}");
}

// 477 T419: at `run-dispatch=runner`, while the lane's runner lives, `make builder-next` names no run-list pick that runner briefs
// itself - it says it passed over, and names it again once no runner lives.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn builder_next_passes_over_the_run_list_s_pick_the_lane_s_runner_takes() {
    let (told, root, _e, _tree) = queued("queue-next-runner");
    told.real_locks();
    let common = common_of(&root);
    put(&root, "specs/9001-x/queue.txt", FREE_T02);
    let names = l7r_lane::pool_hold::run::parse("9001 T02").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = l7r_lane::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    l7r_lane::tiers::set(&root, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lock = lane.join(l7r_lane::lane_wake::RUNNER_LOCK);
    let held = l7r_base::tool::flock_within(&lock, 1.0).unwrap();
    let held = held.unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, "", 4).stdout;
    let wanted = format!(
        "  passed over: 9001 T02 - {}",
        l7r_queue::builder_queue::policy::run::RUNNER_TAKES
    );
    assert!(
        said.contains(&wanted) && !said.contains("T=T02 F=9001"),
        "{said}"
    );
    assert!(l7r_base::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    let said = run("builder-next", &words(&["9001"]), &root, "", 4).stdout;
    assert!(
        said.contains("T=T02 F=9001") && !said.contains(&wanted),
        "{said}"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_tree_held_idle_is_said_outside_the_count() {
    // 477 T698: a tree whose run-list builder ended, briefed no more since, is no place of the count's, named with its end
    let (_dir, root, _e, tree) = queued("queue-next-idle");
    let b = tree.display();
    put(&common_of(&root), "l7r-lane/lane.jsonl", &format!("{{\"utc\":\"2026-11-26T12:01:00Z\",\"event\":\"move\",\"move\":\"run-dispatch\",\"task\":\"9001 T01\",\"agent_log\":\"/a/run.log\",\"builder\":\"{b}\"}}\n{{\"utc\":\"2026-11-26T12:30:00Z\",\"event\":\"move\",\"move\":\"run-ended\",\"agent_log\":\"/a/run.log\",\"owes\":true}}\n"));
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    let name = tree.file_name().unwrap().to_string_lossy();
    assert!(said.contains(&format!("builder-next: 0 of 1 builders in flight (L7R_BUILDERS) (+1 held idle, outside the count: {name} (9001 T01, its builder ended 2026-11-26T12:30:00Z)), 0 pool tree(s) free\n")), "{said}");
    assert!(!said.contains("at the count"), "{said}");
}
