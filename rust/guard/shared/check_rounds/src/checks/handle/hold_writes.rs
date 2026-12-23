// What a call under a plan hold writes to the check state (451 T387): a Bash `true` wrote the whole 3.0 MB `checks-open.json`
// twice - its snapshot at the `PreToolUse`, its removal at the `PostToolUse` - 97 to 118 ms of CPU a call (T373's lever E). The state
// is saved now only where the call changed it; the hold still puts back held text a command overwrote.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

use serde_json::{json, Value};

use super::handle;
use crate::checks::store::holds_path;
use crate::checks::{load, locked, save};
use l7r_base::testkit::clone_at;

const PLAN: &str = "# p\n\n## T01 x\n\nbody long enough to hold\n\n## T02 y\n\nother\n";

fn state_file(root: &Path) -> std::path::PathBuf {
    root.join(".git/checks-open.json")
}

fn holds_file(root: &Path) -> std::path::PathBuf {
    holds_path(&state_file(root))
}

// The state's and the holds' inodes: `save` writes a temporary and renames it, so a save is a new inode.
fn inode(root: &Path) -> [u64; 2] {
    [state_file(root), holds_file(root)].map(|p| std::fs::metadata(p).unwrap().ino())
}

fn held(tag: &str) -> l7r_base::tempdir::Held<std::path::PathBuf> {
    l7r_base::log::quiet();
    let root = clone_at(tag);
    std::fs::create_dir_all(root.join("specs/900-a")).unwrap();
    std::fs::write(root.join("specs/900-a/plan.md"), PLAN).unwrap();
    let hold = json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1000.0, "state": "running", "aid": "agh",
        "root": root.to_string_lossy()});
    save(&holds_file(&root), &json!({"plan_holds": {"h": hold}})).unwrap();
    let state = json!({"feature": "999-x", "dispatches": {}});
    save(&state_file(&root), &state).unwrap();
    root
}

fn bash(root: &Path, tid: &str) -> Value {
    json!({"cwd": root, "tool_name": "Bash", "tool_use_id": tid, "tool_input": {"command": "true"}})
}

fn plan(root: &Path) -> String {
    std::fs::read_to_string(root.join("specs/900-a/plan.md")).unwrap()
}

#[test]
fn a_bash_true_during_a_hold_writes_nothing() {
    let root = held("hold-writes");
    // the hold's first call keeps the held text: one write
    assert_eq!(handle("edit", &bash(&root, "b1"), Some(1000.0)), "");
    assert_eq!(handle("after", &bash(&root, "b1"), Some(1000.0)), "");
    let first = inode(&root);
    for tid in ["b2", "b3"] {
        assert_eq!(handle("edit", &bash(&root, tid), Some(1001.0)), "");
        assert_eq!(handle("after", &bash(&root, tid), Some(1001.0)), "");
    }
    assert_eq!(inode(&root), first);
}

// Would catch a call that changes no held text waiting on another's lock (502 T44): with the state's and the holds' locks both held, a
// call in the held tree and one in another tree each start and end, a page's edit is judged, and an Agent call no check names is
// sent, launched and returned.
#[test]
fn a_call_that_changes_nothing_kept_takes_no_lock() {
    let root = held("hold-lock-free");
    let other = held("hold-lock-other");
    assert_eq!(handle("edit", &bash(&root, "b1"), Some(1000.0)), "");
    let mut away = bash(&root, "b2");
    away["tool_input"]["command"] = json!(format!("cd {} && true", other.display()));
    let edit = json!({"cwd": &*root, "tool_name": "Edit", "tool_input": {"file_path": "research/questions/0105-x.html", "old_string": "a", "new_string": "b"}});
    let agent = json!({"cwd": &*root, "tool_name": "Agent", "tool_use_id": "x1", "agent_id": "agx", "tool_input": {"subagent_type": "Explore"},
        "tool_response": {"status": "async_launched", "agentId": "agx"}});
    let stop = json!({"cwd": &*root, "tool_name": "TaskStop", "tool_input": {"task_id": "agx"}});
    let calls = [
        ("edit", bash(&root, "b1")),
        ("after", bash(&root, "b1")),
        ("edit", away.clone()),
        ("after", away),
        ("edit", edit),
        ("dispatch", agent.clone()),
        ("launched", agent.clone()),
        ("returned", agent),
        ("launched", stop),
    ];
    let locks = [state_file(&root), holds_file(&root)].map(|p| locked(&p));
    assert!(locks.iter().all(Option::is_some));
    let (tx, rx) = std::sync::mpsc::channel();
    let _run = std::thread::spawn(move || {
        for (mode, call) in calls {
            let _ = tx.send((mode, handle(mode, &call, Some(1000.0))));
        }
    });
    for i in 0..9 {
        let said = rx.recv_timeout(std::time::Duration::from_secs(60));
        let passed = matches!(&said, Ok((_, m)) if m.is_empty());
        assert!(passed, "call {i}: {said:?}");
    }
    drop(locks);
}

