// The coordinator's Stop over an open item of the owed list, with nothing to wake the session - no `make lane-wait` or watchdog
// of its clone, no agent or background task of its own still running - is held, naming the watchdog. Without this hold the
// session can sit idle for hours with work owed. Each wake source, a done list, a subagent and the lane's escape pass it.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{process, put, stop};
use crate::guards::pool_idle_hooks::{judge_lane, lane_refusal, Lane};
use karo_os::tempdir::TempDir;

// An owed list's row: its note, its trigger and its state.
fn row(note: &str, when: &str, state: &str) -> String {
    json!({"utc": "2026-12-11T07:00:00Z", "at": 0, "note": note, "when": when, "state": state})
        .to_string()
}

// A clone (no pool, its lane quiet) whose owed list holds `rows`, and a `/proc` with no process.
fn owed_world(tag: &str, rows: &[String]) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-pool-idle-unwoken-{tag}"));
    // the clone is no repository: git in memory answers so, with no process started
    karo_os::testkit::git::run(&dir.join(".held").to_string_lossy(), &["init", "-q"]);
    let clone = dir.join("c");
    put(
        &clone.join(".git/karo-owed.jsonl"),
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

// An owed item that waits on an event the hook cannot see come, a line reaching `develop`, with no wait running.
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
    std::fs::remove_file(none.join(".git/karo-owed.jsonl")).unwrap();
    assert_eq!(judge_lane(&stop("done"), Some(&none), &proc3), Lane::Quiet);
}

// A `make watchdog` of the clone running, its lock held, wakes the session when it finds it idle over work, so it is a wake
// source as a lane-wait is, and the block names it as the one to start.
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
    let lock = clone.join(".git").join(karo_text::names::LANE_DIR);
    let lock = lock.join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let _held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
}

// The whole hook over an unwoken Stop: the Stop is blocked, naming the watchdog.
// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_guard_blocks_a_stop_over_an_open_owed_item_with_nothing_to_wake_it() {
    karo_os::log::quiet();
    let rows = [row("land a repair", "its line reaching develop", "open")];
    let (_dir, clone, proc) = owed_world("run", &rows);
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    karo_text::env::set("POOL_IDLE_PROC", &proc);
    let mut event = karo_hooks::protocol::Event {
        name: "Stop".to_owned(),
        input: stop("done"),
    };
    let out =
        karo_hooks::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
    let held = out.contains("\"decision\":\"block\"") && out.contains("watchdog");
    assert!(held, "{out}");
}

// The whole hook's answer to `input`, a Stop of the clone `clone` with `/proc` at `proc`.
fn guard_says(clone: &Path, proc: &Path, input: Value) -> String {
    karo_text::env::set("POOL_IDLE_ROOT", clone);
    karo_text::env::set("POOL_IDLE_PROC", proc);
    let mut event = karo_hooks::protocol::Event {
        name: "Stop".to_owned(),
        input,
    };
    let out =
        karo_hooks::protocol::run(&mut event, &[crate::guards::pool_idle_hooks::GUARD]).stdout;
    karo_text::env::unset("POOL_IDLE_PROC");
    karo_text::env::unset("POOL_IDLE_ROOT");
    out
}

// Under the pool's pause an open owed item with nothing to wake the session still holds the Stop. A rightly paused session - the
// GM stopped the run, nothing owed - is not held, and the lane's escape that names his stop passes the held one.
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_pools_pause_does_not_silence_an_open_owed_item_with_nothing_to_wake_the_session() {
    karo_os::log::quiet();
    let rows = [row("land 477 T397", "T397 reaches develop", "open")];
    let (_dir, clone, proc) = owed_world("paused", &rows);
    let common = clone.join(".git");
    let cap = "the weekly soft cap (60%) is reached; Eli raises it with usage_cap.py cap <N>";
    karo_lane::pool_hold::pause(&common, cap, "t").unwrap();
    let out = guard_says(&clone, &proc, stop("done"));
    let held = out.contains("\"decision\":\"block\"") && out.contains("watchdog");
    assert!(held, "{out}");
    let gm = "LANE_WAIT_OK: the GM stopped the run";
    assert_eq!(guard_says(&clone, &proc, stop(gm)), "");
    // the GM stopped the run and nothing is owed: nothing said
    let (_d2, done, proc2) = owed_world("paused-done", &[row("x", "y", "done")]);
    karo_lane::pool_hold::pause(&done.join(".git"), "the GM stopped the run", "t").unwrap();
    assert_eq!(guard_says(&done, &proc2, stop("done")), "");
}

// The coordinator's Stop under a soft cap's pause says nothing while the cap is not above the usage the pause was made at. Once
// the cap is raised above that, or the week has reset, the Stop takes the pause out and says so, once. The GM's own pause is never lifted.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_soft_cap_pause_is_lifted_at_the_stop_once_the_cap_passes_its_usage() {
    karo_os::log::quiet();
    let (dir, clone, proc) = owed_world("soft-cap", &[row("x", "y", "done")]);
    let common = clone.join(".git");
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    let cap = |n: u32| {
        let v = serde_json::json!({"acct": {"cap": n}});
        std::fs::write(caps.join("caps.json"), v.to_string()).unwrap();
    };
    karo_text::env::set("USAGE_CAP_DIR", &caps);
    let z = karo_lane::pool_hold::Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: "2026-12-10T00:18:39Z".to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
            resets: None,
        }),
    };
    karo_lane::pool_hold::pause_as(&common, &z).unwrap();
    cap(60);
    assert_eq!(guard_says(&clone, &proc, stop("done")), "");
    cap(85);
    let out = guard_says(&clone, &proc, stop("done"));
    assert!(out.contains("pause lifted (the cap now 85%)"), "{out}");
    assert!(karo_lane::pool_hold::paused(&common).is_none());
    assert!(!guard_says(&clone, &proc, stop("done")).contains("pause lifted"));
    // its week reset: lifted at the cap it was made at, said once
    cap(60);
    let mut dated = z.clone();
    dated.soft_cap.as_mut().unwrap().resets = Some(1000.0);
    karo_lane::pool_hold::pause_as(&common, &dated).unwrap();
    let out = guard_says(&clone, &proc, stop("done"));
    let reset = "pause lifted (the account's week has reset)";
    assert!(out.contains(reset), "{out}");
    assert!(!guard_says(&clone, &proc, stop("done")).contains("pause lifted"));
    // the GM's own pause stands whatever the cap
    karo_lane::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    assert_eq!(guard_says(&clone, &proc, stop("done")), "");
    assert!(karo_lane::pool_hold::paused(&common).is_some());
    karo_text::env::unset("USAGE_CAP_DIR");
}

// Every block of the lane rule that asks for something to wake the session names the watchdog alone. It takes the wait's own
// steps, so a lane-wait beside it would only wake the session twice; and a block that named the wait too would let the session
// start that alone and leave the watchdog down.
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
