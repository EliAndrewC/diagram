// One repair, one builder; one task, one builder. A hand brief of a repair the lane's runner owns is refused, naming `REPAIR_HAND_OK`,
// and the runner's own brief (run under `L7R_LANE_AGENT`) of a repair whose tree a hand brief holds is refused, its builder the
// session's; the runner's brief of a tree it briefed itself (a restart) is not. The tests below the repairs' hold a run-list task to
// the same.

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, pool_of, run, words, world};

// A taskless repair entry, r213, that the lane's runner owns: its `owed` line in the lane's log says `moved`, and the switch
// `lane-dispatch` is `runner`. An entry whose `why` is `main` is the runner's by the same reading, but its handout needs the gate binary's
// land doors.
fn owned(root: &std::path::Path) {
    let change = "8".repeat(40);
    put(
        &common_of(root),
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"repair\": \"r213\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-9\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/l/a.log\"}}\n"),
    );
    put(
        &common_of(root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"event\": \"eject\", \"batch\": \"check-9\", \"change\": \"{change}\", \"repair\": \"r213\", \"why\": \"red\"}}\n{{\"utc\": \"2026-12-04T13:12:05Z\", \"event\": \"owed\", \"id\": \"check-9\", \"repair\": \"r213\", \"line\": \"lane: r213\", \"moved\": true}}\n"),
    );
    put(
        root,
        l7r_lane_facts::switches::FILE,
        "{\"lane-dispatch\": {\"state\": \"runner\"}}",
    );
}

const ASK: [&str; 9] = ["r213", "main", "fix", "", "", "", "", "", "r213"];

#[test]
fn a_hand_brief_of_a_repair_the_runner_owns_is_refused_and_the_runner_s_brief_of_a_hand_held_tree_too(
) {
    let (dir, root) = world("brief-runner-owned");
    owned(&root);
    let mut e = env(&dir);
    let hand = run(&words(&ASK), &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, "builder-brief: refused - REPAIR=r213 is the lane's runner's: the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing. A hand brief would start a second builder for it (r213, 2026-12-04). Only where the runner cannot start it: REPAIR_HAND_OK=\"<why, two words or more>\"\n");
    assert!(pool_of(&root).is_empty());
    // the escape: briefed by hand, said, its line of the pool's log no runner's
    e.repair_hand = "the runner is stopped".to_owned();
    let passed = run(&words(&ASK), &root, &e, "");
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(passed.stderr.contains("builder-brief: REPAIR=r213 is the lane's runner's; briefed by hand on REPAIR_HAND_OK: the runner is stopped\n"), "{}", passed.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "main r213");
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(!log.contains("\"runner\""), "{log}");
    // the hand brief's tree stands outside the builder count, marked so in the pool's log and named in builder-next's line
    assert!(log.contains("\"outside\":true"), "{log}");
    let held = pool_of(&root);
    let name = held[0]
        .tree
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let (flying, said) = crate::builder_queue::in_flight(&common_of(&root), &held, 1);
    assert_eq!(flying, 0, "{said}");
    assert!(
        said.contains(&format!(
            "(+1 repairs and fix-ups, outside the count: {name} repair r213)"
        )),
        "{said}"
    );
    // the runner's own brief now: refused, the tree the hand brief's
    e.repair_hand = String::new();
    e.lane_agent = true;
    let runner = run(&words(&ASK), &root, &e, "");
    assert_eq!(runner.code, 2, "{}", runner.stdout);
    let tree = pool_of(&root)[0].tree.clone();
    assert_eq!(runner.stderr, format!("builder-brief: refused - REPAIR=r213 is held by a hand brief in {} (main r213): its builder is the session's, so the runner starts none (r213, 2026-12-04)\n", tree.display()));
    drop(dir);
}

#[test]
fn the_runner_s_own_brief_passes_and_again_on_its_own_tree() {
    let (dir, root) = world("brief-runner-own");
    owned(&root);
    let mut e = env(&dir);
    e.lane_agent = true;
    let first = run(&words(&ASK), &root, &e, "");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"repair\":\"r213\""), "{log}");
    assert!(log.contains("\"runner\":true"), "{log}");
    // a restart: the runner's brief of the tree its own brief holds
    let again = run(&words(&ASK), &root, &e, "");
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 1);
    drop(dir);
}

