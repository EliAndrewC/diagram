//! `pool-idle-hooks` (feature 451 T313): a coordinator's stop over a free pool tree and a READY entry is held, and each case where
//! it must not be - a subagent, no clone, no pool, the count reached, a waiting queue, an unread queue, the escape - passes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    hold_refusal, judge, judge_hold, judge_lane, lane_refusal, refusal, Hold, Lane, Said, GUARD,
};
use crate::protocol::{run, Event};
use crate::shared::builder_queue::Idle;
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A clone whose pool has one tree held (451 T5) and one free, and whose feature 451 queues `queue`.
fn world(tag: &str, queue: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-{tag}"));
    let clone = dir.join("c");
    put(&clone.join("specs/451-x/tasks.md"), "- [ ] T3 open\n");
    put(&clone.join("specs/451-x/queue.txt"), queue);
    std::fs::create_dir_all(dir.join("c-b1")).unwrap();
    let pool = json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""},
    ]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    (dir, clone)
}

fn stop(message: &str) -> Value {
    json!({"hook_event_name": "Stop", "last_assistant_message": message})
}

#[test]
fn a_stop_over_a_free_tree_and_a_ready_entry_is_held_with_the_one_command() {
    let (dir, clone) = world("held", "T3 fix crates=rust/guard files=-\n");
    let said = judge(&stop("Two builders are running."), Some(&clone), 3);
    let idle = Idle {
        tree: dir.join("c-b1"),
        tasks: "451 T3".to_owned(),
        command: "make builder-brief T=T3 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1".to_owned(),
        flag: String::new(),
        why: "share".to_owned(),
        unlisted: Vec::new(),
        next: Vec::new(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::shared::handout::Pick {
            key: "451".to_owned(),
            tasks: vec!["T3".to_owned()],
            ..Default::default()
        },
    };
    assert_eq!(said, Said::Held(idle));
    let want = format!(
        "pool-idle: {} is free and 451 T3 is READY, overlapping no task in flight - the policy's pick (share). Hand it out before this turn ends:\n  make builder-brief T=T3 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1\nOr, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: <N TN> <why, two words or more> - the next the policy ranks is named in its place\n",
        dir.join("c-b1").display()
    );
    assert_eq!(refusal(&said), Some(want));
}

#[test]
fn a_subagent_no_clone_the_count_reached_and_a_waiting_or_unread_queue_pass() {
    let (_dir, clone) = world("quiet", "T3 fix crates=rust/guard files=-\n");
    // a builder or any subagent
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(judge(&sub, Some(&clone), 3), Said::Quiet);
    // a session with no clone, and a clone with no pool
    assert_eq!(judge(&stop("done"), None, 3), Said::Quiet);
    assert_eq!(
        judge(&stop("done"), Some(&clone.join("specs")), 3),
        Said::Quiet
    );
    // the settled count reached: one tree is held (passed, the handout's refusal recorded since 470 T140)
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 1),
        Said::Refused(_)
    ));
    // the queue's one entry waits on the session (a GM wait holds only by an open question, 468 T90); the one READY entry runs
    // alone and a tree is held
    for waits in ["session", "alone"] {
        put(
            &clone.join("specs/451-x/queue.txt"),
            &format!("T3 fix files=- waits={waits}\n"),
        );
        assert_eq!(judge(&stop("done"), Some(&clone), 3), Said::Quiet);
    }
    // a malformed line holds nobody: said for the record
    put(&clone.join("specs/451-x/queue.txt"), "T3 mend files=-\n");
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert!(
        format!("{said:?}").starts_with("Unread(\"specs/451-x/queue.txt line 1: `mend` is no kind")
    );
}

#[test]
fn the_guard_blocks_a_stop_and_records_each_verdict() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("run", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    let held = ask("done");
    assert!(
        held.contains("\"decision\":\"block\"")
            && held.contains("make builder-brief T=T3 F=451 KIND=fix")
    );
    assert!(ask("POOL_IDLE_OK:").contains("POOL_IDLE_OK with no reason"));
    // GUARD_EDIT_OK: feature 470 T133 - a POOL_IDLE_OK over the standing pick is held
    assert!(ask("POOL_IDLE_OK: the count is held for a measurement")
        .contains("only a recorded decision does"));
    put(&clone.join("specs/451-x/queue.txt"), "T3 mend files=-\n");
    assert_eq!(ask("done"), "");
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix files=- waits=session\n",
    );
    assert_eq!(ask("done"), "");
    // no pick standing: a POOL_IDLE_OK with its reason passes, recorded as escaped
    assert_eq!(ask("POOL_IDLE_OK: the one entry waits on the session"), "");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

/// A bundled unlisted pick (461 T225: two small tasks sharing a file) is recorded by one `make queue-add` naming both as its brief does (`T=T6,T7`, `JOBS=2`; 470 T139).
#[test]
fn a_bundled_unlisted_pick_s_queue_add_names_its_tasks_quoted() {
    let (_dir, clone) = world(
        "bundled",
        "T3 fix crates=rust/guard files=- waits=session\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T6 [perf] the faster gate in scripts/gates/x.sh\n- [ ] T7 [perf] the quieter gate in scripts/gates/x.sh\n",
    );
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    let named = block.contains("  make queue-add T=T6,T7 F=451 KIND=fix JOBS=2 WAITS=");
    assert!(named, "{block}");
}

