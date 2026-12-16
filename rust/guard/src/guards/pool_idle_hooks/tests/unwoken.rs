// RED FIRST (477 T385; the GM, 2026-12-11, 477 request.md: the coordinator sat idle for hours with work owed): the coordinator's
// Stop over an open item of the owed list, with nothing to wake the session - no `make lane-wait` of its clone, no agent or
// background task of its own still running - is held naming the wait; each wake source, a done list, a subagent and the lane's
// escape pass it.
// GUARD_EDIT_OK: feature 477 T385 - adding an operation: the Stop held over open owed items with no wake source, its cases

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{process, put, stop};
use crate::guards::pool_idle_hooks::{judge_lane, lane_refusal, Lane};
use crate::shared::tempdir::TempDir;

// An owed list's row: its note, its trigger and its state.
fn row(note: &str, when: &str, state: &str) -> String {
    json!({"utc": "2026-12-11T07:00:00Z", "at": 0, "note": note, "when": when, "state": state})
        .to_string()
}

// A clone (no pool, its lane quiet) whose owed list holds `rows`, and a `/proc` with no process.
fn owed_world(tag: &str, rows: &[String]) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-unwoken-{tag}"));
    let clone = dir.join("c");
    put(
        &clone.join(".git/l7r-owed.jsonl"),
        &(rows.join("\n") + "\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    (dir, clone, proc)
}

fn stop_in(message: &str, transcript: &Path) -> Value {
    let mut s = stop(message);
    s["transcript_path"] = json!(transcript);
    s
}

// 477 request.md's case: owed #234 waiting on 477 T384's line reaching develop, an event the hook cannot see come, and no wait
// running - the old rule said nothing (Quiet).
// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn an_open_owed_item_with_nothing_to_wake_the_session_holds_the_stop_naming_the_wait() {
    let rows = [
        row("closed earlier", "2026-12-10", "done"),
        row(
            "land 477 T384's repair",
            "477 T384's line reaching develop",
            "open",
        ),
    ];
    let (_dir, clone, proc) = owed_world("held", &rows);
    let said = judge_lane(&stop("Waiting on T384."), Some(&clone), &proc);
    let block = lane_refusal(&said).unwrap_or_default();
    assert!(block.contains("#2"), "{said:?}");
    assert!(!block.contains("#1"), "{block}");
    let wait = format!("make -C {} watchdog", clone.display());
    assert!(block.contains(&wait), "{block}");
    assert!(block.contains("run_in_background: true"), "{block}");
    assert!(block.contains("LANE_WAIT_OK"), "{block}");
}

// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_lane_wait_a_running_agent_a_done_list_a_subagent_and_the_escape_pass() {
    let rows = [row(
        "land 477 T384's repair",
        "T384 reaches develop",
        "open",
    )];
    let (dir, clone, proc) = owed_world("pass", &rows);
    // a running agent of the session wakes it when it ends
    let transcript = dir.join("session.jsonl");
    put(&transcript, "{\"toolUseResult\": {\"agentId\": \"b1\"}}\n");
    let busy = judge_lane(&stop_in("done", &transcript), Some(&clone), &proc);
    assert_eq!(busy, Lane::Quiet);
    // its notice ended it: nothing wakes the session again
    let ended = "{\"toolUseResult\": {\"agentId\": \"b1\"}}\n<task-notification><task-id>b1</task-id></task-notification>\n";
    put(&transcript, ended);
    let idle = judge_lane(&stop_in("done", &transcript), Some(&clone), &proc);
    assert!(lane_refusal(&idle).is_some(), "{idle:?}");
    // a subagent's stop, and the lane's escape with a reason
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(judge_lane(&sub, Some(&clone), &proc), Lane::Quiet);
    let why = "LANE_WAIT_OK: the GM's prompt will wake this session";
    assert_eq!(
        judge_lane(&stop(why), Some(&clone), &proc),
        Lane::Escaped("the GM's prompt will wake this session".to_owned())
    );
    // a lane-wait of the clone running wakes it
    process(&proc, "12", "make\0-C\0/c\0lane-wait\0", &clone);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // every item done: nothing owed, quiet with no wait
    let (_d2, done, proc2) = owed_world("done", &[row("x", "y", "done")]);
    assert_eq!(judge_lane(&stop("done"), Some(&done), &proc2), Lane::Quiet);
    // no list at all
    let (_d3, none, proc3) = owed_world("none", &[]);
    std::fs::remove_file(none.join(".git/l7r-owed.jsonl")).unwrap();
    assert_eq!(judge_lane(&stop("done"), Some(&none), &proc3), Lane::Quiet);
}

