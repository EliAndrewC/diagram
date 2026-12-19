// RED FIRST (494 T90): a builder whose final message stands but whose process lives on, held by the host's `memwatch` Stop hook's
// waiter, is ended by the runner's sweep within the minute, not 900 s on: 494 T83's (2026-12-19, its final message 14:11:29Z, its
// end read 14:26:53Z) and lane-611's fix-up r644's (14:50:55Z, its process gone 15:06:48Z). One a Stop hook sent back to work, one
// within its grace, one handing in, and one whose words are no final message are left.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::{sweep, DISPATCHED, ENDED};
use super::{moves_named, repo, within, Lingering, BY, RUN_DISPATCH};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::REAP;
use crate::{log, moves};

const TREE: &str = "/pool/b1";
const SESSION: &str = "79318f85-e563-47cb-ba3f-6a171e40e1d5";
// Its dispatch, its final message, and a sweep a minute after.
const SENT: &str = "2026-12-19T13:49:29Z";
const SAID: &str = "2026-12-19T14:11:29.178Z";
const LATER: &str = "2026-12-19T14:12:29Z";

// A clone whose runner takes the run list, with a home for its builders' transcripts.
pub(super) struct Clone {
    _t: TempDir,
    pub common: PathBuf,
    home: PathBuf,
}

impl Clone {
    pub fn new(tag: &str) -> Self {
        let (t, common) = repo(tag);
        l7r_lane::tiers::set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
        let home = t.path().join("home");
        Self {
            _t: t,
            common,
            home,
        }
    }

    // The builder `pid` of 494 T83 dispatched into the tree at [`SENT`].
    fn dispatched(&self, pid: u32) {
        let mv = json!({"move": DISPATCHED, "task": "494 T83", "run": "u", "pid": pid, "agent_log": "/a/83.log", FIELD: TREE, "marker": "run-494-T83", "report": self.common.join("l7r-reports/494-T83.md").to_string_lossy()});
        log::append(&self.common, SENT, moves::MOVE, &mv).unwrap();
    }

    // Its tree's transcript: `lines`, then `rest` as it stands.
    pub fn transcript(&self, lines: &[Value], rest: &str) {
        let dir = self.home.join(".claude/projects/-pool-b1");
        std::fs::create_dir_all(&dir).unwrap();
        let mut text: Vec<String> = lines.iter().map(Value::to_string).collect();
        text.push(rest.to_owned());
        std::fs::write(dir.join(format!("{SESSION}.jsonl")), text.join("\n")).unwrap();
    }

    pub fn swept(&self, now: &str) -> Vec<Value> {
        let env = |k: &str| (k == "HOME").then(|| self.home.to_string_lossy().into_owned());
        sweep(&self.common, &env, now, Path::new("/proc"))
    }
}

// An assistant's message `text` closing its turn at `at`.
pub(super) fn closing(at: &str, text: &str) -> Value {
    json!({"type": "assistant", "isSidechain": false, "timestamp": at, "message": {"role": "assistant", "stop_reason": "end_turn", "content": [{"type": "thinking", "thinking": "x"}, {"type": "text", "text": text}]}})
}

const FINAL: &str =
    "STATE: 494 T83, built in part\nFOR THE SESSION: a fresh builder\nREPORT: /r/494-T83.md";