/// 451 T313's round-3 ruling (T421): an open performance task with no queue line is named FIRST, whether or not an entry is READY,
/// since 461 T178 as the policy's pick with its `make builder-brief` (FR-012's builder tier queues nothing); a line for it,
/// `waits=` among them, quiets it.
#[test]
fn an_open_performance_task_with_no_queue_line_is_named_first() {
    let (dir, clone) = world("unlisted", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T6 [perf] the faster gate\n- [ ] T7 [perf] the faster suite\n",
    );
    put(
        &clone.join(".git/task-starts.jsonl"),
        "{\"feature\": \"451-x\", \"task\": \"T3\", \"utc\": \"2026-11-27T01:00:00Z\"}\n",
    );
    let tree = dir.join("c-b1");
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    // GUARD_EDIT_OK: feature 461 T82 - T3, classless, ranks below the unlisted performance work, so its brief would be a departure
    // make builder-brief refuses: the block names the lines owed and not T3 (policy::handout)
    let want = format!("pool-idle: {} is free. 451 T6 has no queue line and is the scheduling policy's pick (1 more: make builder-next names them). Hand it out before this turn ends:\n  make builder-brief T=T6 F=451 KIND=fix\nOr record what it waits on:\n  make queue-add T=T6 F=451 KIND=fix WAITS=\"<T<n>, GM:<f>#<row>, lane:<batch> or alone>\"\nOr, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: <N TN> <why, two words or more> - the next the policy ranks is named in its place\n", tree.display());
    assert_eq!(block, want);
    // T7 lined, waiting; T6 alone unlisted and nothing READY: named alone
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix files=- waits=session\nT7 fix files=- waits=session\n",
    );
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    let want = format!("pool-idle: {} is free. 451 T6 has no queue line and is the scheduling policy's pick. Hand it out before this turn ends:\n  make builder-brief T=T6 F=451 KIND=fix\nOr record what it waits on:\n  make queue-add T=T6 F=451 KIND=fix WAITS=\"<T<n>, GM:<f>#<row>, lane:<batch> or alone>\"\nOr, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: <N TN> <why, two words or more> - the next the policy ranks is named in its place\n", tree.display());
    assert_eq!(block, want);
    // its line written with waits=: quiet
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix files=- waits=session\nT7 fix files=- waits=session\nT6 fix files=- waits=session\n",
    );
    assert_eq!(judge(&stop("done"), Some(&clone), 3), Said::Quiet);
}

/// RED FIRST (451 T481): a READY fix entry whose task line names a new mechanism is a command `make builder-brief` refuses, so the
/// block says the flag `make queue` and `make builder-next` say (451 T412) under it - the build-half command and the misread route;
/// an entry of another kind, or a line naming none, is said as before.
#[test]
fn a_ready_fix_entry_whose_line_names_a_mechanism_is_flagged_in_the_block() {
    let (dir, clone) = world("flag", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 a new guard over the queue\n",
    );
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    let want = format!("pool-idle: {} is free and 451 T3 is READY, overlapping no task in flight - the policy's pick (share). Hand it out before this turn ends:\n  FLAG: T3 is typed fix but names a new mechanism (\"a new guard\"), which KIND=fix refuses. Retype its line in queue.txt build-half and add a closing-half line after it, then\n    make builder-brief T=T3 F=451 KIND=build-half CRATE=\"rust/guard\" ENTRY=1\n    or, where the test misreads the line (a quoted refusal phrase, `make -C`):\n    make builder-brief T=T3 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1 SIZING_OK=\"<why, two words or more>\"\nOr, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: <N TN> <why, two words or more> - the next the policy ranks is named in its place\n", dir.join("c-b1").display());
    assert_eq!(block, want);
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 build-half crates=rust/guard files=-\n",
    );
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    assert!(!block.contains("FLAG"), "{block}");
}

/// A clone (no pool) whose lane's log holds an open batch, and a `/proc` with no process.
fn lane_world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-lane-{tag}"));
    let clone = dir.join("c");
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

/// A process of the fake `/proc`: its argv and working directory.
fn process(proc: &Path, pid: &str, argv: &str, cwd: &Path) {
    let at = proc.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv).unwrap();
    let link = at.join("cwd");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(cwd, &link).unwrap();
}

/// RED FIRST (461 T21, D9): the coordinator's stop while the lane holds an open batch and no `make lane-wait` of its clone runs is
/// held with the one command; the wait running (its `make`, or `l7r-gate lane wait` itself) in the clone quiets it, one elsewhere
/// or a process that is no wait does not.
#[test]
fn a_stop_over_an_open_batch_with_no_lane_wait_is_held_with_the_command() {
    let (_dir, clone, proc) = lane_world("held");
    let said = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert_eq!(
        said,
        Lane::Held {
            why: "batch 461-1 is open".to_owned(),
            clone: clone.clone()
        }
    );
    let want = format!("pool-idle: batch 461-1 is open on the lane, and no make lane-wait of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} lane-wait\nOr start a line of your final message with: LANE_WAIT_OK: <why not, two words or more>\n", clone.display());
    assert_eq!(lane_refusal(&said), Some(want));
    // no wait: another process, a wait of another clone
    process(&proc, "10", "make\0static\0", &clone);
    process(
        &proc,
        "11",
        "/x/l7r-gate\0lane\0wait\0",
        Path::new("/elsewhere"),
    );
    std::fs::create_dir_all(proc.join("self")).unwrap();
    assert!(matches!(
        judge_lane(&stop("done"), Some(&clone), &proc),
        Lane::Held { .. }
    ));
    // the wait's make, or the wait itself, in the clone
    // 470 T29: `-s` beside `-C` and its value, in either order (the coordinator's `make -C <clone> -s lane-wait`)
    for argv in [
        "make\0-C\0/c\0lane-wait\0",
        "make\0-C\0/c\0-s\0lane-wait\0",
        "make\0-s\0--directory\0/c\0lane-wait\0",
        "/x/l7r-gate\0lane\0wait\0",
    ] {
        process(&proc, "12", argv, &clone.join("sub"));
        assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    }
}

