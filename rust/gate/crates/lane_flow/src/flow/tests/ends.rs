// A run-list builder's end is read while the runner is at something else: a batch's step in its loop, and a brief of the list's next task
// under way in its handouts. Read by the one sweep that also briefs, an end would wait behind another builder's brief.

use std::time::Duration;

use karo_gate_core::record::repo::utc_now;
use karo_lane::pool_hold;
use karo_lane::tiers::{set, By, RUN_DISPATCH};
use karo_text::builder_pool;
use serde_json::json;

use super::World;
use crate::dispatch::builder::{FIELD, SHELL};
use crate::dispatch::run::{empty, ended, with_beside_as, DISPATCHED, ENDED, REFUSED};
use crate::dispatch::PROGRAM;
use crate::supervised::Which;
use crate::{log, moves};

// Whether `done` holds within `s` seconds, asked every 20 ms. The limits are long because a heavily loaded machine can take more than 5 s
// here. They cost nothing: a pass ends at once and only a failure waits them out.
fn within(s: u64, done: impl Fn() -> bool) -> bool {
    karo_base::poll::until(Duration::from_secs(s), Duration::from_millis(20), done)
}

// The limit in seconds of a wait that a line of the runner's own ends, whether the thing waited for came or not: reached only where the
// runner hangs or panics, so no load of the machine should reach it.
// PROCESS: GUESS
const SILENT_S: u64 = 600;