fn reaps(made: &[Value]) -> Vec<&Value> {
    made.iter().filter(|l| l["move"] == REAP).collect()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_whose_final_message_stands_is_ended_and_read_within_the_minute() {
    let c = Clone::new("t90-final");
    let b = Lingering::start("run-494-T83");
    c.dispatched(b.0);
    // what `claude -p` writes after its last turn while a hook's waiter holds it: no turn of its own
    c.transcript(
        &[
            closing(SAID, FINAL),
            json!({"type": "queue-operation", "timestamp": "2026-12-19T14:11:40Z"}),
            json!({"type": "attachment", "timestamp": "2026-12-19T14:11:41Z"}),
        ],
        "",
    );
    // within the grace a Stop hook may still send it back to work: left
    assert!(c.swept("2026-12-19T14:11:45Z").is_empty());
    let made = c.swept(LATER);
    assert_eq!(reaps(&made).len(), 1, "{made:?}");
    assert_eq!(reaps(&made)[0]["pid"], b.0);
    assert_eq!(reaps(&made)[0]["signal"], "TERM");
    assert!(within(|| !l7r_lane::lane_wake::agent::lives(
        Path::new("/proc"),
        u64::from(b.0),
        "run-494-T83"
    )));
    let _ = c.swept("2026-12-19T14:12:35Z");
    let ends = moves_named(&c.common, ENDED);
    assert_eq!(ends.len(), 1, "{ends:?}");
    let owed = log::read(&c.common).to_vec();
    let line = owed.iter().find(|l| l["event"] == "owed").unwrap()["line"].clone();
    let said = "its process outlived its final message and the runner ended it";
    assert!(line.as_str().unwrap().contains(said), "{line}");
}

// 4b878e80 (2026-12): its last words named no STATE, its handoff on file: ended as well; with no handoff its closed turn is no end.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_whose_turn_closed_after_its_handoff_is_ended() {
    let c = Clone::new("t90-handoff");
    let b = Lingering::start("run-494-T83");
    c.dispatched(b.0);
    c.transcript(
        &[closing(
            SAID,
            "Stopped at the context cap, nothing handed in.",
        )],
        "",
    );
    assert!(c.swept(LATER).is_empty());
    let dir = c.common.join("l7r-handoffs");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("T83-{SESSION}.md")), "the rest\n").unwrap();
    let made = c.swept(LATER);
    assert_eq!(reaps(&made).len(), 1, "{made:?}");
    drop(b);
}

// What is no end: a Stop hook's words after the final message (15 of 555 sessions, the last 10.1 s on), a turn not closed, a line
// half written, a message older than the dispatch (the builder before it in the tree), no transcript, a hand-in under it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_still_at_work_is_left() {
    let c = Clone::new("t90-left");
    let b = Lingering::start("run-494-T83");
    c.dispatched(b.0);
    // no transcript yet, a minute after its dispatch (past the silent bound it is the silent reap's)
    assert!(c.swept("2026-12-19T13:50:29Z").is_empty());
    let back = json!({"type": "user", "timestamp": "2026-12-19T14:11:39Z", "message": {"role": "user", "content": "Stop hook feedback"}});
    let mut open = closing(SAID, FINAL);
    open["message"]["stop_reason"] = json!("tool_use");
    let before = closing("2026-12-19T13:40:00Z", FINAL);
    for (lines, rest) in [
        (vec![closing(SAID, FINAL), back], ""),
        (vec![open], ""),
        (vec![closing(SAID, FINAL)], "{\"type\": \"user\""),
        (vec![before], ""),
        (vec![json!({"type": "system"})], ""),
    ] {
        c.transcript(&lines, rest);
        let made = c.swept(LATER);
        assert!(made.is_empty(), "{lines:?} {rest}: {made:?}");
    }
    drop(b);
}

// A builder's launch is its prompt file's write, not its dispatch line's earlier time: the final message the builder ahead of it in the
// tree said between the two is no end of its own; one said after its launch is.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_final_message_older_than_the_launch_is_the_builder_s_before_it() {
    let c = Clone::new("t90-launch");
    let b = Lingering::start("run-494-T83");
    let out = c.common.join("83.log");
    let mv = json!({"move": DISPATCHED, "task": "494 T83", "run": "u", "pid": b.0, "agent_log": out, FIELD: TREE, "marker": "run-494-T83"});
    log::append(&c.common, SENT, moves::MOVE, &mv).unwrap();
    c.transcript(&[closing(SAID, FINAL)], "");
    let fed = std::fs::File::create(crate::dispatch::prompt_of(&out)).unwrap();
    // its clock set: the test runs at any hour
    let launched = |at: &str| {
        let secs = std::time::Duration::from_secs_f64(l7r_base::iso::parse(at).unwrap());
        fed.set_modified(std::time::UNIX_EPOCH + secs).unwrap();
    };
    launched("2026-12-19T14:11:50Z");
    assert!(c.swept(LATER).is_empty());
    launched("2026-12-19T13:49:40Z");
    let made = c.swept(LATER);
    assert_eq!(reaps(&made).len(), 1, "{made:?}");
    drop(b);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_whose_hand_in_still_runs_under_it_is_left() {
    use std::os::unix::process::CommandExt as _;
    let c = Clone::new("t90-hand-in");
    let mut child = Command::new("bash")
        .args(["-c", "(exec -a builder-done sleep 300) & wait"])
        .env(l7r_lane::lane_wake::agent::ENV, "run-494-T83")
        .stdin(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let proc = Path::new("/proc");
    let handing = || {
        let below = crate::dispatch::builder::descendants(proc, pid);
        crate::dispatch::builder::handing_in(proc, &below)
    };
    let began = within(handing);
    c.dispatched(pid);
    c.transcript(&[closing(SAID, FINAL)], "");
    let made = c.swept(LATER);
    // the test's own child's group (fix.md, 468 T190), whatever the asserts say
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(pid),
        l7r_base::signal::SIGKILL,
    );
    let _ = child.wait();
    assert!(began);
    assert!(made.is_empty(), "{made:?}");
}

