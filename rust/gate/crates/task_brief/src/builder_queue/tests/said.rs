// `make builder-next`'s lines past the pick: the builders said outside the count, the run list, and the `SCHED_OK` set-asides kept over
// an hour, whatever its pick, so that one outliving its reason is seen before its bound; only those the ranking still sets aside.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::{common_of, queued, run, words};
use crate::builder_tree;

// The epoch seconds now, as a pass's `utc` is read.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds"
)]
fn now() -> u64 {
    karo_os::iso::now() as u64
}

// 9001's tasks with T02 on its own path, clear of T01 in flight, so the ranking offers it.
const FREE_T02: &str =
    "- [ ] T01 the guard, rust/guard\n- [ ] T02 docs/c.md\n- [ ] T05 docs/m.md\n- [x] T08 landed\n";

// The state a `SCHED_OK` keeps for 9001 T02, the task the fixture leaves free: its handout command (no hand-in, no repair named).
fn t02_state(root: &std::path::Path) -> String {
    task_files(&root.join("specs/open/features/9001-x"), FREE_T02);
    let r = karo_queue::builder_queue::policy::ranked(root, "9001");
    let w = r.work.iter().find(|w| w.work.tasks == ["T02"]).unwrap();
    w.work.command.clone()
}

// `name` kept by a `SCHED_OK` at `state` under `common`, its line `line`, at `utc`.
fn pass(common: &std::path::Path, name: &str, state: &str, line: &str, utc: &str) {
    karo_queue::sched_pass::record(common, &[(name.to_owned(), state.to_owned())], line, utc)
        .unwrap();
}

// A pass kept two hours is listed with its age, its line and the command that ends it; one kept a minute is not.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_the_set_asides_kept_over_an_hour() {
    let (_dir, root, _e, _tree) = queued("queue-next-stale");
    let common = common_of(&root);
    let two = karo_os::iso::utc(now() - 7200);
    let fresh = karo_os::iso::utc(now() - 60);
    pass(
        &common,
        "9001 T02",
        &t02_state(&root),
        "T02 waits on b9",
        &two,
    );
    pass(&common, "9001 T06", "s", "T06 waits", &fresh);
    let said = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    let want = format!("builder-next: set aside by a SCHED_OK over an hour, 9001 T02 since {two} (2 h) - T02 waits on b9; make pool-hold CLEAR=1 TASKS=\"9001 T02\" ends it, or it lapses at its bound\n");
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("9001 T06"), "{said}");
}

// A pass kept two hours whose pick's state has changed since stands no more, for the ranking offers the pick, so it is not listed as
// set aside beside it; nor is one over work not offered.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_no_set_aside_whose_pick_has_changed() {
    let (_dir, root, _e, _tree) = queued("queue-next-changed");
    let common = common_of(&root);
    let two = karo_os::iso::utc(now() - 7200);
    task_files(&root.join("specs/open/features/9001-x"), FREE_T02);
    pass(&common, "9001 T02", "an older command", "waits on b9", &two);
    pass(&common, "9001 T05", "s", "waits on b9", &two);
    let said = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    assert!(
        !said.contains("set aside by a SCHED_OK over an hour"),
        "{said}"
    );
    assert!(said.contains("T02"), "{said}");
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn the_lane_s_runners_builders_are_said_outside_the_count() {
    // a tree the runner's fix-up builder holds is no place of the count's, said apart
    let (_dir, root, e, _tree) = queued("queue-next-runner");
    karo_lane::tiers::set(
        &root,
        karo_lane::tiers::LANE_DISPATCH,
        "runner",
        karo_lane::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
    put(&common_of(&root), "karo-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common_of(&root), "karo-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true}\n");
    let took = builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let said = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    let name = took.stdout.trim().rsplit('/').next().unwrap().to_owned();
    assert!(said.contains(&format!("builder-next: 1 of 1 builders in flight (+1 repairs and fix-ups, outside the count: {name} repair r1), 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1")), "{said}");
    // such a tree that is a light one is said once, among the light
    let common = common_of(&root);
    let mut trees = karo_text::builder_pool::read_all(&common);
    for t in trees.iter_mut().filter(|t| t.tasks == ["T07"]) {
        t.tree = root.join("light1");
    }
    let (_, line) = crate::builder_queue::in_flight(&common, &trees, 1);
    assert!(line.contains("(+1 light, by their own count)"), "{line}");
    assert!(!line.contains("repairs and fix-ups"), "{line}");
}

// A lane repair a `SCHED_OK` set aside two hours ago, its entry reading the same, is passed over by the repairs' offer and not by the
// ranking, and is still listed as set aside.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn builder_next_lists_a_repair_set_aside_over_an_hour() {
    let (_dir, root, _e, _tree) = queued("queue-next-repair-aside");
    let common = common_of(&root);
    put(&common, "karo-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common, "karo-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n");
    let offer = karo_queue::builder_queue::repairs::offer(&common, &[]);
    let r1 = offer
        .ready
        .iter()
        .chain(offer.passed.iter().map(|(r, _)| r))
        .find(|r| r.id == "r1")
        .unwrap();
    let two = karo_os::iso::utc(now() - 7200);
    pass(&common, "r1", &r1.state(), "r1 waits on b9", &two);
    let said = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    let want = format!("builder-next: set aside by a SCHED_OK over an hour, r1 since {two} (2 h) - r1 waits on b9; make pool-hold CLEAR=1 TASKS=\"r1\" ends it, or it lapses at its bound\n");
    assert!(said.contains(&want), "{said}");
}

// A run list standing is said by `make builder-next` with what is left of it, the pick its first left; done (every listed task ticked),
// it is said done and nothing is picked.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn builder_next_says_the_run_list_left_and_done() {
    let (_dir, root, _e, _tree) = queued("queue-next-run");
    let common = common_of(&root);
    task_files(&root.join("specs/open/features/9001-x"), FREE_T02);
    let names = karo_lane::pool_hold::run::parse("9001 T02").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, 4).stdout;
    assert!(
        said.contains(
            "builder-next: the run list stands, 1 of 1 left: 9001 T02 (make pool-run lists it"
        ),
        "{said}"
    );
    assert!(said.contains("T=T02 F=9001"), "{said}");
    let names = karo_lane::pool_hold::run::parse("9001 T08").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, 4).stdout;
    assert!(
        said.contains("builder-next: the run list is done (9001 T08): nothing else is handed out"),
        "{said}"
    );
    assert!(said.contains("builder-next: no pick"), "{said}");
}