// The runner briefs a repair before it writes the `owed` line that owns it, and a hand brief between the two finds no line. Here the
// lane's log holds the eject alone: the runner's brief holds the tree, and a hand brief is refused on it, `REPAIR_HAND_OK` its escape.
#[test]
fn a_hand_brief_of_a_repair_whose_tree_holds_the_runner_s_brief_is_refused_before_its_owed_line() {
    let (dir, root) = world("brief-runner-unowed");
    owned(&root);
    let change = "8".repeat(40);
    put(
        &common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"event\": \"eject\", \"batch\": \"check-9\", \"change\": \"{change}\", \"repair\": \"r213\", \"why\": \"red\"}}\n"),
    );
    let mut e = env(&dir);
    e.lane_agent = true;
    let started = run(&words(&ASK), &root, &e, "");
    assert_eq!(started.code, 0, "{}", started.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    e.lane_agent = false;
    let hand = run(&words(&ASK), &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, format!("builder-brief: refused - REPAIR=r213 is held by the lane's runner's brief in {} (main r213): its builder is started, so a hand brief would start a second one in its tree (r385, 2026-12-08). Only where that builder is gone: REPAIR_HAND_OK=\"<why, two words or more>\"\n", tree.display()));
    // the escape: briefed by hand, said
    e.repair_hand = "its builder is gone".to_owned();
    let passed = run(&words(&ASK), &root, &e, "");
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(passed.stderr.contains("builder-brief: REPAIR=r213 is held by the lane's runner's brief; briefed by hand on REPAIR_HAND_OK: its builder is gone\n"), "{}", passed.stderr);
    drop(dir);
}

// Catches a repair whose runner's builder died at once left held for good (r741 in b16, 2026-12-27, refused 28 times in 4 hours): its
// wake gave the repair back, the run list's sweep offered it, and the brief was refused for a builder that was gone.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_repair_whose_runner_s_builder_is_gone_is_briefed_again_in_its_tree() {
    let (dir, root) = world("brief-runner-gone");
    owned(&root);
    let mut e = env(&dir);
    e.lane_agent = true;
    let started = run(&words(&ASK), &root, &e, "");
    assert_eq!(started.code, 0, "{}", started.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    e.lane_agent = false;
    // the wake: its last `owed` line no longer the runner's
    let lane = common_of(&root).join("l7r-lane/lane.jsonl");
    let was = std::fs::read_to_string(&lane).unwrap();
    let woke = "{\"utc\": \"2026-12-04T13:12:11Z\", \"event\": \"owed\", \"id\": \"check-9\", \"repair\": \"r213\", \"line\": \"lane: r213 ended\"}\n";
    std::fs::write(&lane, format!("{was}{woke}")).unwrap();
    // its builder may still be starting
    "2026-11-26T12:02:00Z".clone_into(&mut e.now);
    let early = run(&words(&ASK), &root, &e, "");
    assert_eq!(early.code, 2, "{}", early.stdout);
    assert!(early
        .stderr
        .contains("is held by the lane's runner's brief in"));
    // or at work, however long ago it was briefed
    "2026-11-26T12:06:00Z".clone_into(&mut e.now);
    put(&e.proc, "77/cmdline", "claude\0-p\0");
    std::os::unix::fs::symlink(&tree, e.proc.join("77/cwd")).unwrap();
    assert_eq!(run(&words(&ASK), &root, &e, "").code, 2);
    // gone: briefed with no escape, in the tree it left
    std::fs::remove_dir_all(e.proc.join("77")).unwrap();
    let again = run(&words(&ASK), &root, &e, "");
    assert_eq!(again.code, 0, "{}", again.stderr);
    let held = pool_of(&root);
    let held: Vec<_> = held.iter().filter(|t| !t.free()).collect();
    assert_eq!((held.len(), &held[0].tree), (1, &tree));
    drop(dir);
}

// The lane's log under `root`'s clone with the run list's dispatch of `9001 T01` into `tree`, its builder pid 4242 under the test's
// `/proc` stand-in - never a real process - living (`stat` state S, its marker in `environ`) or not.
fn dispatched(root: &std::path::Path, proc: &std::path::Path, tree: &std::path::Path, live: bool) {
    put(
        &common_of(root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-13T14:03:00Z\", \"event\": \"move\", \"move\": \"run-dispatch\", \"task\": \"9001 T01\", \"run\": \"x\", \"pid\": 4242, \"agent_log\": \"/l/run-9001-T01.out\", \"builder\": \"{}\", \"marker\": \"run-9001-T01\"}}\n", tree.display()),
    );
    let state = if live { "S" } else { "Z" };
    put(proc, "4242/stat", &format!("4242 (claude) {state} 1 1\n"));
    put(
        proc,
        "4242/environ",
        "HOME=/h\0L7R_LANE_AGENT=run-9001-T01\0",
    );
}