// Lane-611's r644: a batch's fix-up builder is ended the same way, its moves keyed by its batch.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_fix_up_builder_whose_final_message_stands_is_ended_keyed_by_its_batch() {
    let c = Clone::new("t90-fixup");
    let b = Lingering::start("lane-611");
    for (event, f) in [
        ("batch", json!({"batch": "lane-611"})),
        ("fixup", json!({"batch": "lane-611", "repair": "r644"})),
        (
            "owed",
            json!({"batch": "lane-611", "repair": "r644", "line": "x", "moved": true, "pid": b.0, "agent_log": "/a/611.log", FIELD: TREE}),
        ),
    ] {
        log::append(&c.common, SENT, event, &f).unwrap();
    }
    c.transcript(&[closing(SAID, FINAL)], "");
    let made = c.swept(LATER);
    assert_eq!(reaps(&made).len(), 1, "{made:?}");
    assert_eq!(made[0]["batch"], "lane-611");
    drop(b);
}

// The ends' thread says a builder's end while the batch's step may be restarting the same repair: a repair whose turn the step
// holds is left to it, and the second of two restarts rides the builder the first started, never a wake over a live one.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_the_step_is_restarting_is_left_to_it_and_a_second_restart_rides_the_first() {
    use crate::dispatch::builder::{owe_with, wake};
    let c = Clone::new("t90-turn");
    let proc = Path::new("/proc");
    let put = |event: &str, f: Value| log::append(&c.common, SENT, event, &f).unwrap();
    let owed = |pid: u32| json!({"batch": "lane-9", "repair": "r7", "line": "red", "moved": true, "pid": pid, "agent_log": "/a/9.log", FIELD: TREE});
    put("batch", json!({"batch": "lane-9"}));
    put(
        "fixup",
        json!({"batch": "lane-9", "repair": "r7", "base": "b", "ref": "refs/l7r/batch/lane-9"}),
    );
    // a builder gone (a pid no process holds), its repair's turn held by the step
    put("owed", owed(4_294_967_000));
    let held = super::super::one_path::turn(&c.common, "r7", 0.0);
    assert!(held.is_some());
    assert!(wake(&c.common, SAID, proc).is_empty());
    drop(held);
    // the step's restart: its builder lives
    let b = Lingering::start("lane-9");
    put("owed", owed(b.0));
    assert!(wake(&c.common, SAID, proc).is_empty());
    let again = json!({"batch": "lane-9", "repair": "r7", "line": "red again"});
    let env = crate::dispatch::tests::no_env;
    let second = owe_with(&c.common, &env, ("lane-9", "r7"), "false", again);
    assert_eq!(second, Ok(None));
    let last = log::read(&c.common).last().cloned().unwrap();
    assert_eq!(
        (&last["line"], &last["pid"], &last["moved"]),
        (&json!("red again"), &json!(b.0), &json!(true))
    );
    // that builder gone in turn, the turn free: said once
    drop(b);
    assert!(within(|| !wake(&c.common, SAID, proc).is_empty()));
    assert!(wake(&c.common, SAID, proc).is_empty());
}
