// One matter, one wake: which job in which turn is refused, what it is told, and who is never refused.

use std::path::Path;

use serde_json::{json, Value};

use super::super::tests::{ask, asked, call, rewritten, world};
use super::{after_own, file, job, reason, sent, WINDOW};
use l7r_hooks::protocol::Answer;

const KEPT: &str = "WAKE_OK=\"promotion waits on it\" bash /x/mend.sh";

// Whether the runner starts the desk's helpers.
fn helpers(clone: &Path, on: bool) {
    let who = if on { "runner" } else { "session" };
    let record = json!({"run-dispatch": {"state": who}}).to_string();
    l7r_os::testkit::knobs::write(clone, &record);
}

// A transcript of `records` in `dir`, by its path.
fn transcript(dir: &Path, records: &[Value]) -> String {
    let at = dir.join("t.jsonl");
    let lines: Vec<String> = records.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(&at, lines.concat()).unwrap();
    at.display().to_string()
}

// A record that opens a turn: its origin and its words.
fn opens(kind: &str, words: &str) -> Value {
    json!({"type": "user", "origin": {"kind": kind}, "message": {"content": words}})
}

fn job_end() -> Value {
    opens(
        "task-notification",
        "<task-notification>\n<task-id>b1</task-id>\n<status>completed</status>",
    )
}

// The matter carried through job after job goes to the desk at the second, with the token or without. Would catch a chain let by, a job
// counted that another guard refused, a refusal in a turn of the GM's, and a session told to use a desk that nobody works.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn a_further_job_in_a_turn_that_a_job_opened_goes_to_the_desk() {
    let (dir, clone) = world("kept");
    helpers(&clone, true);
    let turn = |by: Value, cmd: &str| {
        let mut c = call(&json!({"command": cmd, "run_in_background": true}));
        c["transcript_path"] = json!(transcript(dir.path(), &[by]));
        c["cwd"] = json!(clone);
        c
    };
    let gm = || opens("human", "How is it going?");
    // refused by another guard, a job is not counted
    let [Answer::OnPass(_)] = &asked(&clone, &turn(gm(), KEPT))[..] else {
        panic!("the first is let by");
    };
    assert!(ask(&clone, &turn(job_end(), KEPT)).is_empty());
    for cmd in [KEPT, "bash /x/more.sh"] {
        let got = ask(&clone, &turn(job_end(), cmd));
        let [Answer::Refuse(text)] = &got[..] else {
            panic!("{cmd}: {got:?}");
        };
        assert!(text.contains("make desk ASK=\""), "{text}");
        // the GM waits for this one
        assert!(ask(&clone, &turn(gm(), cmd)).is_empty());
    }
    // no job: a filing, which runs quietly, a wait on a condition, a short call
    let quiet = ask(&clone, &turn(job_end(), "make task-add TITLE=x"));
    assert!(rewritten(&quiet).is_some());
    assert!(ask(&clone, &turn(job_end(), "make wait-for COND=x")).is_empty());
    let mut short = turn(job_end(), "ls");
    short["tool_input"] = json!({"command": "ls"});
    assert!(rewritten(&ask(&clone, &short)).is_some());
    // with no helpers to take it, it is let by
    helpers(&clone, false);
    assert!(ask(&clone, &turn(job_end(), KEPT)).is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn the_next_is_free_after_half_an_hour() {
    let (dir, clone) = world("kept-time");
    helpers(&clone, true);
    let common = clone.join(".git");
    let path = transcript(dir.path(), &[job_end()]);
    // no job before
    assert!(sent(&common, &path, 1).is_ok());
    // 13:44Z
    let at = 49_440;
    std::fs::create_dir_all(file(&common).parent().unwrap()).unwrap();
    std::fs::write(file(&common), at.to_string()).unwrap();
    let text = sent(&common, &path, at + WINDOW - 1).unwrap_err();
    let times = "(last job sent 13:44Z; next job allowed 14:14Z)";
    assert!(text.contains(times), "{text}");
    // free, a clock set back, and a record that does not read
    assert!(sent(&common, &path, at + WINDOW).is_ok());
    assert!(sent(&common, &path, at - 1).is_ok());
    std::fs::write(file(&common), "x").unwrap();
    assert!(sent(&common, &path, at).is_ok());
}

// Who opened the turn. Would catch the watchdog's wake, a timer's or another session's message taken for a job's end, and a turn the GM
// wrote in held against them.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn only_the_end_of_its_own_job_or_agent_makes_a_turn_its_own() {
    let (dir, _clone) = world("kept-turn");
    let own = |records: &[Value]| after_own(&transcript(dir.path(), records));
    let work = json!({"type": "assistant", "message": {"content": []}});
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result"}]}});
    assert!(own(&[
        opens("human", "go on"),
        job_end(),
        work.clone(),
        result.clone()
    ]));
    let hook = "<task-notification>\n<summary>Stop hook feedback</summary>";
    let timer = json!({"type": "user", "scheduledTaskId": "c1", "message": {"content": "look"}});
    let typed = |kind: &str| json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": kind}}});
    for by in [
        opens("human", "go on"),
        opens("peer", "Another Claude session sent a message:"),
        opens("task-notification", hook),
        timer,
        typed("human"),
    ] {
        assert!(!own(&[job_end(), by.clone(), work.clone()]), "{by}");
    }
    // a notice that comes while the turn runs opens none
    assert!(own(&[job_end(), typed("task-notification"), work]));
    assert!(!own(&[result]));
    assert!(!after_own("/no/such.jsonl"));
}

// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_kept_wake_gives_its_reason_and_a_bare_one_is_refused() {
    let why = reason(KEPT).unwrap();
    assert_eq!(why.as_deref(), Some("promotion waits on it"));
    assert!(reason("WAKE_OK=1 make lane").is_err());
    // a mention is no use
    assert_eq!(reason("grep -rn 'WAKE_OK=' rust"), Ok(None));
    assert!(job("bash /x/a.sh") && !job("cd /c && make -s lane-wait"));
}
