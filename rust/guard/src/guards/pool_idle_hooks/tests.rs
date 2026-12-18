// `pool-idle-hooks` (feature 451 T313): the coordinator's Stop held by the lane, its owed dispatch, its stall and its hold, and
// each case where it must not be - a subagent, no clone, a running wait, the escapes - passing; the pool rule's demand, retired by
// 477 T633, is `retired`'s.
// GUARD_EDIT_OK: feature 477 T633 - the tests' doc: the pool rule's cases gone with it

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{hold_refusal, judge_hold, judge_lane, lane_refusal, Hold, Lane, GUARD};
use crate::protocol::{run, Event};
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone whose pool has one tree held (451 T5) and one free, and whose feature 451 queues `queue`.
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

// A clone (no pool) whose lane's log holds an open batch, and a `/proc` with no process.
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

// A process of the fake `/proc`: its argv and working directory.
fn process(proc: &Path, pid: &str, argv: &str, cwd: &Path) {
    let at = proc.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv).unwrap();
    let link = at.join("cwd");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(cwd, &link).unwrap();
}

// RED FIRST (461 T21, D9): the coordinator's stop while the lane holds an open batch and no `make lane-wait` of its clone runs is
// held with the one command; the wait running (its `make`, or `l7r-gate lane wait` itself) in the clone quiets it, one elsewhere
// or a process that is no wait does not.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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
    let want = format!("pool-idle: batch 461-1 is open on the lane, and no watchdog of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} watchdog\nOr start a line of your final message with: LANE_WAIT_OK: <why not, two words or more>\n", clone.display());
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

// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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

// GUARD_EDIT_OK: feature 477 T633 - a free tree and a READY pick beside an open batch: the lane's block alone, no pick named
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_free_tree_beside_an_open_batch_holds_the_stop_for_the_lane_alone() {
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
    let lane = ask("done");
    assert!(!lane.contains("builder-brief") && lane.contains("watchdog"));
    assert!(ask("LANE_WAIT_OK:").contains("LANE_WAIT_OK with no reason"));
    assert_eq!(ask("LANE_WAIT_OK: the GM asked to stop"), "");
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

// 2026-11-28T19:00:00Z, the hold's time in these tests, in seconds since the epoch.
const HELD_AT: f64 = 1_795_892_400.0;

// A real repository (no pool) whose lane is held since [`HELD_AT`], with `waiting` hand-ins queued under the hold.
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
// RED FIRST (461 T152): a standing hold carries ONE line - its age, holder, reason, the hand-ins waiting and the release command -
// for another rule's block, and holds no stop while it is young or nothing waits under it.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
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
// RED FIRST (461 T152): hand-ins waiting under a hold past the bound hold the stop with the release command; the escape with its
// reason passes it, the hold still named, and the escape bare is held with its form.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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
    assert!(both.contains("watchdog") && both.contains("Release it before this turn ends"));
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
            && blocked.contains("no watchdog of this clone runs")
    );
    assert!(blocked.contains("watchdog\\nOr start a line of your final message with: LANE_WAIT_OK: <why not, two words or more>\\npool-idle: the lane is HELD ("));
    // a knob that is no number is the default's: stale again
    crate::shared::env::set("LANE_HOLD_STALE_S", "soon");
    assert!(ask("LANE_WAIT_OK: the GM asked to stop").contains("Release it before this turn ends"));
    crate::shared::env::unset("LANE_HOLD_STALE_S");
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}

// A lane whose open batch 464-1 awaits its tier review (its `owed` line naming `bundle`), a `make lane-wait` of the clone running.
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

// The Stop's input with `message` and a transcript at `transcript`.
fn stop_in(message: &str, transcript: &Path) -> Value {
    let mut s = stop(message);
    s["transcript_path"] = json!(transcript);
    s
}

// RED FIRST (464 T66; FR-012, "A review or fix-up check owed reaches the session at once"): while the lane's open batch awaits a
// tier review or fix-up check this session has not dispatched, its Stop is held naming the dispatch - a lane-wait running or not -
// and `LANE_WAIT_OK` passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// The reply recorded (`reviewed`; a fix-up check's `fixed` or `voided` under its commit) owes no dispatch; a fix-up check's owed line
// still owed holds as the review's does.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// RED FIRST (464 T85): a dispatch this session's transcript does not hold - made before a resume, by another session, or by an agent
// the session dispatched (464 T84's tier-cycle agent) - is read from the durable mark every session's event log carries: an Agent
// call's launch line (`PostToolUse`) whose `bundle` names the owed bundle, at or after the owed line. A call refused before launch
// (its `PreToolUse` alone), another bundle, or one made before the owed line does not count.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// GUARD_EDIT_OK: feature 477 T744 - the stalled world's work is staging's lead over develop
// A clone whose `origin/main` and `develop` last moved at `date` (their commits and reflog entries; `None` now), `develop` one
// commit ahead of main, and whose `staging` is one commit ahead of `develop` made then (a promotion not taken, 477 T744), the lane's
// log empty, and a `/proc` with no process.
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
    git(&["commit", "-q", "--allow-empty", "-m", "validated"]);
    let staging = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/staging", &staging]);
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

