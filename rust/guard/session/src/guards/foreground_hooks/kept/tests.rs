// One matter, one wake: which job in which turn is refused, what it is told, and who is never refused.

use std::path::Path;

use serde_json::{json, Value};

use super::super::judge;
use super::super::tests::{ask, asked, call, rewritten, world};
use super::{after_own, bare, file, job, reason, sent, WINDOW};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const KEPT: &str = "WAKE_OK=\"promotion waits on it\" bash /x/mend.sh";

// Whether the runner starts the desk's helpers.
fn helpers(clone: &Path, on: bool) {
    let who = if on { "runner" } else { "session" };
    let record = json!({"run-dispatch": {"state": who}}).to_string();
    karo_os::testkit::knobs::write(clone, &record);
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

// A foreground call that outlasted the cap is a job once moved. Would catch a move left uncounted, and a call counted that ended in its turn,
// that waits on a condition, or that a subagent sent.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn a_foreground_call_moved_to_the_background_is_a_job() {
    let (dir, clone) = world("kept-moved");
    helpers(&clone, true);
    let ended = |cmd: &str, response: Value, agent: &str| {
        let mut input = call(&json!({"command": cmd, "timeout": 5_000}));
        input["tool_response"] = response;
        input["agent_id"] = json!(agent);
        let name = "PostToolUse".to_owned();
        let e = Event { name, input };
        assert!(judge(&e, &Session::from_input(&e.input), Some(&clone)).is_empty());
        file(&clone.join(".git")).exists()
    };
    let task = || json!({"backgroundTaskId": "b7"});
    assert!(!ended("bash /x/a.sh", json!({"stdout": "done"}), ""));
    assert!(!ended("bash /x/a.sh", json!({"backgroundTaskId": ""}), ""));
    assert!(!ended("make wait-for COND=x", task(), ""));
    assert!(!ended("bash /x/a.sh", task(), "a1"));
    assert!(ended("bash /x/a.sh", task(), ""));
    let mut next = call(&json!({"command": "bash /x/b.sh", "run_in_background": true}));
    next["transcript_path"] = json!(transcript(dir.path(), &[job_end()]));
    assert!(matches!(&ask(&clone, &next)[..], [Answer::Refuse(_)]));
}

// Would catch a refused job let by once it is sent in the foreground, and another command, or a turn of the GM's, refused with it.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn a_refused_job_sent_again_in_the_foreground_is_refused() {
    let (dir, clone) = world("kept-again");
    helpers(&clone, true);
    let send = |by: Value, cmd: &str| {
        let mut c = call(&json!({"command": cmd}));
        c["transcript_path"] = json!(transcript(dir.path(), &[by]));
        ask(&clone, &c)
    };
    let refused = |got: &[Answer]| matches!(got, [Answer::Refuse(_)]);
    let plain = "bash  /x/mend.sh";
    assert!(!refused(&send(job_end(), KEPT)));
    // nothing refused yet
    assert!(!refused(&send(job_end(), plain)));
    assert!(refused(&send(job_end(), KEPT)));
    assert!(refused(&send(job_end(), plain)));
    assert!(!refused(&send(job_end(), "bash /x/other.sh")));
    assert!(!refused(&send(opens("human", "go on"), plain)));
}

// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn a_command_is_the_same_without_its_token() {
    for cmd in [
        "cd /x; bash a.sh",
        "cd /x;  WAKE_OK=\"its id is needed\" bash a.sh",
        "WAKE_OK='its id is needed' cd /x; bash a.sh",
        "WAKE_OK=needed-next cd /x;\nbash a.sh",
    ] {
        assert_eq!(bare(cmd), "cd /x; bash a.sh", "{cmd}");
    }
    assert_eq!(bare("ls WAKE_OK=\"open"), "ls");
}

// Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
#[test]
fn the_next_is_free_after_half_an_hour() {
    let (dir, clone) = world("kept-time");
    helpers(&clone, true);
    let common = clone.join(".git");
    let path = transcript(dir.path(), &[job_end()]);
    // no job before
    assert!(sent(&common, &path, KEPT, 1).is_ok());
    // 13:44Z
    let at = 49_440;
    std::fs::create_dir_all(file(&common).parent().unwrap()).unwrap();
    std::fs::write(file(&common), at.to_string()).unwrap();
    let text = sent(&common, &path, KEPT, at + WINDOW - 1).unwrap_err();
    let times = "(last job sent 13:44Z; next job allowed 14:14Z)";
    assert!(text.contains(times), "{text}");
    // free, a clock set back, and a record that does not read
    assert!(sent(&common, &path, KEPT, at + WINDOW).is_ok());
    assert!(sent(&common, &path, KEPT, at - 1).is_ok());
    std::fs::write(file(&common), "x").unwrap();
    assert!(sent(&common, &path, KEPT, at).is_ok());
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