// The runner's brief of a run-list task is an ordinary one, which its pool log line marks as no runner's. A hand brief of a task whose
// run-list builder still lives is refused, naming that builder, since it would be handed the same tree; once the builder is gone, or
// its end is logged, the brief passes again.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_hand_brief_of_a_task_the_runner_s_live_builder_holds_is_refused_naming_it() {
    let (dir, root) = world("brief-run-held");
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let first = run(&ask, &root, &e, "");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    dispatched(&root, &e.proc, &tree, true);
    let hand = run(&ask, &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, format!("builder-brief: refused - 9001 T01 is the lane's runner's: its run-list builder run-9001-T01 (pid 4242, output /l/run-9001-T01.out) works it in {} since 2026-12-13T14:03:00Z, so a hand brief would start a second builder in its tree (477 T480, 2026-12-13). Its report, or its end with none, wakes the session\n", tree.display()));
    // its builder gone: the brief passes
    dispatched(&root, &e.proc, &tree, false);
    let gone = run(&ask, &root, &e, "");
    assert_eq!(gone.code, 0, "{}", gone.stderr);
    // ...and a living one whose end is logged (by its output file) holds nothing either
    dispatched(&root, &e.proc, &tree, true);
    let lane = common_of(&root).join("l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&lane).unwrap();
    text.push_str("{\"utc\": \"2026-12-13T14:30:00Z\", \"event\": \"move\", \"move\": \"run-ended\", \"agent_log\": \"/l/run-9001-T01.out\"}\n");
    std::fs::write(&lane, text).unwrap();
    let ended = run(&ask, &root, &e, "");
    assert_eq!(ended.code, 0, "{}", ended.stderr);
    drop(dir);
}

// The runner writes a task's dispatch line only after its builder starts, so a hand brief meanwhile reads none. While the runner holds
// a task's briefing lock a hand brief of it is refused, naming the runner; its own brief (a process under the holder) passes, and once
// the lock is let go so does any.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_hand_brief_while_the_runner_briefs_the_task_is_refused_and_the_runner_s_own_passes() {
    let (dir, root) = world("brief-run-briefing");
    dir.real_locks();
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let common = common_of(&root);
    let lock = crate::run_held::briefing(&common, "9001 T01", 4343);
    let hand = run(&ask, &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, "builder-brief: refused - 9001 T01 is being briefed by the lane's runner (pid 4343) now: its run-list builder starts in the tree that brief takes, so a hand brief would start a second builder there (485 T126, 2026-12-16). Its report, or its end with none, wakes the session\n");
    assert!(pool_of(&root).is_empty());
    // the runner's own brief: this process's parent's parent the holder, on the test's `/proc` stand-in
    let me = std::process::id();
    put(
        &e.proc,
        &format!("{me}/stat"),
        &format!("{me} (l7r-gate) S 4300 1\n"),
    );
    put(&e.proc, "4300/stat", "4300 (sh) S 4343 1\n");
    let own = run(&ask, &root, &e, "");
    assert_eq!(own.code, 0, "{}", own.stderr);
    drop(lock);
    // let go: a hand brief of it (the tree its own) passes
    std::fs::remove_dir_all(&e.proc).unwrap();
    let after = run(&ask, &root, &e, "");
    assert_eq!(after.code, 0, "{}", after.stderr);
    drop(dir);
}

// A release, a hold, a stop and the runner's set-aside take the same lock. The refusal names the command the lock file holds, so that
// none of them is said to be the runner briefing the task; a lock stamped with a pid alone names none.
#[test]
fn a_hand_brief_refused_on_the_briefing_lock_names_the_command_that_holds_it() {
    use crate::run_held::{briefing_path, briefing_within, FREES, HOLDS, SETS_ASIDE, STOPS};
    let (dir, root) = world("brief-lock-holder");
    dir.real_locks();
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let common = common_of(&root);
    let refused = |who: &str| {
        let hand = run(&ask, &root, &e, "");
        assert_eq!(hand.code, 2, "{}", hand.stdout);
        assert_eq!(hand.stderr, format!("builder-brief: refused - 9001 T01's briefing lock is taken by {who} (pid 4343) now: run this again once it ends\n"));
    };
    for command in [FREES, HOLDS, STOPS, SETS_ASIDE] {
        let _lock = briefing_within(&common, "9001 T01", (4343, command), 0.0);
        refused(command);
    }
    let _lock = briefing_within(&common, "9001 T01", (4343, HOLDS), 0.0);
    std::fs::write(briefing_path(&common, "9001", "T01"), "4343").unwrap();
    refused("another command");
    assert!(pool_of(&root).is_empty());
    drop(dir);
}

