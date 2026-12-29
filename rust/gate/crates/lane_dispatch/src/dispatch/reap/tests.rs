// The reap: an agent the runner started, alive past its grace after its work is done, is ended and logged - TERM first, KILL a
// minute on where it ignores it, then nothing more; an agent whose work is not done, or done within its grace, is left.
// Every agent is a described one (`dispatch::stand`), so no signal leaves the test.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use serde_json::{json, Value};

use super::{grace, reap, KILL_S, REAP_S};
use crate::dispatch::proc;
use crate::dispatch::stand::{self, git};
use crate::log;

const LATE: &str = "2026-12-06T14:55:00Z";
// A stderr line `claude -p` writes within seconds of its start, whatever its work.
const STARTUP: &str = "Plugin \"frontend-design\" is enabled in project settings but isn't installed. Run /plugin install frontend-design to install it, or disable it in settings.\n";

// Agent output file `out` as `start_in` leaves it seconds after a start: itself empty, its stderr file beside it holding the
// startup line.
fn started(out: &Path) {
    std::fs::write(out, "").unwrap();
    std::fs::write(crate::dispatch::stderr_of(out), STARTUP).unwrap();
}

// An agent described in the stand in force, its batch's marker on it.
struct Agent {
    pid: u32,
    batch: String,
}

impl Agent {
    fn lingering(batch: &str) -> Self {
        Self {
            pid: stand::lingering(batch),
            batch: batch.to_owned(),
        }
    }

    fn alive(&self) -> bool {
        stand::lives(self.pid, &self.batch)
    }
}

fn lines(entries: &[Value]) -> String {
    entries
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n")
}

// A lane at `root/.git` holding `lane`, its findings `findings`.
fn lane_at(root: &Path, lane: &[Value], findings: &[Value]) -> PathBuf {
    put(root, ".git/karo-lane/lane.jsonl", &lines(lane));
    put(root, ".git/karo-lane/findings.jsonl", &lines(findings));
    root.join(".git")
}

// Batch `id`'s `batch` line and its moved review `owed` line naming `pid` and output `out`.
fn review(id: &str, pid: u32, out: &str) -> [Value; 2] {
    [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": id, "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:09:00Z", "event": "owed", "batch": id, "line": "lane: its tier review is owed", "review": "/r.md", "moved": true, "pid": pid, "agent_log": out}),
    ]
}