// At `run-dispatch=runner`, while the lane's runner lives, `make builder-next` names no run-list pick that runner briefs itself: it
// says it passed over, and names it again once no runner lives.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn builder_next_passes_over_the_run_list_s_pick_the_lane_s_runner_takes() {
    let (told, root, _e, _tree) = queued("queue-next-runner");
    told.real_locks();
    let common = common_of(&root);
    task_files(&root.join("specs/open/features/9001-x"), FREE_T02);
    let names = karo_lane::pool_hold::run::parse("9001 T02").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let by = karo_lane::tiers::By {
        why: "477 T419's test",
        who: "test",
        utc: "2026-12-12T12:00:00Z",
    };
    karo_lane::tiers::set(&root, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lock = lane.join(karo_lane::lane_wake::CHECK_LOCK);
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap();
    let held = held.unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, 4).stdout;
    let wanted = format!(
        "  passed over: 9001 T02 - {}",
        karo_queue::builder_queue::policy::run::RUNNER_TAKES
    );
    assert!(
        said.contains(&wanted) && !said.contains("T=T02 F=9001"),
        "{said}"
    );
    assert!(karo_os::tool::flock(&held, "-u")); // a forked child's copy outlives the drop
    drop(held);
    let said = run("builder-next", &words(&["9001"]), &root, 4).stdout;
    assert!(
        said.contains("T=T02 F=9001") && !said.contains(&wanted),
        "{said}"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_tree_held_idle_is_said_outside_the_count() {
    // a tree whose run-list builder ended, briefed no more since, is no place of the count's, named with its end
    let (_dir, root, _e, tree) = queued("queue-next-idle");
    let b = tree.display();
    put(&common_of(&root), "karo-lane/lane.jsonl", &format!("{{\"utc\":\"2026-11-26T12:01:00Z\",\"event\":\"move\",\"move\":\"run-dispatch\",\"task\":\"9001 T01\",\"agent_log\":\"/a/run.log\",\"builder\":\"{b}\"}}\n{{\"utc\":\"2026-11-26T12:30:00Z\",\"event\":\"move\",\"move\":\"run-ended\",\"agent_log\":\"/a/run.log\",\"owes\":true}}\n"));
    let said = run("builder-next", &words(&["9001"]), &root, 1).stdout;
    let name = tree.file_name().unwrap().to_string_lossy();
    assert!(said.contains(&format!("builder-next: 0 of 1 builders in flight (+1 held idle, outside the count: {name} (9001 T01, its builder ended 2026-11-26T12:30:00Z)), 0 pool tree(s) free\n")), "{said}");
    assert!(!said.contains("at the count"), "{said}");
}