// A hand brief of a task whose held tree the runner's launch record names with its builder alive is refused naming it, though no
// dispatch line is written yet; the builder gone, it passes.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_hand_brief_into_a_tree_the_runner_s_launched_builder_works_is_refused_naming_it() {
    let (dir, root) = world("brief-run-launched");
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let first = run(&ask, &root, &e, "");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    put(
        &common_of(&root),
        "l7r-lane/agents/launched.jsonl",
        &format!("{{\"utc\": \"2026-12-16T08:44:47Z\", \"tree\": \"{}\", \"pid\": 4242, \"marker\": \"run-9001-T01\", \"agent_log\": \"/l/run-9001-T01.log\"}}\n", tree.display()),
    );
    put(&e.proc, "4242/stat", "4242 (claude) S 1 1\n");
    put(
        &e.proc,
        "4242/environ",
        "HOME=/h\0L7R_LANE_AGENT=run-9001-T01\0",
    );
    let hand = run(&ask, &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, format!("builder-brief: refused - {} is held for 9001 T01 and the lane's runner's builder run-9001-T01 (pid 4242, launched 2026-12-16T08:44:47Z, output /l/run-9001-T01.log) works in it, so a hand brief would start a second builder there (485 T126, 2026-12-16). Its report, or its end with none, wakes the session\n", tree.display()));
    put(&e.proc, "4242/stat", "4242 (claude) Z 1 1\n");
    let gone = run(&ask, &root, &e, "");
    assert_eq!(gone.code, 0, "{}", gone.stderr);
    drop(dir);
}

// The run list's brief of a task whose tree a hand brief handed out is refused until that builder's report or handoff is written, or
// two builders would work in one tree. The builder's notes, another task's report and a report older than the brief say nothing of its
// end. The runner's brief of a tree its own brief took passes.
#[test]
fn the_runner_s_brief_of_a_tree_a_hand_brief_handed_out_waits_for_that_builder_s_end() {
    let (dir, root) = world("brief-hand-first");
    dir.real_locks();
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let common = common_of(&root);
    let hand = run(&ask, &root, &e, "");
    assert_eq!(hand.code, 0, "{}", hand.stderr);
    // the hand brief's lock is let go at its end, stamped by it
    let path = crate::run_held::briefing_path(&common, "9001", "T01");
    let stamp = std::fs::read_to_string(&path).unwrap();
    assert!(stamp.ends_with(" make builder-brief"), "{stamp}");
    // the runner above this process on the test's `/proc` stand-in
    let me = std::process::id();
    put(
        &e.proc,
        &format!("{me}/stat"),
        &format!("{me} (l7r-gate) S 4343 1\n"),
    );
    let runner = || {
        let lock = crate::run_held::briefing(&common, "9001 T01", 4343);
        assert!(!lock.missed());
        run(&ask, &root, &e, "")
    };
    let tree = pool_of(&root)[0].tree.clone();
    let refused = || {
        let r = runner();
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert_eq!(r.stderr, format!("builder-brief: refused - {} was handed out for 9001 T01 by a hand brief at 2026-11-26T12:00:00Z, and no report or handoff of its builder stands since: the run list's brief would start a second builder in it (495 T55, 2026-12-20)\n", tree.display()));
    };
    refused();
    put(&common, "l7r-handoffs/9001-T01-notes.md", "notes\n");
    put(&common, "l7r-reports/9001-T011.md", "STATE: another's\n");
    let report = common.join("l7r-reports/9001-T01.md");
    put(&common, "l7r-reports/9001-T01.md", "STATE: an older one\n");
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let f = std::fs::File::options().write(true).open(&report).unwrap();
    f.set_modified(old).unwrap();
    refused();
    // its report written since: that builder ended, so the runner's brief takes the tree, its line no hand brief's
    put(&common, "l7r-reports/9001-T01.md", "STATE: ended\n");
    let own = runner();
    assert_eq!(own.code, 0, "{}", own.stderr);
    let log = std::fs::read_to_string(common.join("builder-pool.log")).unwrap();
    assert_eq!(log.matches("\"hand\":true").count(), 1, "{log}");
    // ...and the runner's brief again, of the tree its own brief took last, asks no report
    std::fs::remove_file(&report).unwrap();
    let again = runner();
    assert_eq!(again.code, 0, "{}", again.stderr);
    drop(dir);
}