#[test]
fn a_command_that_overwrote_held_text_is_still_written_back() {
    let root = held("hold-restore");
    assert_eq!(handle("edit", &bash(&root, "a"), Some(1000.0)), "");
    std::fs::write(
        root.join("specs/900-a/plan.md"),
        PLAN.replace("body long", "CHANGED"),
    )
    .unwrap();
    // another call begins while the first's change stands: it must not take the changed text as the held text
    assert_eq!(handle("edit", &bash(&root, "b"), Some(1000.0)), "");
    let msg = handle("after", &bash(&root, "a"), Some(1000.0));
    assert!(msg.contains("T01's section of specs/900-a/plan.md"));
    assert_eq!(plan(&root), PLAN);
    assert_eq!(handle("after", &bash(&root, "b"), Some(1000.0)), "");
    // a later call's change is written back too
    assert_eq!(handle("edit", &bash(&root, "c"), Some(1001.0)), "");
    std::fs::write(
        root.join("specs/900-a/plan.md"),
        PLAN.replace("body long", "AGAIN"),
    )
    .unwrap();
    assert!(!handle("after", &bash(&root, "c"), Some(1001.0)).is_empty());
    assert_eq!(plan(&root), PLAN);
}

// Would catch a review in flight losing its hold as this build takes over (502 T44's plan review): the hold and its kept text stand in the
// state, where a build before it wrote them, and the held text a command overwrote is still written back.
#[test]
fn a_hold_an_earlier_build_took_still_holds() {
    let root = held("hold-carried");
    assert_eq!(handle("edit", &bash(&root, "a"), Some(1000.0)), "");
    let mut old = load(&holds_file(&root));
    old["dispatches"] = json!({});
    save(&state_file(&root), &old).unwrap();
    std::fs::remove_file(root.join(".git/plan-holds.json")).unwrap();
    std::fs::write(
        root.join("specs/900-a/plan.md"),
        PLAN.replace("body long", "CHANGED"),
    )
    .unwrap();
    let msg = handle("after", &bash(&root, "a"), Some(1000.0));
    assert!(msg.contains("T01's section of specs/900-a/plan.md"));
    assert_eq!(plan(&root), PLAN);
}

#[test]
fn a_held_heading_gone_is_named_once_not_at_every_call() {
    let root = held("hold-gone");
    assert_eq!(handle("edit", &bash(&root, "a"), Some(1000.0)), "");
    let gone = PLAN.replace("## T01 x\n\nbody long enough to hold\n\n", "");
    std::fs::write(root.join("specs/900-a/plan.md"), &gone).unwrap();
    let msg = handle("after", &bash(&root, "a"), Some(1000.0));
    assert!(msg.contains("NOTHING of it is written back"), "{msg}");
    assert_eq!(handle("edit", &bash(&root, "b"), Some(1000.0)), "");
    assert_eq!(handle("after", &bash(&root, "b"), Some(1000.0)), "");
}

#[test]
fn a_returned_review_leaves_no_kept_text() {
    let root = held("hold-returned");
    assert_eq!(handle("edit", &bash(&root, "a"), Some(1000.0)), "");
    assert_eq!(handle("after", &bash(&root, "a"), Some(1000.0)), "");
    let stop = json!({"cwd": root, "agent_id": "agh", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(1000.0)), "");
    let s = load(&holds_file(&root));
    assert!(s.get("plan_snaps").is_none(), "{s}");
}

