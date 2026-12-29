// A runner's builder whose transcript stands silent past its bound is ended (a `reap` move, `why` [`SILENT`]), and its end line
// says so. A fix-up builder ended so is started again on its repair, at most [`super::RESTARTS`] times; a run-list task is
// briefed again by the resume, as after any end that owes something.

use std::path::Path;

use serde_json::json;

use super::{reap, restart_fixups, BRIEF, ENDED_SILENT, SILENT};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::REAP;
use crate::dispatch::run::{ended, DISPATCHED};
use crate::dispatch::stand::{self, lives};
use crate::{log, moves};

// A run-list dispatch of `task` under run `u`, its output `out`, at 2026-12-14T04:00:00Z.
fn dispatch(common: &Path, task: &str, pid: u32, out: &str) {
    let mark = crate::dispatch::run::marker(task);
    let mv = json!({"move": DISPATCHED, "task": task, "run": "u", "pid": pid, "agent_log": out, FIELD: "/pool/b2", "marker": mark, "report": ""});
    log::append(common, "2026-12-14T04:00:00Z", moves::MOVE, &mv).unwrap();
}

// Would catch the runner reading only a builder's end, which a builder cut off from its API never reaches. A live run-list
// builder silent past the bound is ended, its move's `why` [`SILENT`] and keyed by its output; within the bound, or with its
// transcript written since, it is left.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_run_list_builder_silent_past_its_bound_is_ended() {
    let t = stand::dir("t515-reap");
    let common = t.path().join("common");
    let home = t.path().join("home");
    std::fs::create_dir_all(&common).unwrap();
    let a = stand::lingering("run-477-T513");
    dispatch(&common, "477 T513", a, "/a/1.log");
    let proc = &crate::dispatch::proc();
    assert!(reap(&common, "not a time", proc, &home, 600.0).is_empty());
    assert!(reap(&common, "2026-12-14T04:09:00Z", proc, &home, 600.0).is_empty());
    let made = reap(&common, "2026-12-14T09:30:00Z", proc, &home, 600.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], SILENT);
    assert_eq!(made[0]["agent_log"], "/a/1.log");
    assert!(!lives(a, "run-477-T513"));
}

// A fix-up builder silent past its bound is ended too, its moves keyed by its batch.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_fix_up_builder_silent_past_its_bound_is_ended_keyed_by_its_batch() {
    let t = stand::dir("t515-reap-fixup");
    let common = t.path().join("common");
    let home = t.path().join("home");
    std::fs::create_dir_all(&common).unwrap();
    let b = stand::lingering("lane-469");
    for (utc, event, f) in [
        (
            "2026-12-14T03:00:00Z",
            "batch",
            json!({"batch": "lane-469"}),
        ),
        (
            "2026-12-14T03:30:00Z",
            "fixup",
            json!({"batch": "lane-469", "repair": "r515"}),
        ),
        (
            "2026-12-14T04:00:00Z",
            "owed",
            json!({"batch": "lane-469", "repair": "r515", "line": "x", "moved": true, "pid": b, "agent_log": "/a/2.log", FIELD: "/pool/b4"}),
        ),
    ] {
        log::append(&common, utc, event, &f).unwrap();
    }
    let made = reap(
        &common,
        "2026-12-14T09:30:00Z",
        &crate::dispatch::proc(),
        &home,
        600.0,
    );
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["batch"], "lane-469");
    assert_eq!(made[0]["why"], SILENT);
}