#[test]
fn a_builder_s_end_is_read_while_another_task_is_being_briefed() {
    let w = World::new("flow-ends");
    let now = utc_now();
    let by = By {
        why: "the flow of 494 T90",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T02".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the flow", &now), (false, 2, 10)).unwrap();
    // a second pool tree, free: T02's brief is the runner's next handout
    let free = w.root.parent().unwrap().join("t02");
    let at = free.to_string_lossy().into_owned();
    karo_gate_core::ci::fixtures::git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, super::STAGING],
    );
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(builder_pool::Tree {
        tree: free,
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    // the brief's shell says it began, then waits to be let go (90 s at most), and refuses
    let (began, go) = (w.root.join("began"), w.root.join("go"));
    let shell = w.root.join("shell");
    let script = format!(
        "#!/bin/sh\ntouch '{}'\ni=0\nwhile [ ! -e '{}' ] && [ $i -lt 1800 ]; do sleep 0.05; i=$((i+1)); done\necho refused\nexit 1\n",
        began.display(),
        go.display()
    );
    karo_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some("/no/claude".to_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    // T01's report holds a note alone, which asks nothing of the session; it is dated after the dispatch, `now`
    let reports = w.common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("900-T01.md");
    let said = "STATE: 900 T01; handed in: x\nFOR THE SESSION: NOTE: T09 is half built\n";
    std::fs::write(&report, said).unwrap();
    let moved = |m: &str| log::read(&w.common).iter().any(|l| l["move"] == m);
    // the runner's own word that no brief of T02 is under way: it was refused, or a sweep ended with a place still empty
    let unbriefed = || moved(REFUSED) || moved(empty::PLACES);
    let (briefing, read) = with_beside_as(&w.common, Which::Check, &env, 0.05, || {
        // the runner's loop at a step of its own all the while
        let _ = within(SILENT_S, || began.exists() || unbriefed());
        let briefing = began.exists();
        // T01's builder ends now (a pid no process holds)
        let mv = json!({"move": DISPATCHED, "task": "900 T01", "run": "u", "pid": 4_294_967_000_u64, "agent_log": "/a/1.log", "marker": "run-900-T01", "report": report});
        log::append(&w.common, &now, moves::MOVE, &mv).unwrap();
        // read while T02's brief waits: an end read only once that brief gave up is the fault
        let _ = within(SILENT_S, || moved(ENDED) || unbriefed());
        let read = moved(ENDED) && !unbriefed();
        std::fs::write(&go, "").unwrap();
        (briefing, read)
    });
    assert!(briefing, "T02 was never briefed");
    assert!(read, "T01's end stood unread behind T02's brief");
    let told = karo_lane::lane_wake::take_unread_split(&w.common);
    let of = told.iter().find(|(l, _)| l.contains("900 T01")).unwrap();
    assert!(of.0.contains("noted: T09 is half built") && of.1, "{of:?}");
}

// A builder that handed in and asks nothing wakes no one, though its report's STATE does not say `handed in`: the hand-in's own line of the
// pool's log does (S2566). Would catch the runner reading another form of that line than the hand-in writes.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_handed_in_builder_s_end_wakes_no_one_whatever_words_its_state_has() {
    let w = World::new("flow-ends-closed");
    let report = w.common.join("karo-reports/900-T01.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    let mv = json!({"move": DISPATCHED, "task": "900 T01", "run": "u", "pid": 4_294_967_000_u64, "agent_log": "/a/1.log", FIELD: w.tree, "marker": "run-900-T01", "report": report});
    log::append(&w.common, &utc_now(), moves::MOVE, &mv).unwrap();
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = "STATE: 900 T01; STOP POINT met\nFOR THE SESSION: NOTE: T09 is half built\n";
    std::fs::write(&report, text).unwrap();
    let _ = ended(
        &w.common,
        &|_| None,
        &utc_now(),
        std::path::Path::new("/no-proc"),
    );
    let told = karo_lane::lane_wake::take_unread_split(&w.common);
    let of = told
        .iter()
        .find(|(l, _)| l.contains("run-list builder for 900 T01"))
        .unwrap();
    assert!(of.0.contains("noted: T09 is half built") && of.1, "{of:?}");
}

// A batch's fix-up builder and the correctness tier's repair builder gone with nothing handed in are said to the session while the batch's
// step still runs, each once: the step can run for many minutes.
#[test]
fn a_repair_builder_s_end_is_owed_while_the_batch_s_step_runs() {
    let w = World::new("flow-ends-fixup");
    let put = |event: &str, fields: serde_json::Value| {
        log::append(&w.common, &utc_now(), event, &fields).unwrap();
    };
    let entry = crate::repairs::Entry {
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        kind: "eject".to_owned(),
        ejected: vec!["abc".to_owned()],
        batch: "check-7".to_owned(),
        why: "eject".to_owned(),
        units: Vec::new(),
        attempt: String::new(),
    };
    let r = crate::repairs::file_with(&w.common, &utc_now(), &entry, &[]);
    let tier = r.unwrap();
    put(
        "eject",
        json!({"repair": tier, "change": "abc", "branch": "staging", "batch": "check-7"}),
    );
    put("batch", json!({"batch": "lane-9", "changes": ["a"]}));
    put(
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r644", "base": w.tip(super::STAGING), "ref": "refs/karo/batch/lane-9"}),
    );
    // both builders gone: pids no process holds
    let gone = 4_294_967_000_u64;
    put(
        "owed",
        json!({"batch": "lane-9", "repair": "r644", "line": "lane-9 red", "moved": true, "pid": gone, "agent_log": "/a/9.log", "builder": "/pool/t9"}),
    );
    put(
        "owed",
        json!({"tier": "check", "id": "check-7", "repair": tier, "line": "check-7 red", "moved": true, "pid": gone, "agent_log": "/a/7.log", "builder": "/pool/t7"}),
    );
    let woke = |repair: &str| {
        let lines = log::read(&w.common);
        let woke = |l: &&serde_json::Value| l["event"] == "owed" && l["moved"].is_null();
        lines
            .iter()
            .filter(woke)
            .filter(|l| l["repair"] == repair)
            .count()
    };
    // each runner reads its own while its loop is at a step: promotion's the red promotion's builder, validation's the fix-up's
    let beside = |which: Which, done: &dyn Fn() -> bool| {
        with_beside_as(&w.common, which, &|_| None, 0.05, || within(60, done))
    };
    assert!(
        beside(Which::Check, &|| woke(&tier) == 1),
        "unsaid while the step ran"
    );
    assert_eq!(woke("r644"), 0);
    assert!(
        beside(Which::Lane, &|| woke("r644") == 1),
        "unsaid while the step ran"
    );
    assert_eq!((woke("r644"), woke(&tier)), (1, 1));
}

// Promotion files a repair while another builder's brief is under way, and goes on at once: the repair's own brief is made on its thread,
// beside the step, and does not wait for the other's either.
#[test]
fn promotion_goes_on_while_its_repair_s_builder_is_briefed() {
    use crate::dispatch::builder::tier;
    use karo_lane::tiers::LANE_DISPATCH;
    let w = World::new("flow-repair-beside");
    let now = utc_now();
    let by = By {
        why: "the flow of 525 T09",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, LANE_DISPATCH, "runner", by).unwrap();
    let entry = crate::repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "main-abc".to_owned(),
        why: "main".to_owned(),
        units: vec!["rust-changed".to_owned()],
        attempt: String::new(),
    };
    let repair = crate::repairs::file_with(&w.common, &now, &entry, &[]).unwrap();
    // the brief's shell says it began, waits to be let go (90 s at most), and refuses
    let (began, go) = (w.root.join("began"), w.root.join("go"));
    let shell = w.root.join("shell");
    let script = format!(
        "#!/bin/sh\ntouch '{}'\ni=0\nwhile [ ! -e '{}' ] && [ $i -lt 1800 ]; do sleep 0.05; i=$((i+1)); done\necho refused\nexit 1\n",
        began.display(),
        go.display()
    );
    karo_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some("/no/claude".to_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let owed = || {
        let lines = log::read(&w.common);
        let own = lines.iter().filter(|l| l["repair"] == repair.as_str());
        own.filter(|l| l["event"] == "owed")
            .map(|l| l["moved"] == true)
            .collect::<Vec<_>>()
    };
    let fields = json!({"id": "check-7", "repair": repair, "line": "check-7 red"});
    let (left, during, after) = with_beside_as(&w.common, Which::Check, &env, 0.05, || {
        // back in the step before the brief is let go, the line written, the runner's
        let left = tier::owe(&w.common, &env, &fields).unwrap().is_none() && !go.exists();
        let _ = within(SILENT_S, || began.exists() || owed().contains(&false));
        let briefing = began.exists();
        let during = (briefing, owed());
        std::fs::write(&go, "").unwrap();
        // the brief refused: the line is the session's
        (left, during, within(60, || owed() == [true, false]))
    });
    assert!(left);
    assert_eq!(during, (true, vec![true]));
    assert!(after, "{:?}", owed());
}