#[test]
fn an_agent_launch_no_check_or_hold_names_writes_nothing() {
    let root = held("hold-agent");
    let first = inode(&root);
    let launched = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "x1", "tool_input": {"subagent_type": "Explore"},
        "tool_response": {"status": "completed", "agentId": "agx"}});
    assert_eq!(handle("launched", &launched, Some(1000.0)), "");
    let stop = json!({"cwd": root, "agent_id": "agx", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(1000.0)), "");
    assert_eq!(inode(&root), first);
    // a wave dispatch still waiting for its agent: a return may pair it, so it is booked
    let mut s = load(&state_file(&root));
    s["dispatches"]["wave:1"] = json!({"check": "record-format", "state": "pending", "wave": "abc", "wave_len": 3, "t": 1000.0});
    save(&state_file(&root), &s).unwrap();
    let waiting = inode(&root);
    assert_eq!(handle("returned", &stop, Some(1000.0)), "");
    assert_ne!(inode(&root), waiting);
}

// A wave row that waits past its limit is waited on no more (451 T505): 14 rows `returned` with no reply, 861 to 863 hours old,
// had every `SubagentStop` of the clone book and rewrite the whole 2.6 MB state. A return no row names then writes nothing; a row
// inside the limit is still booked.
#[test]
fn a_wave_row_past_its_wait_is_not_booked() {
    let root = held("wave-aged");
    let mut s = load(&state_file(&root));
    s["dispatches"]["wave:r:0"] = json!({"check": "impl-drift", "state": "returned", "aid": "old", "wave": "abc", "wave_len": 3, "t": 1000.0});
    s["dispatches"]["wave:p:0"] = json!({"check": "impl-drift", "state": "pending", "wave": "abd", "wave_len": 3, "t": 1000.0});
    save(&state_file(&root), &s).unwrap();
    let before = inode(&root);
    let stop = json!({"cwd": root, "agent_id": "agx", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(1000.0 + 6.0 * 3600.0)), "");
    assert_eq!(inode(&root), before);
    assert_eq!(handle("returned", &stop, Some(1000.0 + 5.0 * 3600.0)), "");
    assert_ne!(inode(&root), before);
}

// A return concerns the state where a wave's row still waits: pending, or returned with no reply yet (451 T387's `concerns`).
#[test]
fn a_return_concerns_a_wave_row_that_waits_for_its_reply() {
    let row = |state: &str, reply: Value| {
        let s = json!({"dispatches": {"t1": {"aid": "x", "wave": true, "state": state, "reply": reply, "t": 1000.0}}});
        super::part::rows_in(&s.to_string())
    };
    let ret = json!({"agent_id": "y"});
    let at = |state: &str, reply: Value, now: f64| {
        super::concerns("returned", "Agent", &row(state, reply), &ret, now)
    };
    assert!(at("pending", Value::Null, 1000.0));
    assert!(at("returned", Value::Null, 1000.0));
    assert!(!at("returned", json!("done"), 1000.0));
    // past the wave's wait (451 T505), neither waits
    assert!(!at("pending", Value::Null, 1000.0 + 6.0 * 3600.0));
    assert!(!at("returned", Value::Null, 1000.0 + 6.0 * 3600.0));
}

// A call that reads no row parses no row (451 T490): a Bash call under a hold, its end, an Agent call no check or hold names and
// its return each parsed the whole 3.0 MB state, the 2.29 MB of `dispatches` and 0.51 MB of `versions` none of them reads.
#[test]
fn a_call_that_reads_no_row_parses_no_row() {
    let root = held("part-rows");
    assert_eq!(handle("edit", &bash(&root, "b1"), Some(1000.0)), "");
    assert_eq!(handle("after", &bash(&root, "b1"), Some(1000.0)), "");
    crate::checks::PARSES.with(|n| n.set(0));
    assert_eq!(handle("edit", &bash(&root, "b2"), Some(1001.0)), "");
    assert_eq!(handle("after", &bash(&root, "b2"), Some(1001.0)), "");
    let explore = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "x1", "tool_input": {"subagent_type": "Explore", "prompt": "p"}});
    assert_eq!(handle("dispatch", &explore, Some(1001.0)), "");
    let mut launched = explore.clone();
    launched["tool_response"] = json!({"status": "completed", "agentId": "agx"});
    assert_eq!(handle("launched", &launched, Some(1001.0)), "");
    let stop = json!({"cwd": root, "agent_id": "agx", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(1001.0)), "");
    assert_eq!(crate::checks::PARSES.with(std::cell::Cell::get), 0);
}