// The end of a run-list builder the runner ended for its silence says so, and not that it outlived its report. With no report it
// owes the session, so the resume briefs it again.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_silent_end_says_the_runner_ended_it_for_its_silence() {
    let t = stand::dir("t515-ended");
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    // a pid no process holds with this marker: ended
    dispatch(&common, "477 T513", 1_999_999_999, "/a/1.log");
    let reap =
        json!({"move": REAP, "why": SILENT, "agent_log": "/a/1.log", "signal": "TERM", "pid": 1});
    log::append(&common, "2026-12-14T09:30:00Z", moves::MOVE, &reap).unwrap();
    let ends = ended(
        &common,
        &crate::dispatch::tests::no_env,
        "2026-12-14T09:31:00Z",
        &crate::dispatch::proc(),
    );
    assert_eq!(ends.len(), 2, "{ends:?}");
    let line = ends[0]["line"].as_str().unwrap();
    assert!(line.contains(ENDED_SILENT), "{line}");
    assert!(!line.contains("outlived its report"), "{line}");
    assert_eq!(ends[1]["owes"], true);
}

// A stranded fix-up builder ended for its silence is started again on its repair's line, the line saying why; one ended
// otherwise, or with no brief recorded, is left to the wake.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_work_briefed_again.
#[test]
fn a_silent_fix_up_builder_s_repair_is_briefed_again() {
    let t = stand::dir("t515-restart");
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    let env = crate::dispatch::tests::no_env;
    let proc = &crate::dispatch::proc();
    for (utc, event, f) in [
        (
            "2026-12-14T03:00:00Z",
            "batch",
            json!({"batch": "lane-469"}),
        ),
        (
            "2026-12-14T03:30:00Z",
            "fixup",
            json!({"batch": "lane-469", "repair": "r515", "ref": "refs/karo/batch/lane-469"}),
        ),
        (
            "2026-12-14T04:00:00Z",
            "owed",
            json!({"batch": "lane-469", "repair": "r515", "line": "batch lane-469 red", "moved": true, "pid": 1_999_999_999u32, "agent_log": "/a/2.log", FIELD: "/pool/b4"}),
        ),
    ] {
        log::append(&common, utc, event, &f).unwrap();
    }
    // ended, but not for its silence: left
    assert!(restart_fixups(&common, &env, "2026-12-14T09:31:00Z", proc).is_empty());
    log::append(&common, "2026-12-14T09:30:00Z", moves::MOVE, &json!({"move": REAP, "why": SILENT, "agent_log": "/a/2.log", "signal": "TERM", "batch": "lane-469", "pid": 1})).unwrap();
    // no brief recorded: left
    assert!(restart_fixups(&common, &env, "2026-12-14T09:31:00Z", proc).is_empty());
    log::append(&common, "2026-12-14T04:00:00Z", moves::MOVE, &json!({"move": crate::dispatch::DISPATCH, "batch": "lane-469", "repair": "r515", BRIEF: "make builder-brief REPAIR=r515", "agent_log": "/a/2.log"})).unwrap();
    let made = restart_fixups(&common, &env, "2026-12-14T09:31:00Z", proc);
    assert_eq!(made.len(), 1, "{made:?}");
    let line = made[0]["line"].as_str().unwrap();
    let why = "wrote no transcript past its bound and the runner ended it";
    let ok = line.contains(why) && line.ends_with("batch lane-469 red");
    assert!(ok, "{line}");
    assert!(made[0]["pid"].is_null(), "{}", made[0]);
}

// A hand-in under the builder adds [`super::HANDING_IN_S`] to the bound, never an exemption from it, another `make` adds
// [`karo_lane::lane_wake::silent::MAKING_S`], and nothing adds none; read from described processes.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_hand_in_or_a_make_under_a_silent_builder_grows_its_bound_by_a_bounded_knob() {
    let t = stand::dir("t515-extra");
    let proc = &t.proc();
    let under = |cmd: &[&str]| [stand::standing(&[cmd], "lane-1", t.path())];
    let got = (
        super::extra(proc, &under(&["builder-done", "300"])),
        super::extra(proc, &under(&["/usr/bin/make", "300"])),
        super::extra(proc, &[]),
    );
    let want = (
        super::HANDING_IN_S,
        karo_lane::lane_wake::silent::MAKING_S,
        0.0,
    );
    assert_eq!(got, want);
}