// GUARD_EDIT_OK: feature 477 T398 - the watchdog named as the owed list's wake source, its case
// RED FIRST (477 T398; the GM, 2026-12-12, RN-188): a `make watchdog` of the clone running - its lock held - wakes the session when
// it finds it idle over work, so it is a wake source as a lane-wait is, and the block names it as the other start.
// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_running_watchdog_is_a_wake_source_and_the_block_names_it() {
    let rows = [row("land a repair", "T384 reaches develop", "open")];
    let (_dir, clone, proc) = owed_world("watchdog", &rows);
    let held = judge_lane(&stop("done"), Some(&clone), &proc);
    let block = lane_refusal(&held).unwrap_or_default();
    let watch = format!("make -C {} watchdog", clone.display());
    assert!(block.contains(&watch), "{block}");
    let lock = clone.join(".git").join(crate::shared::lane_wake::DIR);
    let lock = lock.join(crate::shared::lane_wake::WATCHDOG_LOCK);
    let _held = crate::shared::tool::flock_within(&lock, 5.0)
        .unwrap()
        .unwrap();
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

// The whole hook over an unwoken Stop (lane-411's r458: its log line was reached by no test): the Stop blocked, naming the wait.
// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_guard_blocks_a_stop_over_an_open_owed_item_with_nothing_to_wake_it() {
    crate::shared::log::quiet();
    let rows = [row("land a repair", "its line reaching develop", "open")];
    let (_dir, clone, proc) = owed_world("run", &rows);
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let mut event = crate::protocol::Event {
        name: "Stop".to_owned(),
        input: stop("done"),
    };
    let out = crate::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    let held = out.contains("\"decision\":\"block\"") && out.contains("watchdog");
    assert!(held, "{out}");
}

// The whole hook's answer to `input`, a Stop of the clone `clone` with `/proc` at `proc`.
fn guard_says(clone: &Path, proc: &Path, input: Value) -> String {
    crate::shared::env::set("POOL_IDLE_ROOT", clone);
    crate::shared::env::set("POOL_IDLE_PROC", proc);
    let mut event = crate::protocol::Event {
        name: "Stop".to_owned(),
        input,
    };
    let out = crate::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_PROC");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    out
}

// GUARD_EDIT_OK: feature 477 T400 - the pool's pause no longer silences the wake rules: its cases
// RED FIRST (477 T400; 477-T399.md: all 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused under the soft
// cap's pause before this rule was asked): under the pool's pause an open owed item with nothing to wake the session still holds
// the Stop naming the wait; a rightly paused session - the GM stopped the run, nothing owed - is not held, and the lane's escape
// naming his stop passes the held one.
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_pools_pause_does_not_silence_an_open_owed_item_with_nothing_to_wake_the_session() {
    crate::shared::log::quiet();
    let rows = [row("land 477 T397", "T397 reaches develop", "open")];
    let (_dir, clone, proc) = owed_world("paused", &rows);
    let common = clone.join(".git");
    let cap = "the weekly soft cap (60%) is reached; Eli raises it with usage_cap.py cap <N>";
    crate::shared::pool_hold::pause(&common, cap, "t").unwrap();
    let out = guard_says(&clone, &proc, stop("done"));
    let held = out.contains("\"decision\":\"block\"") && out.contains("watchdog");
    assert!(held, "{out}");
    let gm = "LANE_WAIT_OK: the GM stopped the run";
    assert_eq!(guard_says(&clone, &proc, stop(gm)), "");
    // the GM stopped the run and nothing is owed: nothing said
    let (_d2, done, proc2) = owed_world("paused-done", &[row("x", "y", "done")]);
    crate::shared::pool_hold::pause(&done.join(".git"), "the GM stopped the run", "t").unwrap();
    assert_eq!(guard_says(&done, &proc2, stop("done")), "");
}