// A running hold past `HOLD_MAX_S` is purged at the next call's start (451 T489): kept, every Bash call of the clone loaded the
// state and held text stayed refused without `PLAN_EDIT_OK`. Purged, it puts nothing back, and its review's late return books nothing.
#[test]
fn a_running_hold_past_its_limit_is_purged() {
    let root = held("hold-purged");
    assert_eq!(handle("edit", &bash(&root, "a"), Some(1000.0)), "");
    let changed = PLAN.replace("body long", "CHANGED");
    std::fs::write(root.join("specs/900-a/plan.md"), &changed).unwrap();
    assert_eq!(handle("edit", &bash(&root, "b"), Some(3000.0)), "");
    let s = load(&holds_file(&root));
    assert_eq!(s["plan_holds"], json!({}));
    assert!(s.get("plan_snaps").is_none(), "{s}");
    // a call begun under the hold ends after its purge: nothing is written back
    assert_eq!(handle("after", &bash(&root, "a"), Some(3000.0)), "");
    assert_eq!(plan(&root), changed);
    let edit = json!({"cwd": root, "tool_name": "Edit", "tool_use_id": "e", "tool_input": {"file_path": root.join("specs/900-a/plan.md"), "old_string": "CHANGED", "new_string": "z"}});
    assert_eq!(handle("edit", &edit, Some(3000.0)), "");
    let purged = inode(&root);
    let stop = json!({"cwd": root, "agent_id": "agh", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(3001.0)), "");
    assert_eq!(handle("edit", &bash(&root, "c"), Some(3001.0)), "");
    assert_eq!(handle("after", &bash(&root, "c"), Some(3001.0)), "");
    assert_eq!(inode(&root), purged);
}

// A foreground review's `SubagentStop` fires BEFORE its Agent call's `PostToolUse` (494 T43; measured 2026-12-18 and 12-19 on reviews
// ae45da53a27d9d3af and a1d75c68e523c65e5, 109 and 102 ms apart): the stop found a hold naming no agent yet, and the launch booked
// after it set the hold running with no return to come, so the section a hand-in archived was written back into a released tree.
#[test]
fn a_foreground_review_s_hold_ends_with_its_call() {
    let root = held("hold-foreground");
    let mut s = load(&holds_file(&root));
    s["plan_holds"]["h"] = json!({"feature": "900-a", "task": "T01", "blocks": [], "t": 1000.0, "state": "pending",
        "root": root.to_string_lossy()});
    save(&holds_file(&root), &s).unwrap();
    let stop = json!({"cwd": root, "agent_id": "agh", "hook_event_name": "SubagentStop"});
    assert_eq!(handle("returned", &stop, Some(1020.0)), "");
    let call = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "h", "tool_input": {"subagent_type": "spec-fidelity"},
        "tool_response": {"status": "completed", "agentId": "agh"}});
    assert_eq!(handle("launched", &call, Some(1020.1)), "");
    // the hand-in archives the section: nothing puts it back
    assert_eq!(handle("edit", &bash(&root, "done"), Some(1030.0)), "");
    let archived = PLAN.replace("body long", "ARCHIVED");
    std::fs::write(root.join("specs/900-a/plan.md"), &archived).unwrap();
    assert_eq!(handle("after", &bash(&root, "done"), Some(1031.0)), "");
    assert_eq!(plan(&root), archived);
    assert_eq!(load(&holds_file(&root))["plan_holds"], json!({}));
}