// RED FIRST (464 T160, T158's part 3; against `develop` since 477 T744): the lane's work kept from `develop` past the heartbeat's
// ceiling - here `staging` ahead of it - holds the coordinator's Stop, naming what the lane waits on, where no `make lane-wait` of
// the clone runs - even with no batch open and no hand-in waiting, where the lane rule above is quiet (lane-43's 12 h);
// `LANE_WAIT_OK` passes it only on the GM's stop or the soft cap's set-down, never on a claim that the runners will wake the
// session. A wait running passes it (the wait wakes the session each ceiling the stall lasts); work within the ceiling, or nothing
// ahead of `develop` though `origin/main` stands still behind it (477 T744), is quiet.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn work_kept_from_develop_past_the_ceiling_holds_the_stop_until_a_lane_wait_runs() {
    let (_dir, clone, proc) = stalled_world("old", Some("2026-11-30T12:26:00Z"));
    let said = judge_lane(
        &stop("Handed out; the runners will wake me."),
        Some(&clone),
        &proc,
    );
    let block = lane_refusal(&said).unwrap_or_default();
    assert!(block.contains("to reach develop"), "{block}");
    assert!(block.contains("has waited"), "{block}");
    let ahead = block.contains("staging 1 commit(s) ahead of develop");
    assert!(ahead, "{block}");
    assert!(block.contains("the runner is not running"), "{block}");
    let wait = block.contains(&format!("make -C {} watchdog", clone.display()));
    assert!(wait, "{block}");
    // a claim that the runners will wake it is refused while the line stands
    let claim = "Waiting.\nLANE_WAIT_OK: the runners will wake me when the batch lands";
    let said = judge_lane(&stop(claim), Some(&clone), &proc);
    let held = lane_refusal(&said).is_some_and(|b| b.contains("has waited"));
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
    // work made within the ceiling: quiet
    let (_d2, fresh, proc2) = stalled_world("fresh", None);
    assert_eq!(judge_lane(&stop("done"), Some(&fresh), &proc2), Lane::Quiet);
    // 477 T744: staging taken - origin/main long unmoved behind a develop ahead of it holds nothing
    let (_d3, level, proc3) = stalled_world("level", Some("2026-11-30T12:26:00Z"));
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&level)
        .args(["update-ref", "refs/heads/staging", "refs/heads/develop"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(judge_lane(&stop("done"), Some(&level), &proc3), Lane::Quiet);
}

// RED FIRST (464 T168, finding f78): the Stop the stall holds SHOWS its line, so it records that ceiling's `owed` heartbeat line as
// shown - keyed by the clock's start and the ceiling's count (477 T744; main's tip before), never taken by a reader - and the `make lane-wait` the block asks for finds
// the ceiling said and stays quiet until the next one, where it returned at once and the next Stop was held again (two extra wakes a
// stall). Recorded once a ceiling: a second held Stop writes no second line.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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

// The whole hook over a stall (r93: its log line was reached by no test): the Stop blocked, naming the work kept from develop.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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
    let held = out.contains("\"decision\":\"block\"") && out.contains("has waited");
    assert!(held, "{out}");
}

// 463 T021 (FR-008): in the develop branch layout the coordinator's tree is `<checkout>/.worktrees/coordinator`, its `.git` a FILE;
// the lane's records are the common directory's, which the layout resolver names - never `.git` joined onto the tree. A clone
// under no repository reads the `.git` beside it, as today.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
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

// RED FIRST (468 T78): a session the lane's runner started (its environment marker set) is not the coordinator - the Stop that
// would hold the coordinator over the owed dispatch passes it, as it passes a subagent.
// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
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

// 477 T269: the handover rule's restart half is retired (the GM chose autocompact, so the session never `/clear`s) - a coordinator's
// Stop at 250k tokens, the old threshold's 200k long past, is held by no handover rule, paused or not, and is still noted for
// `make coordinator-handover`; a `SessionStart` after `/clear` is handed no handover file.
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

// 470 T88: the handover rule's session tree is the work tree its `cwd` stands in - from a subdirectory too - and none for an
// empty `cwd` or one with no `.git` above it.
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

// GUARD_EDIT_OK: feature 477 T385 - the Stop over open owed items with no wake source, its own module (the file-scale bar)
mod unwoken;
// GUARD_EDIT_OK: feature 477 T494 - a running watchdog passes the lane rule's Held and runner-less Stalled holds, its own module
mod watched;
// GUARD_EDIT_OK: feature 485 T143 - the pool's pause and the Stop, its own module (the file-scale bar)
mod pause;
// GUARD_EDIT_OK: feature 477 T633 - the pool rule's Stop demand retired, its red-first test
mod retired;