// GUARD_EDIT_OK: feature 477 T401 - the soft cap's pause lifted at the coordinator's Stop, said once
// RED FIRST (477 T401): the coordinator's Stop under a soft cap's pause says nothing while the cap stands at the figure it was made
// at; once the cap is raised above it the Stop takes the pause out and says so, once, and the GM's own pause is never lifted.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_soft_cap_pause_is_lifted_at_the_stop_once_the_cap_passes_its_usage() {
    crate::shared::log::quiet();
    let (dir, clone, proc) = owed_world("soft-cap", &[row("x", "y", "done")]);
    let common = clone.join(".git");
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    let cap = |n: u32| {
        let v = serde_json::json!({"acct": {"cap": n}});
        std::fs::write(caps.join("caps.json"), v.to_string()).unwrap();
    };
    crate::shared::env::set("USAGE_CAP_DIR", &caps);
    let z = crate::shared::pool_hold::Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: "2026-12-10T00:18:39Z".to_owned(),
        soft_cap: Some(crate::shared::pool_hold::soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
        }),
    };
    crate::shared::pool_hold::pause_as(&common, &z).unwrap();
    cap(60);
    assert_eq!(guard_says(&clone, &proc, stop("done")), "");
    cap(85);
    let out = guard_says(&clone, &proc, stop("done"));
    assert!(out.contains("pause lifted (the cap now 85%)"), "{out}");
    assert!(crate::shared::pool_hold::paused(&common).is_none());
    assert!(!guard_says(&clone, &proc, stop("done")).contains("pause lifted"));
    // the GM's own pause stands whatever the cap
    crate::shared::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    assert_eq!(guard_says(&clone, &proc, stop("done")), "");
    assert!(crate::shared::pool_hold::paused(&common).is_some());
    crate::shared::env::unset("USAGE_CAP_DIR");
}

// GUARD_EDIT_OK: feature 477 T488 - the watchdog named first, the session's one standing wake source, its case
// RED FIRST (477 T488, owed #251): the block named `make lane-wait` first and the watchdog after it, so the coordinator started
// the wait alone and the watchdog stood unstarted from 477 T398's landing to 2026-12-13 ~14:30Z; the watchdog is named first.
// RED FIRST (477 T548): and alone - the watchdog runs the wait's own step, so a lane-wait beside it only wakes the session twice;
// the lane rule's `Held` and `Stalled` blocks name it alone too.
// GUARD_EDIT_OK: feature 477 T548 - one wake-up a session: every lane-rule block names the watchdog alone
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_lane_rule_s_blocks_name_the_watchdog_alone() {
    let rows = [row("land a repair", "T384 reaches develop", "open")];
    let (_dir, clone, proc) = owed_world("first", &rows);
    let block = lane_refusal(&judge_lane(&stop("done"), Some(&clone), &proc)).unwrap_or_default();
    let watch = format!("make -C {} watchdog", clone.display());
    let alone = |block: &str| block.contains(&watch) && !block.contains("lane-wait");
    assert!(alone(&block), "{block}");
    let held = Lane::Held {
        why: "batch 477-1 is open".to_owned(),
        clone: clone.clone(),
    };
    let stalled = Lane::Stalled {
        line: "lane: origin/main has not moved".to_owned(),
        clone: clone.clone(),
    };
    for lane in [held, stalled] {
        let block = lane_refusal(&lane).unwrap_or_default();
        assert!(alone(&block), "{block}");
    }
}