fn reviewed(id: &str) -> Value {
    json!({"utc": "2026-12-06T04:30:00Z", "event": "reviewed", "batch": id})
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn the_grace_is_the_knob_else_fifteen_minutes() {
    let none = |_: &str| None;
    assert!((grace(&none) - REAP_S).abs() < f64::EPSILON);
    let set = |k: &str| (k == "LANE_AGENT_REAP_S").then(|| " 30 ".to_owned());
    assert!((grace(&set) - 30.0).abs() < f64::EPSILON);
    for bad in ["soon", "-5"] {
        let given = |_: &str| Some(bad.to_owned());
        assert!((grace(&given) - REAP_S).abs() < f64::EPSILON, "{bad}");
    }
}

#[test]
fn a_now_that_is_no_time_reaps_nothing() {
    let t = stand::dir("t05-reap-now");
    assert!(reap(&t.path().join(".git"), "later", &proc(), 0.0).is_empty());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_review_whose_reply_is_recorded_is_reaped_past_its_grace_and_not_before() {
    let t = stand::dir("t05-reap-review");
    let a = Agent::lingering("lane-1");
    let common = lane_at(
        t.path(),
        &review("lane-1", a.pid, "/no/such.log"),
        &[reviewed("lane-1")],
    );
    // 14 minutes after the reply: within the grace
    assert!(reap(&common, "2026-12-06T04:44:00Z", &proc(), REAP_S).is_empty());
    assert!(a.alive());
    let made = reap(&common, LATE, &proc(), REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    let r = &made[0];
    assert_eq!(r["event"], "move");
    assert_eq!(r["move"], "reap");
    assert_eq!(r["batch"], "lane-1");
    assert_eq!(r["pid"], a.pid);
    assert_eq!(r["why"], "its reply is recorded");
    assert_eq!(r["signal"], "TERM");
    assert_eq!(r["quiet_s"], 37_500);
    // the `sleep` under it counted, and ended with it
    assert_eq!(r["below"], 1);
    assert!(!a.alive());
    assert_eq!(log::read(&common).to_vec().last(), Some(r));
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_review_with_no_reply_in_an_open_batch_is_left() {
    let t = stand::dir("t05-reap-open");
    let a = Agent::lingering("lane-2");
    // a reply of another batch, and a fix-up check's of this one, answer nothing
    let other = [
        reviewed("lane-3"),
        json!({"utc": "2026-12-06T04:30:00Z", "event": "fixed", "batch": "lane-2", "commit": "c1"}),
    ];
    let common = lane_at(t.path(), &review("lane-2", a.pid, "/no/such.log"), &other);
    assert!(reap(&common, LATE, &proc(), 0.0).is_empty());
    assert!(a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn an_agent_whose_output_was_written_within_its_grace_is_left() {
    let t = stand::dir("t05-reap-written");
    let a = Agent::lingering("lane-4");
    let out = t.path().join("agent.log");
    std::fs::write(&out, "its final message\n").unwrap();
    let now = karo_gate_core::record::repo::utc_now();
    let common = lane_at(
        t.path(),
        &review("lane-4", a.pid, &out.to_string_lossy()),
        &[reviewed("lane-4")],
    );
    assert!(reap(&common, &now, &proc(), 600.0).is_empty());
    assert!(a.alive());
    // its grace passed since that write: reaped
    assert_eq!(
        reap(&common, "2099-01-01T00:00:00Z", &proc(), 600.0).len(),
        1
    );
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_check_is_reaped_once_its_own_commit_is_answered() {
    let t = stand::dir("t05-reap-check");
    let a = Agent::lingering("lane-5");
    let mut lane = review("lane-5", a.pid, "/no/such.log").to_vec();
    lane[1]["fixup"] = json!("c2");
    let wrong =
        json!({"utc": "2026-12-06T04:30:00Z", "event": "fixed", "batch": "lane-5", "commit": "c1"});
    let common = lane_at(t.path(), &lane, &[wrong.clone(), reviewed("lane-5")]);
    assert!(reap(&common, LATE, &proc(), 0.0).is_empty());
    let voided = json!({"utc": "2026-12-06T04:31:00Z", "event": "voided", "batch": "lane-5", "commit": "c2"});
    let common = lane_at(t.path(), &lane, &[wrong, voided]);
    let made = reap(&common, LATE, &proc(), 0.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its reply is recorded");
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn an_agent_of_an_ended_batch_is_reaped_whatever_it_was() {
    let t = stand::dir("t05-reap-ended");
    let a = Agent::lingering("lane-6");
    let mut lane = review("lane-6", a.pid, "/no/such.log").to_vec();
    lane.push(json!({"utc": "2026-12-06T05:00:00Z", "event": "stop", "batch": "lane-6"}));
    let common = lane_at(t.path(), &lane, &[]);
    let made = reap(&common, LATE, &proc(), REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its batch ended");
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_is_reaped_once_its_commit_arrives_and_left_before() {
    let (t, common) = stand::repo("t05-reap-builder");
    let root = t.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    let name = "refs/karo/batch/lane-7";
    git(root, &["update-ref", name, &base]);
    let a = Agent::lingering("lane-7");
    let lane = [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": "lane-7", "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:05:00Z", "event": "fixup", "batch": "lane-7", "repair": "r9", "ref": name, "base": base}),
        // a line with no process (a deferred one) is passed over
        json!({"utc": "2026-12-06T04:06:00Z", "event": "owed", "batch": "lane-7", "line": "held", "moved": true, "deferred": true}),
        json!({"utc": "2026-12-06T04:07:00Z", "event": "owed", "batch": "lane-7", "line": "fix-up", "moved": true, "pid": a.pid, "agent_log": "/no/such.log", "builder": "/t/b1"}),
        // the line of a later red added to the builder's repair names the same process: it is read once
        json!({"utc": "2026-12-06T04:08:00Z", "event": "owed", "batch": "lane-7", "line": "more reds", "moved": true, "pid": a.pid, "agent_log": "/no/such.log", "builder": "/t/b1"}),
    ];
    assert_eq!(lane_at(root, &lane, &[]), common);
    let now = || karo_gate_core::record::repo::utc_now();
    assert!(reap(&common, &now(), &proc(), 0.0).is_empty());
    git(root, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let fix = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", name, &fix]);
    let made = reap(&common, &now(), &proc(), 0.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its fix-up's commit arrived");
    assert!(!a.alive());
    // gone: nothing more
    assert!(reap(&common, &now(), &proc(), 0.0).is_empty());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_whose_ref_is_unreadable_is_left() {
    let t = stand::dir("t05-reap-noref");
    let a = Agent::lingering("lane-8");
    let lane = [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": "lane-8", "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:05:00Z", "event": "fixup", "batch": "lane-8", "ref": "refs/karo/batch/lane-8", "base": "b"}),
        json!({"utc": "2026-12-06T04:07:00Z", "event": "owed", "batch": "lane-8", "line": "fix-up", "moved": true, "pid": a.pid, "builder": "/t/b1"}),
    ];
    let common = lane_at(t.path(), &lane, &[]);
    assert!(reap(&common, LATE, &proc(), 0.0).is_empty());
    assert!(a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.term_then_kill.
#[test]
fn an_agent_that_ignores_term_is_killed_a_minute_on_and_then_left() {
    let t = stand::dir("t05-reap-kill");
    let a = Agent {
        pid: stand::shell("trap '' TERM; sleep 300 & wait", "lane-10", t.path()),
        batch: "lane-10".to_owned(),
    };
    let common = lane_at(
        t.path(),
        &review("lane-10", a.pid, "/no/such.log"),
        &[reviewed("lane-10")],
    );
    let term = reap(&common, LATE, &proc(), REAP_S);
    assert_eq!(term[0]["signal"], "TERM");
    assert!(a.alive());
    // within the minute: nothing sent again
    assert!(reap(&common, "2026-12-06T14:55:30Z", &proc(), REAP_S).is_empty());
    // a minute on, [`KILL_S`]
    assert!((KILL_S - 60.0).abs() < f64::EPSILON);
    let kill = reap(&common, "2026-12-06T14:56:00Z", &proc(), REAP_S);
    assert_eq!(kill.len(), 1, "{kill:?}");
    assert_eq!(kill[0]["signal"], "KILL");
    assert!(!a.alive());
    assert!(reap(&common, "2026-12-06T16:00:00Z", &proc(), REAP_S).is_empty());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.term_then_kill.
#[test]
fn an_agent_still_alive_after_its_kill_is_sent_nothing_more() {
    let t = stand::dir("t05-reap-after-kill");
    let a = Agent::lingering("lane-11");
    let mut lane = review("lane-11", a.pid, "/no/such.log").to_vec();
    lane.push(json!({"utc": "2026-12-06T14:00:00Z", "event": "move", "move": "reap", "batch": "lane-11", "pid": a.pid, "signal": "KILL"}));
    let common = lane_at(t.path(), &lane, &[reviewed("lane-11")]);
    assert!(reap(&common, LATE, &proc(), 0.0).is_empty());
    assert!(a.alive());
}

// Batch `id`'s `batch` line, its moved fix-up builder `owed` line for repair `repair` naming `pid` and output `out`, and its `stop`.
fn ended_builder(id: &str, repair: &str, pid: u32, out: &str) -> [Value; 3] {
    [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": id, "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:07:00Z", "event": "owed", "batch": id, "line": "fix-up", "repair": repair, "moved": true, "pid": pid, "agent_log": out, "builder": "/t/b1"}),
        json!({"utc": "2026-12-06T05:00:00Z", "event": "stop", "batch": id}),
    ]
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_of_an_ended_batch_is_left_until_its_repair_is_answered() {
    // a builder still at work after its batch ended may hand in yet, so it is not reaped
    let t = stand::dir("477-t11-reap-ended-builder");
    let a = Agent::lingering("lane-12");
    let common = lane_at(
        t.path(),
        &ended_builder("lane-12", "r124", a.pid, "/no/such.log"),
        &[],
    );
    // another repair's done line answers nothing
    put(
        t.path(),
        ".git/builder-pool.log",
        &lines(&[json!({"utc": "2026-12-06T05:10:00Z", "event": "done", "repair_of": "r9"})]),
    );
    assert!(reap(&common, LATE, &proc(), REAP_S).is_empty());
    assert!(a.alive());
    // its hand-in's done line: reaped past the grace from it, not from the batch's end
    put(
        t.path(),
        ".git/builder-pool.log",
        &lines(&[json!({"utc": "2026-12-06T14:50:00Z", "event": "done", "repair_of": "r124"})]),
    );
    assert!(reap(&common, LATE, &proc(), REAP_S).is_empty());
    let made = reap(&common, "2026-12-06T15:05:00Z", &proc(), REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its batch ended");
    assert_eq!(made[0]["quiet_s"], 900);
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_of_an_ended_batch_whose_repair_is_moot_is_reaped() {
    let t = stand::dir("477-t11-reap-moot");
    let a = Agent::lingering("lane-13");
    let common = lane_at(
        t.path(),
        &ended_builder("lane-13", "r5", a.pid, "/no/such.log"),
        &[],
    );
    put(
        t.path(),
        ".git/builder-pool.log",
        &lines(&[json!({"utc": "2026-12-06T05:10:00Z", "event": "moot", "repair_of": "r5"})]),
    );
    let made = reap(&common, LATE, &proc(), REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn an_agent_whose_run_ended_with_no_reply_is_reaped_past_its_grace() {
    // `claude -p` writes its output only at its end, so an output that holds its final message while the process lives means only
    // what holds it open is left (a Stop hook's waiter) - in an open batch, its reply never recorded
    let t = stand::dir("477-t12-reap-ran-out");
    let a = Agent::lingering("lane-14");
    let out = t.path().join("agent.log");
    let common = lane_at(
        t.path(),
        &review("lane-14", a.pid, &out.to_string_lossy()),
        &[],
    );
    // with only its startup stderr line written, beside an output still empty, its run is under way
    started(&out);
    assert!(reap(&common, "2099-01-01T00:00:00Z", &proc(), 0.0).is_empty());
    assert!(a.alive());
    std::fs::write(&out, "its final message\n").unwrap();
    let now = karo_gate_core::record::repo::utc_now();
    assert!(reap(&common, &now, &proc(), 600.0).is_empty());
    assert!(a.alive());
    let made = reap(&common, "2099-01-01T00:00:00Z", &proc(), 600.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its run ended");
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_whose_run_ended_with_nothing_handed_in_is_reaped() {
    // a builder's case: its batch open, its commit never arrived, its run ended
    let t = stand::dir("477-t12-reap-builder-ran-out");
    let a = Agent::lingering("lane-15");
    let out = t.path().join("agent.log");
    started(&out);
    let lane = [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": "lane-15", "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:07:00Z", "event": "owed", "batch": "lane-15", "line": "fix-up", "repair": "r7", "moved": true, "pid": a.pid, "agent_log": out.to_string_lossy(), "builder": "/t/b1"}),
    ];
    let common = lane_at(t.path(), &lane, &[]);
    // quiet past any grace with only its startup stderr line written, it is a builder at work
    assert!(reap(&common, "2099-01-01T00:00:00Z", &proc(), 0.0).is_empty());
    assert!(a.alive());
    std::fs::write(&out, "nothing handed in\n").unwrap();
    let made = reap(&common, "2099-01-01T00:00:00Z", &proc(), 0.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], "its run ended");
    assert!(!a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_fix_up_builder_of_an_ended_batch_at_work_past_the_grace_is_left() {
    // its repair unanswered, `recorded` says nothing, so `done` falls to `ran_out`; a startup stderr line written longer ago than
    // the grace does not end its run, since a builder can go silent that long in the middle of its work
    let t = stand::dir("477-t13-reap-ended-builder-at-work");
    let a = Agent::lingering("lane-16");
    let out = t.path().join("agent.log");
    started(&out);
    let common = lane_at(
        t.path(),
        &ended_builder("lane-16", "r16", a.pid, &out.to_string_lossy()),
        &[],
    );
    assert!(reap(&common, "2099-01-01T00:00:00Z", &proc(), REAP_S).is_empty());
    assert!(a.alive());
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn an_agent_whose_stderr_shares_its_output_is_not_read_as_ended() {
    // an agent with no `.err` file may hold its startup line in its output, so that output says nothing of its end
    let t = stand::dir("477-t13-reap-shared-stderr");
    let a = Agent::lingering("lane-17");
    let out = t.path().join("agent.log");
    std::fs::write(&out, STARTUP).unwrap();
    let common = lane_at(
        t.path(),
        &review("lane-17", a.pid, &out.to_string_lossy()),
        &[],
    );
    assert!(reap(&common, "2099-01-01T00:00:00Z", &proc(), 0.0).is_empty());
    assert!(a.alive());
}