#[test]
fn a_subagent_no_clone_a_quiet_lane_and_the_lane_s_escape_pass() {
    let (_dir, clone, proc) = lane_world("quiet");
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(judge_lane(&sub, Some(&clone), &proc), Lane::Quiet);
    assert_eq!(judge_lane(&stop("done"), None, &proc), Lane::Quiet);
    let escaped = judge_lane(
        &stop("Stopping.\nLANE_WAIT_OK: the GM asked to stop"),
        Some(&clone),
        &proc,
    );
    assert_eq!(escaped, Lane::Escaped("the GM asked to stop".to_owned()));
    assert_eq!(lane_refusal(&escaped), None);
    let bare = judge_lane(&stop("LANE_WAIT_OK: later"), Some(&clone), &proc);
    assert_eq!(bare, Lane::NoReason);
    assert!(lane_refusal(&bare)
        .unwrap()
        .starts_with("pool-idle: LANE_WAIT_OK with no reason. Start a line with: LANE_WAIT_OK: <"));
    // the batch landed: nothing held, the escape not asked
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        "{\"event\": \"batch\", \"batch\": \"461-1\"}\n{\"event\": \"landed\", \"batch\": \"461-1\"}\n",
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

#[test]
fn the_guard_says_the_free_tree_and_the_lane_in_one_block_and_records_each() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("both", "T3 fix crates=rust/guard files=-\n");
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    // GUARD_EDIT_OK: feature 470 T133 - the pick passed over by a SCHED_OK, a decision: POOL_IDLE_OK no longer clears it
    let both = ask("done");
    assert!(both.contains("make builder-brief T=T3") && both.contains("lane-wait"));
    let lane = ask("SCHED_OK: 451 T3 held for a measurement");
    assert!(!lane.contains("builder-brief") && lane.contains("lane-wait"));
    let lane = ask("SCHED_OK: 451 T3 held for a measurement\nLANE_WAIT_OK:");
    assert!(lane.contains("LANE_WAIT_OK with no reason"));
    assert_eq!(
        ask("SCHED_OK: 451 T3 held for a measurement\nLANE_WAIT_OK: the GM asked to stop"),
        ""
    );
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

// GUARD_EDIT_OK: feature 461 T82 - SCHED_OK: its ground passes over the pick it names, and none is held with its form
#[test]
fn a_sched_ok_line_passes_over_the_pick_it_names_and_needs_a_ground() {
    let (_dir, clone) = world(
        "sched",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let said = judge(
        &stop("SCHED_OK: 451 T3 waits on the GM's word"),
        Some(&clone),
        3,
    );
    assert!(matches!(&said, Said::Held(i) if i.tasks == "451 T4"));
    let said = judge(
        &stop("SCHED_OK: 451 T3 451 T4 both wait on the GM"),
        Some(&clone),
        3,
    );
    assert_eq!(said, Said::Quiet);
    let said = judge(&stop("SCHED_OK: later"), Some(&clone), 3);
    assert_eq!(said, Said::NoGround);
    assert!(refusal(&said).unwrap().starts_with(
        "pool-idle: SCHED_OK with no ground. Start a line with: SCHED_OK: <the pick's name"
    ));
}

// GUARD_EDIT_OK: feature 461 T82 - the guard's own run over SCHED_OK: a ground recorded and passed, none held with its form
#[test]
fn the_guard_records_a_sched_ok_ground_and_holds_one_with_none() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("sched-run", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    assert_eq!(ask("SCHED_OK: 451 T3 waits on the GM's word"), "");
    let held = ask("SCHED_OK: later");
    assert!(held.contains("\"decision\":\"block\"") && held.contains("SCHED_OK with no ground"));
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

/// 2026-11-28T19:00:00Z, the hold's time in these tests, in seconds since the epoch.
const HELD_AT: f64 = 1_795_892_400.0;

/// A real repository (no pool) whose lane is held since [`HELD_AT`], with `waiting` hand-ins queued under the hold.
fn hold_world(tag: &str, waiting: bool) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-hold-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(args)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    git(&["init", "-q"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let what = ["commit", "-q", "--allow-empty", "-m", "one"];
    git(&[&who[..], &what[..]].concat());
    let sha = git(&["rev-parse", "HEAD"]);
    if waiting {
        git(&["update-ref", "refs/l7r/done/461-T12", &sha]);
        let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T19:05:00Z"});
        put(&clone.join(".git/builder-pool.log"), &format!("{done}\n"));
    }
    let hold = json!({"utc": "2026-11-28T19:00:00Z", "reason": "the hand landing of T101", "who": "the tree c"});
    put(&clone.join(".git/l7r-lane/hold.json"), &hold.to_string());
    (dir, clone)
}

// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the hold rule: RED FIRST, a standing hold's one line, no stop held while young or idle
/// RED FIRST (461 T152): a standing hold carries ONE line - its age, holder, reason, the hand-ins waiting and the release command -
/// for another rule's block, and holds no stop while it is young or nothing waits under it.
#[test]
fn a_standing_hold_is_named_in_one_line_and_holds_no_stop_while_young_or_idle() {
    let (_dir, clone) = hold_world("named", true);
    let said = judge_hold(&stop("done"), Some(&clone), HELD_AT + 754.0, 1800.0);
    let line = format!("pool-idle: the lane is HELD (12 min, by the tree c: the hand landing of T101), 1 hand-in(s) waiting under it - no runner starts until: make -C {} lane-release", clone.display());
    assert_eq!(said, Hold::Named(line.clone()));
    assert_eq!(line.lines().count(), 1);
    assert_eq!(hold_refusal(&said), None);
    // an old hold nothing waits under delays no one: named, never held
    let (_dir, idle) = hold_world("idle", false);
    let said = judge_hold(&stop("done"), Some(&idle), HELD_AT + 86_400.0, 1800.0);
    assert!(
        matches!(&said, Hold::Named(l) if l.contains("(1440 min, ") && l.contains("0 hand-in(s) waiting"))
    );
    // a subagent, no clone, and a lane with no hold: nothing said
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(judge_hold(&sub, Some(&clone), HELD_AT, 1800.0), Hold::Quiet);
    assert_eq!(
        judge_hold(&stop("done"), None, HELD_AT, 1800.0),
        Hold::Quiet
    );
    std::fs::remove_file(clone.join(".git/l7r-lane/hold.json")).unwrap();
    assert_eq!(
        judge_hold(&stop("done"), Some(&clone), HELD_AT + 7200.0, 1800.0),
        Hold::Quiet
    );
    assert_eq!(hold_refusal(&Hold::Quiet), None);
}

// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the hold rule: RED FIRST, hand-ins waiting under an old hold hold the stop
/// RED FIRST (461 T152): hand-ins waiting under a hold past the bound hold the stop with the release command; the escape with its
/// reason passes it, the hold still named, and the escape bare is held with its form.
#[test]
fn hand_ins_waiting_under_a_hold_past_the_bound_hold_the_stop_with_the_release_command() {
    let (_dir, clone) = hold_world("stale", true);
    let said = judge_hold(&stop("done"), Some(&clone), HELD_AT + 2700.0, 1800.0);
    assert_eq!(
        said,
        Hold::Held {
            said: "45 min, by the tree c: the hand landing of T101".to_owned(),
            waiting: 1,
            clone: clone.clone()
        }
    );
    let want = format!("pool-idle: the lane is HELD (45 min, by the tree c: the hand landing of T101) and 1 hand-in(s) wait under it. Release it before this turn ends (it starts the runner):\n  make -C {} lane-release\nOr start a line of your final message with: LANE_HOLD_OK: <why the lane stays held, two words or more>\n", clone.display());
    assert_eq!(hold_refusal(&said), Some(want));
    let escaped = judge_hold(
        &stop("Stopping.\nLANE_HOLD_OK: the hand landing's gate still runs"),
        Some(&clone),
        HELD_AT + 2700.0,
        1800.0,
    );
    assert!(
        matches!(&escaped, Hold::Escaped { why, line } if why == "the hand landing's gate still runs" && line.contains("the lane is HELD (45 min"))
    );
    assert_eq!(hold_refusal(&escaped), None);
    let bare = judge_hold(
        &stop("LANE_HOLD_OK: later"),
        Some(&clone),
        HELD_AT + 2700.0,
        1800.0,
    );
    assert_eq!(bare, Hold::NoReason);
    assert_eq!(
        hold_refusal(&bare).unwrap(),
        "pool-idle: LANE_HOLD_OK with no reason. Start a line with: LANE_HOLD_OK: <why the lane stays held, two words or more>\n"
    );
}

// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the hold rule through the guard's own run: blocked, escaped, quiet at a passing stop
#[test]
fn the_guard_blocks_over_a_stale_hold_ends_another_rule_s_block_with_it_and_says_nothing_at_a_passing_stop(
) {
    crate::shared::log::quiet();
    // the hold is months old by the real clock: stale by the default bound, young by a knob of a century
    let (_dir, clone) = hold_world("run", true);
    let hold = json!({"utc": "2026-01-01T00:00:00Z", "reason": "the hand landing of T101", "who": "the tree c"});
    put(&clone.join(".git/l7r-lane/hold.json"), &hold.to_string());
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    // the lane rule holds this stop too (a hand-in waits, no make lane-wait runs): one block, both rules
    let both = ask("done");
    assert!(both.contains("\"decision\":\"block\""));
    assert!(both.contains("lane-wait") && both.contains("Release it before this turn ends"));
    // the lane rule escaped, the hold's bare: its form
    let bare = ask("LANE_WAIT_OK: the GM asked to stop\nLANE_HOLD_OK:");
    assert!(bare.contains("LANE_HOLD_OK with no reason"));
    // both escaped: the stop passes and says nothing (the prompt names a standing hold, clone-sync's)
    let passed =
        ask("LANE_WAIT_OK: the GM asked to stop\nLANE_HOLD_OK: the hand landing still runs");
    assert_eq!(passed, "");
    // a young hold (the knob): nothing where the stop passes, the last line of the block where another rule holds it
    crate::shared::env::set("LANE_HOLD_STALE_S", "4e9");
    assert_eq!(ask("LANE_WAIT_OK: the GM asked to stop"), "");
    let blocked = ask("done");
    assert!(
        blocked.contains("\"decision\":\"block\"")
            && blocked.contains("no make lane-wait of this clone runs")
    );
    assert!(blocked.contains("lane-wait\\nOr start a line of your final message with: LANE_WAIT_OK: <why not, two words or more>\\npool-idle: the lane is HELD ("));
    // a knob that is no number is the default's: stale again
    crate::shared::env::set("LANE_HOLD_STALE_S", "soon");
    assert!(ask("LANE_WAIT_OK: the GM asked to stop").contains("Release it before this turn ends"));
    crate::shared::env::unset("LANE_HOLD_STALE_S");
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

/// A lane whose open batch 464-1 awaits its tier review (its `owed` line naming `bundle`), a `make lane-wait` of the clone running.
fn owed_world(tag: &str, bundle: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, clone, proc) = lane_world(tag);
    let batch = json!({"event": "batch", "batch": "464-1", "changes": ["abcdef1"]});
    let owed = json!({"event": "owed", "batch": "464-1", "line": format!("lane: batch 464-1 waits - its tier review is owed: dispatch ONE `spec-fidelity` agent, its prompt `MODE 4, batched: read {bundle} and reply as it says`"), "review": bundle});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n{owed}\n"),
    );
    process(&proc, "12", "/x/l7r-gate\0lane\0wait\0", &clone);
    (dir, clone, proc)
}

/// The Stop's input with `message` and a transcript at `transcript`.
fn stop_in(message: &str, transcript: &Path) -> Value {
    let mut s = stop(message);
    s["transcript_path"] = json!(transcript);
    s
}

/// RED FIRST (464 T66; FR-012, "A review or fix-up check owed reaches the session at once"): while the lane's open batch awaits a
/// tier review or fix-up check this session has not dispatched, its Stop is held naming the dispatch - a lane-wait running or not -
/// and `LANE_WAIT_OK` passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.
#[test]
fn a_stop_with_a_review_dispatch_owed_and_not_made_is_held_save_the_gm_s_stop_or_the_soft_cap() {
    let bundle = "/c/.git/l7r-lane/reviews/464-1.md";
    let (dir, clone, proc) = owed_world("owed", bundle);
    let transcript = dir.join("t.jsonl");
    put(
        &transcript,
        "{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n",
    );
    let said = judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc);
    assert!(matches!(&said, Lane::Owed(line) if line.contains(bundle)));
    // the whole hook blocks the stop on it (464 T155)
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let mut event = Event {
        name: "Stop".to_owned(),
        input: stop_in("Waiting.", &transcript),
    };
    let out = run(&mut event, &[GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(
        out.contains("\"decision\":\"block\"") && out.contains("a tier review dispatch is owed")
    );
    let block = lane_refusal(&said).unwrap();
    let head = "pool-idle: a tier review dispatch is owed on the lane";
    assert!(block.starts_with(head), "{block}");
    assert!(block.contains("MODE 4, batched: read"), "{block}");
    // the lane's escape on another ground does not pass it
    let busy = "Waiting.\nLANE_WAIT_OK: the runner wakes me later";
    assert!(matches!(
        judge_lane(&stop_in(busy, &transcript), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    // a stop the GM asked for, or the soft cap's set-down, does
    for why in [
        "the GM asked to stop for tonight",
        "the soft cap fired, setting down",
    ] {
        let said = judge_lane(
            &stop_in(&format!("LANE_WAIT_OK: {why}"), &transcript),
            Some(&clone),
            &proc,
        );
        assert_eq!(said, Lane::Escaped(why.to_owned()));
    }
    // dispatched in this session: quiet
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Agent", "input": {"subagent_type": "spec-fidelity", "prompt": format!("MODE 4, batched: read {bundle} and reply as it says")}}]}});
    put(&transcript, &format!("{call}\n"));
    assert_eq!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Quiet
    );
}

/// The reply recorded (`reviewed`; a fix-up check's `fixed` or `voided` under its commit) owes no dispatch; a fix-up check's owed line
/// still owed holds as the review's does.
#[test]
fn a_recorded_reply_owes_no_dispatch_and_a_fix_up_check_owed_holds() {
    let bundle = "/c/.git/l7r-lane/reviews/464-1-check.md";
    let (_dir, clone, proc) = owed_world("check", bundle);
    let findings = clone.join(".git/l7r-lane/findings.jsonl");
    put(
        &findings,
        "{\"event\": \"reviewed\", \"batch\": \"464-1\"}\n",
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    let lane = clone.join(".git/l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&lane).unwrap();
    let check = json!({"event": "owed", "batch": "464-1", "line": "its fix-up c0ffee is owed its check", "review": bundle, "fixup": "c0ffee"});
    text.push_str(&check.to_string());
    text.push('\n');
    put(&lane, &text);
    assert!(matches!(
        judge_lane(&stop("done"), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    let fixed = "{\"event\": \"fixed\", \"batch\": \"464-1\", \"commit\": \"c0ffee\"}\n";
    put(
        &findings,
        &format!("{{\"event\": \"reviewed\", \"batch\": \"464-1\"}}\n{fixed}"),
    );
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

/// RED FIRST (464 T85): a dispatch this session's transcript does not hold - made before a resume, by another session, or by an agent
/// the session dispatched (464 T84's tier-cycle agent) - is read from the durable mark every session's event log carries: an Agent
/// call's launch line (`PostToolUse`) whose `bundle` names the owed bundle, at or after the owed line. A call refused before launch
/// (its `PreToolUse` alone), another bundle, or one made before the owed line does not count.
#[test]
fn a_dispatch_in_the_event_log_and_not_this_transcript_passes_the_owed_rule() {
    let bundle = "/c/.git/l7r-lane/reviews/464-1-fixup.md";
    let (dir, clone, proc) = owed_world("logged", bundle);
    let lane = clone.join(".git/l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap().replace(
        "\"event\":\"owed\"",
        "\"utc\":\"2026-11-30T02:06:53Z\",\"event\":\"owed\"",
    );
    put(&lane, &text);
    let transcript = dir.join("t.jsonl");
    put(&transcript, "");
    let events = crate::shared::guards::event_log_hooks::log_path(&clone, "464-x");
    let row = |t: &str, ev: &str, b: &str| {
        json!({"t": t, "sid": "other", "ev": ev, "tool": "Agent", "agent": "spec-fidelity", "bundle": b, "by": "a84"}).to_string()
    };
    let held = [
        row("2026-11-30T02:07:00.000Z", "PreToolUse", bundle),
        row(
            "2026-11-30T02:07:00.000Z",
            "PostToolUse",
            "/c/.git/l7r-lane/reviews/464-2.md",
        ),
        row("2026-11-30T01:00:00.000Z", "PostToolUse", bundle),
    ];
    put(&events, &format!("{}\n", held.join("\n")));
    assert!(matches!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Owed(_)
    ));
    let made = row(
        "2026-11-30T02:07:01.000Z",
        "PostToolUse",
        ".git/l7r-lane/reviews/464-1-fixup.md",
    );
    put(&events, &format!("{}\n{made}\n", held.join("\n")));
    assert_eq!(
        judge_lane(&stop_in("Waiting.", &transcript), Some(&clone), &proc),
        Lane::Quiet
    );
}

/// A clone whose `origin/main` last moved at `date` (its commit and its reflog entry; `None` now) and whose `develop` is one commit
/// ahead of it, the lane's log empty - develop holding only filings, as 464 T159 found - and a `/proc` with no process.
fn stalled_world(tag: &str, date: Option<&str>) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-stall-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&str]| {
        let mut c = std::process::Command::new("git");
        c.arg("-C")
            .arg(&clone)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args);
        if let Some(d) = date {
            c.env("GIT_COMMITTER_DATE", d).env("GIT_AUTHOR_DATE", d);
        }
        let out = c.output().unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &main]);
    git(&["commit", "-q", "--allow-empty", "-m", "file-staged"]);
    let develop = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/develop", &develop]);
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

/// RED FIRST (464 T160, T158's part 3): `origin/main` unmoved past the heartbeat's ceiling while `develop` is ahead of it holds the
/// coordinator's Stop, naming what the lane waits on, where no `make lane-wait` of the clone runs - even with no batch open and no
/// hand-in waiting, where the lane rule above is quiet (lane-43's 12 h; 464 T159's develop of filings only); `LANE_WAIT_OK` passes
/// it only on the GM's stop or the soft cap's set-down, never on a claim that the runners will wake the session. A wait running
/// passes it (the wait wakes the session each ceiling the stall lasts); main moved within the ceiling, or nothing ahead, is quiet.
#[test]
fn main_unmoved_past_the_ceiling_with_develop_ahead_holds_the_stop_until_a_lane_wait_runs() {
    let (_dir, clone, proc) = stalled_world("old", Some("2026-11-30T12:26:00Z"));
    let said = judge_lane(
        &stop("Handed out; the runners will wake me."),
        Some(&clone),
        &proc,
    );
    let block = lane_refusal(&said).unwrap_or_default();
    assert!(block.contains("origin/main"), "{block}");
    assert!(block.contains("has not moved for"), "{block}");
    let ahead = block.contains("develop 1 commit(s) ahead of origin/main");
    assert!(ahead, "{block}");
    assert!(block.contains("the runner is not running"), "{block}");
    let wait = block.contains(&format!("make -C {} lane-wait", clone.display()));
    assert!(wait, "{block}");
    // a claim that the runners will wake it is refused while the line stands
    let claim = "Waiting.\nLANE_WAIT_OK: the runners will wake me when the batch lands";
    let said = judge_lane(&stop(claim), Some(&clone), &proc);
    let held = lane_refusal(&said).is_some_and(|b| b.contains("has not moved for"));
    assert!(held, "{said:?}");
    // the GM's stop, or the soft cap's set-down, passes it
    let gm = "LANE_WAIT_OK: the GM asked to stop for tonight";
    assert_eq!(
        judge_lane(&stop(gm), Some(&clone), &proc),
        Lane::Escaped("the GM asked to stop for tonight".to_owned())
    );
    // a lane-wait of the clone running passes it: the wait wakes the session each ceiling
    process(&proc, "12", "/x/l7r-gate\0lane\0wait\0", &clone);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // RED FIRST (464 T170, lane-45's f80): ... and so does a `LANE_WAIT_OK` of any reason while it runs - the stop is never told to
    // start the wait that already runs
    assert_eq!(
        judge_lane(&stop(claim), Some(&clone), &proc),
        Lane::Escaped("the runners will wake me when the batch lands".to_owned())
    );
    // main moved within the ceiling: quiet
    let (_d2, fresh, proc2) = stalled_world("fresh", None);
    assert_eq!(judge_lane(&stop("done"), Some(&fresh), &proc2), Lane::Quiet);
}

/// RED FIRST (464 T168, finding f78): the Stop the stall holds SHOWS its line, so it records that ceiling's `owed` heartbeat line as
/// shown - keyed by main's tip and the ceiling's count, never taken by a reader - and the `make lane-wait` the block asks for finds
/// the ceiling said and stays quiet until the next one, where it returned at once and the next Stop was held again (two extra wakes a
/// stall). Recorded once a ceiling: a second held Stop writes no second line.
#[test]
fn a_held_stall_records_its_ceiling_as_shown_so_the_wait_it_asks_for_stays_quiet() {
    let (_dir, clone, proc) = stalled_world("shown", Some("2026-11-30T12:26:00Z"));
    let common = clone.join(".git");
    let said = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(said, Lane::Stalled { .. }), "{said:?}");
    let log = crate::shared::lane_log::lines_of(&crate::shared::lane_log::write::path(&common));
    let beats: Vec<&Value> = log.iter().filter(|l| l["why"] == "heartbeat").collect();
    assert_eq!(beats.len(), 1, "{log:?}");
    assert_eq!(beats[0]["event"], "owed");
    assert_eq!(beats[0]["shown"], true);
    let s = crate::shared::lane_wake::heartbeat::stall(
        &common,
        crate::shared::checks::now(),
        crate::shared::lane_wake::heartbeat::bound(),
    )
    .unwrap();
    assert!(s.quiet.said(&log), "{log:?}");
    // never taken: the prompt hook and the wait show nothing the block already showed
    assert!(crate::shared::lane_wake::take_unread(&common).is_empty());
    // held again with no wait running, the ceiling not written twice
    let again = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(again, Lane::Stalled { .. }), "{again:?}");
    let log = crate::shared::lane_log::lines_of(&crate::shared::lane_log::write::path(&common));
    assert_eq!(log.iter().filter(|l| l["why"] == "heartbeat").count(), 1);
}

/// The whole hook over a stall (r93: its log line was reached by no test): the Stop blocked, naming main unmoved.
#[test]
fn the_guard_blocks_a_stop_over_a_stall() {
    crate::shared::log::quiet();
    let (_dir, clone, proc) = stalled_world("run", Some("2026-11-30T12:26:00Z"));
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let mut event = Event {
        name: "Stop".to_owned(),
        input: stop("done"),
    };
    let out = run(&mut event, &[GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    let held = out.contains("\"decision\":\"block\"") && out.contains("has not moved for");
    assert!(held, "{out}");
}

/// 463 T021 (FR-008): in the develop branch layout the coordinator's tree is `<checkout>/.worktrees/coordinator`, its `.git` a FILE;
/// the lane's records are the common directory's, which the layout resolver names - never `.git` joined onto the tree. A clone
/// under no repository reads the `.git` beside it, as today.
#[test]
fn the_coordinator_s_tree_of_the_new_layout_reads_the_lane_of_the_common_directory() {
    let checkout = crate::shared::checks::testkit::new_layout("guard-pool-idle-layout", true);
    let tree = checkout.join(".worktrees/coordinator");
    let batch = json!({"event": "batch", "batch": "463-1", "changes": ["abcdef1"]});
    put(
        &checkout.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let hold = json!({"utc": "2026-11-28T19:00:00Z", "reason": "the hand landing of T21", "who": "the tree c"});
    put(&checkout.join(".git/l7r-lane/hold.json"), &hold.to_string());
    let proc = checkout.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    assert!(matches!(
        judge_lane(&stop("done"), Some(&tree), &proc),
        Lane::Held { why, .. } if why == "batch 463-1 is open"
    ));
    assert!(matches!(
        judge_hold(&stop("done"), Some(&tree), HELD_AT + 754.0, 1800.0),
        Hold::Named(l) if l.contains("the hand landing of T21")
    ));
    let nowhere = Path::new("/no/such/clone");
    assert_eq!(judge_lane(&stop("done"), Some(nowhere), &proc), Lane::Quiet);
    assert_eq!(
        judge_hold(&stop("done"), Some(nowhere), HELD_AT, 1800.0),
        Hold::Quiet
    );
}

/// RED FIRST (468 T78): a session the lane's runner started (its environment marker set) is not the coordinator - the Stop that
/// would hold the coordinator over the owed dispatch passes it, as it passes a subagent.
#[test]
fn a_session_the_lane_s_runner_started_is_never_held() {
    let bundle = "/c/.git/l7r-lane/reviews/468-1.md";
    let (dir, clone, proc) = owed_world("runner-agent", bundle);
    let transcript = dir.join("t.jsonl");
    put(
        &transcript,
        "{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n",
    );
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let stop = |event_input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: event_input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    assert!(stop(stop_in("Waiting.", &transcript)).contains("\"decision\":\"block\""));
    crate::shared::env::set(crate::shared::lane_wake::agent::ENV, "468-1");
    let out = stop(stop_in("Waiting.", &transcript));
    crate::shared::env::unset(crate::shared::lane_wake::agent::ENV);
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!out.contains("\"decision\":\"block\""), "{out}");
}

/// 477 T269: the handover rule's restart half is retired (the GM chose autocompact, so the session never `/clear`s) - a coordinator's
/// Stop at 250k tokens, the old threshold's 200k long past, is held by no handover rule, paused or not, and is still noted for
/// `make coordinator-handover`; a `SessionStart` after `/clear` is handed no handover file.
#[test]
fn a_coordinator_stop_past_200k_is_held_by_no_handover_rule_and_still_noted() {
    crate::shared::log::quiet();
    let (dir, clone) = world("handover", "");
    let transcript = dir.join("t.jsonl");
    let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": 250_000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0}}});
    put(&transcript, &format!("{row}\n"));
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |name: &str, input: Value| {
        let mut event = Event {
            name: name.to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "transcript_path": transcript, "last_assistant_message": "done"});
    let common = clone.join(".git");
    let unpaused = ask("Stop", stop.clone());
    let seen = crate::shared::handover::seen(&common);
    crate::shared::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    let paused = ask("Stop", stop);
    // a handover written just now, as the old /clear hand-off took it
    let file = dir.join("20261204T100000Z.md");
    put(&file, "# handover");
    let line = json!({"session": "s1", "tokens": 250_000, "file": file});
    crate::shared::handover::logged(&common, &line).unwrap();
    let start = json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"});
    let started = ask("SessionStart", start);
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert_eq!(unpaused, "");
    assert_eq!(paused, "");
    assert_eq!(
        seen.map(|s| (s.session, s.tokens)),
        Some(("s1".to_owned(), 250_000))
    );
    assert_eq!(started, "");
}

/// 470 T88: the handover rule's session tree is the work tree its `cwd` stands in - from a subdirectory too - and none for an
/// empty `cwd` or one with no `.git` above it.
#[test]
fn the_sessions_own_tree_is_the_work_tree_its_cwd_stands_in() {
    let dir = TempDir::new("guard-pool-idle-own-tree");
    let tree = dir.join("coordinator");
    put(&tree.join(".git"), "gitdir: /x\n");
    let sub = tree.join("rust/guard");
    std::fs::create_dir_all(&sub).unwrap();
    assert_eq!(super::own_tree(&sub.display().to_string()), Some(tree));
    assert_eq!(super::own_tree(""), None);
    assert_eq!(super::own_tree("/proc/self"), None);
}

// GUARD_EDIT_OK: feature 470 T108 - the handout's refused base holds no Stop, its own module (the file-scale bar)
mod base;
// GUARD_EDIT_OK: feature 470 T140 - the Stop passed where the handout would refuse every pick, its own module (the file-scale bar)
mod full;
// GUARD_EDIT_OK: feature 470 T151 - a SCHED_OK passes its own Stop alone and writes no hold, its own module (the file-scale bar)
mod sched;
// GUARD_EDIT_OK: feature 470 T133 - POOL_IDLE_OK over a standing undecided pick is held, its own module (the file-scale bar)
mod undecided;
// GUARD_EDIT_OK: feature 477 T133 - every take refused for the clone's own commits holds no Stop, its own module (the file-scale bar)
mod unfiled;
// GUARD_EDIT_OK: feature 470 T157 - the Stop asks the handout's own refusal: the yield to an owed repair, its own module
mod yields;
// GUARD_EDIT_OK: feature 470 T160 - the Stop walks the ranked work to the first pick the handout serves, its own module
mod walk;
// GUARD_EDIT_OK: feature 477 T253 - a running make builder-brief passes the pool rule, its own module (the file-scale bar)
mod briefing;
// GUARD_EDIT_OK: 477 T346 - no tree free: the pool rule quiet before its reads, its own module (the file-scale bar)
mod free;
// GUARD_EDIT_OK: feature 477 T344 - the run list's Stop cases, their own module (the file-scale bar)
mod run;
// GUARD_EDIT_OK: feature 477 T385 - the Stop over open owed items with no wake source, its own module (the file-scale bar)
mod unwoken;
// GUARD_EDIT_OK: feature 477 T494 - a running watchdog passes the lane rule's Held and runner-less Stalled holds, its own module
mod watched;

/// 468 T140: under the pool's pause (`make pool-pause`) the coordinator's Stop over a free tree and a READY entry says nothing (an open
/// batch still holds it, 477 T400); a subagent's stop reads no pause; the resume holds it again.
// GUARD_EDIT_OK: feature 477 T400 - the pause test's doc names the open batch case
#[test]
fn the_pools_pause_silences_the_stop() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("pause", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let common = clone.join(".git");
    crate::shared::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    assert_eq!(ask(stop("done")), "");
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(ask(sub), "");
    // GUARD_EDIT_OK: feature 477 T400 - an open batch still holds the paused Stop, naming the wait and no handout
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{batch}\n"));
    let lane = ask(stop("done"));
    let waits = lane.contains("lane-wait") && !lane.contains("builder-brief");
    assert!(waits, "{lane}");
    crate::shared::pool_hold::resume(&common).unwrap();
    assert!(ask(stop("done")).contains("make builder-brief T=T3"));
    crate::shared::env::unset("POOL_IDLE_ROOT");
}