// Catches the run list's brief refused for good where the hand-briefed builder died with no report (S1947 in b6, 2026-12-26: ended
// 15:34:22Z, refused six times by 15:43:15Z), though the runner's sweep offers it; and one let in beside a builder starting or at work.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn the_runner_s_brief_takes_the_tree_of_a_hand_briefed_builder_that_is_gone() {
    let (dir, root) = world("brief-hand-gone");
    dir.real_locks();
    let mut e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let common = common_of(&root);
    let hand = run(&ask, &root, &e, "");
    assert_eq!(hand.code, 0, "{}", hand.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    // the runner above this process on the test's `/proc` stand-in
    let me = std::process::id();
    let stat = format!("{me} (l7r-gate) S 4343 1\n");
    put(&e.proc, &format!("{me}/stat"), &stat);
    let _lock = crate::run_held::briefing(&common, "9001 T01", 4343);
    // its builder may still be starting
    "2026-11-26T12:02:00Z".clone_into(&mut e.now);
    let early = run(&ask, &root, &e, "");
    assert_eq!(early.code, 2, "{}", early.stdout);
    assert!(early.stderr.contains("by a hand brief at"));
    // or at work, however long ago it was briefed
    "2026-11-26T12:06:00Z".clone_into(&mut e.now);
    put(&e.proc, "77/cmdline", "claude\0-p\0");
    std::os::unix::fs::symlink(&tree, e.proc.join("77/cwd")).unwrap();
    assert_eq!(run(&ask, &root, &e, "").code, 2);
    // gone: briefed in the tree it left
    std::fs::remove_dir_all(e.proc.join("77")).unwrap();
    let again = run(&ask, &root, &e, "");
    assert_eq!(again.code, 0, "{}", again.stderr);
    let held = pool_of(&root);
    let held: Vec<_> = held.iter().filter(|t| !t.free()).collect();
    assert_eq!((held.len(), &held[0].tree), (1, &tree));
    drop(dir);
}

// A hand brief holds its task's lock while it runs, so a second brief of it meanwhile is refused naming it; a lock that cannot be asked
// refuses none.
#[test]
fn a_brief_while_another_hand_brief_of_the_task_runs_is_refused() {
    use crate::run_held::{briefing_path, briefing_within, BRIEFED};
    let (dir, root) = world("brief-hand-running");
    dir.real_locks();
    let e = env(&dir);
    let ask = words(&["T01", "9001", "fix"]);
    let common = common_of(&root);
    let lock = briefing_within(&common, "9001 T01", (4343, BRIEFED), 0.0);
    let no = run(&ask, &root, &e, "");
    assert_eq!(no.code, 2, "{}", no.stdout);
    assert_eq!(no.stderr, "builder-brief: refused - 9001 T01's briefing lock is taken by make builder-brief (pid 4343) now: run this again once it ends\n");
    drop(lock);
    // the locks' directory a file: none can be opened
    let locks = briefing_path(&common, "9001", "T01");
    let locks = locks.parent().unwrap();
    std::fs::remove_dir_all(locks).unwrap();
    std::fs::write(locks, "").unwrap();
    let passed = run(&ask, &root, &e, "");
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    drop(dir);
}

// A lock another command holds past the wait is missed, the others still taken; one that cannot be asked holds no one.
#[test]
fn a_briefing_lock_held_past_the_wait_is_missed_and_one_that_cannot_be_asked_holds_no_one() {
    use crate::run_held::{briefing_path, briefing_within, turn};
    let dir = l7r_os::tempdir::TempDir::new("brief-missed");
    let common = dir.path();
    let first = briefing_within(common, "9001 T01", (1, "a"), 0.0);
    assert!(!first.missed());
    assert!(briefing_within(common, "9001 T01,T02", (2, "b"), 0.0).missed());
    drop(first);
    assert!(!briefing_within(common, "9001 T01,T02", (2, "b"), 0.0).missed());

    let dir = l7r_os::tempdir::TempDir::new("brief-unasked");
    let locks = briefing_path(dir.path(), "9001", "T01");
    let locks = locks.parent().unwrap();
    std::fs::create_dir_all(locks.parent().unwrap()).unwrap();
    // the locks' directory a file: none can be opened
    std::fs::write(locks, "").unwrap();
    let proc = std::path::Path::new("/proc");
    let taken = turn(dir.path(), proc, ("9001", &["T01".to_owned()]), ("c", 0.0));
    assert!(!taken.unwrap().missed());
}
