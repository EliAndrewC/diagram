// The guard over transcripts in a scratch directory; `tests/hooks/test-agent-stall-hooks.sh` runs the binary.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use super::{cli, decide, judge, last_type, next_turn, report, scan, Limits, Look, SHARES};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn dir(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let root = karo_os::tempdir::TempDir::new(&format!("guard-stall-{tag}"));
    let d = root.join("sess/subagents");
    std::fs::create_dir_all(&d).unwrap();
    root.hold(d)
}

// A transcript ending on a record of `kind`, last written `age` seconds ago.
fn agent(d: &Path, id: &str, kind: &str, age: u64) {
    ending(d, id, &json!({ "type": kind }), age);
}

// A transcript whose last record is `last`, written `age` seconds ago.
fn ending(d: &Path, id: &str, last: &Value, age: u64) {
    let p = d.join(format!("agent-{id}.jsonl"));
    std::fs::write(&p, format!("{{\"type\":\"assistant\"}}\n{last}\n")).unwrap();
    let f = std::fs::File::options().write(true).open(&p).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(age))
        .unwrap();
}

fn limits() -> Limits {
    Limits::from_env(&|_| None)
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// Asserts AGENT_STALL_REPORTED.stall_shape.
#[test]
fn the_limits_read_the_environment() {
    let l = limits();
    assert!(l.stale == 300 && l.recent == 172_800 && l.ticks.is_none());
    let set = Limits::from_env(&|k| {
        (k == "AGENT_STALE_S" || k == "AGENT_TICK_S" || k == "AGENT_WATCH_TICKS")
            .then(|| "2".to_owned())
    });
    assert!(set.stale == 2 && set.ticks == Some(2));
}

// Asserts AGENT_STALL_REPORTED.stall_shape.
#[test]
fn only_a_transcript_ending_on_a_user_record_and_standing_still_is_stalled() {
    let d = dir("shape");
    agent(&d, "stall", "user", 600);
    agent(&d, "done", "assistant", 600);
    agent(&d, "live", "user", 0);
    agent(&d, "old", "user", 259_200);
    std::fs::write(d.join("notes.txt"), "").unwrap();
    let got = report(&d, &limits(), Look::All, None);
    assert!(
        got.len() == 1
            && got[0].contains("STALLED stall:")
            && got[0].contains("TaskStop")
            && got[0].ends_with(&format!("ack {} stall", d.display()))
    );
    assert!(report(Path::new("/no/such/dir"), &limits(), Look::All, None).is_empty());
}

// An agent a workflow launched writes under `workflows/<run>/`: its stall is reported with its run, listed and acknowledged as the
// session's own agents' are.
// Asserts AGENT_STALL_REPORTED.stall_reported.
// Asserts AGENT_STALL_REPORTED.ack_ends_it.
// Asserts AGENT_STALL_REPORTED.pending_listed.
#[test]
fn a_stalled_agent_of_a_workflow_is_reported() {
    let d = dir("workflow");
    let run = d.join("workflows/wf_1");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(d.join("workflows/note.txt"), "").unwrap();
    std::fs::write(run.join("journal.jsonl"), "").unwrap();
    agent(&d, "own", "user", 600);
    agent(&run, "hung", "user", 600);
    agent(&run, "live", "user", 0);
    let got = report(&d, &limits(), Look::All, None);
    assert_eq!(got.len(), 2);
    assert!(got[0].contains("STALLED hung:") && got[0].contains("resumeFromRunId wf_1"));
    assert!(got[0].ends_with(&format!("ack {} hung", d.display())));
    assert!(got[1].contains("STALLED own:") && !got[1].contains("resumeFromRunId"));
    let at = d.to_str().unwrap();
    assert_eq!(cli(&args(&["pending", at])).stdout, "hung\nlive\nown\n");
    assert_eq!(cli(&args(&["ack", at, "hung"])).code, 0);
    assert_eq!(report(&d, &limits(), Look::All, None).len(), 1);
}

// A `user` record that ends its agent's work is no stall: a structured answer taken, or the last word of an agent that was stopped.
// A request to the model that got no reply is one.
// Asserts AGENT_STALL_REPORTED.stall_shape.
#[test]
fn a_stall_is_a_record_that_waits_for_a_reply() {
    let d = dir("ended");
    let result = json!([{"type": "tool_result", "content": "Structured output provided"}]);
    let answer =
        |ends: bool| json!({"type": "user", "toolEndsTurn": ends, "message": {"content": result}});
    ending(&d, "answered", &answer(true), 600);
    for (id, text) in [
        ("stopped", "[Request interrupted by user]"),
        ("cut", "[Request interrupted by user for tool use]"),
    ] {
        let said =
            json!({"type": "user", "message": {"content": [{"type": "text", "text": text}]}});
        ending(&d, id, &said, 600);
    }
    assert!(report(&d, &limits(), Look::All, None).is_empty());
    ending(&d, "waiting", &answer(false), 600);
    agent(&d, "asked", "api-request", 600);
    let got = report(&d, &limits(), Look::All, None);
    assert!(got.len() == 2 && got[0].contains("STALLED asked:"));
}

// Asserts AGENT_STALL_REPORTED.ack_ends_it.
// Asserts AGENT_STALL_REPORTED.watched_midturn.
#[test]
fn an_acked_stall_is_silent_and_a_watch_says_each_stall_once() {
    let d = dir("once");
    agent(&d, "a", "user", 600);
    let mut seen = HashSet::new();
    assert_eq!(report(&d, &limits(), Look::All, Some(&mut seen)).len(), 1);
    assert!(report(&d, &limits(), Look::All, Some(&mut seen)).is_empty());
    agent(&d, "a", "user", 0);
    assert!(report(&d, &limits(), Look::All, Some(&mut seen)).is_empty() && seen.is_empty());
    agent(&d, "a", "user", 600);
    assert_eq!(report(&d, &limits(), Look::All, Some(&mut seen)).len(), 1);
    assert_eq!(cli(&args(&["ack", d.to_str().unwrap(), "a"])).code, 0);
    assert!(report(&d, &limits(), Look::All, None).is_empty());
}

// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn the_last_record_is_read_whole_from_the_end() {
    let d = dir("last");
    let long = format!(
        "{{\"type\":\"user\",\"x\":\"{}\"}}\n\n",
        "y".repeat(200_000)
    );
    let p = d.join("agent-long.jsonl");
    std::fs::write(&p, format!("{{\"type\":\"assistant\"}}\n{long}")).unwrap();
    assert_eq!(last_type(&p).as_deref(), Some("user"));
    let only = d.join("agent-only.jsonl");
    std::fs::write(&only, "{\"type\":\"user\"}").unwrap();
    assert_eq!(last_type(&only).as_deref(), Some("user"));
    for (name, text) in [
        ("empty", ""),
        ("bad", "{"),
        ("untyped", "{}"),
        ("blank", "{\"type\":\"\"}"),
    ] {
        let q = d.join(name);
        std::fs::write(&q, text).unwrap();
        assert_eq!(last_type(&q), None);
    }
    assert_eq!(last_type(&d.join("missing")), None);
    let folder = d.join("agent-folder.jsonl");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(last_type(&folder), None);
    assert!(scan(&d, 0, u64::MAX, Look::All)
        .iter()
        .any(|s| s.id == "folder" && s.kind == "-"));
}

// Asserts AGENT_STALL_REPORTED.stall_reported.
#[test]
fn a_prompt_reports_the_sessions_stalls_and_records_them() {
    let d = dir("prompt");
    let top = d.parent().unwrap().to_string_lossy().into_owned();
    let event = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({"transcript_path": format!("{top}.jsonl")}),
    };
    let s = Session::from_input(&event.input);
    let l = limits();
    assert!(judge(&event, &s, &l).is_empty());
    agent(&d, "s", "user", 600);
    let got = judge(&event, &s, &l);
    assert!(
        matches!(&got[..], [Answer::Print(t)] if t.starts_with("agent-stall: STALLED s:") && t.ends_with(" s"))
    );
    let none = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    assert!(decide(&none, &Session::from_input(&none.input)).is_empty());
}

// Asserts AGENT_STALL_REPORTED.pending_listed.
// Asserts AGENT_STALL_REPORTED.watched_midturn.
#[test]
fn the_command_line_answers_each_mode() {
    let d = dir("cli");
    let at = d.to_str().unwrap();
    agent(&d, "w", "user", 600);
    agent(&d, "f", "assistant", 600);
    let check = cli(&args(&["check", at]));
    assert!(
        check.code == 0 && check.stdout.starts_with("STALLED w:") && check.stdout.ends_with('\n')
    );
    assert_eq!(cli(&args(&["pending", at])).stdout, "w\n");
    assert_eq!(cli(&args(&["ack", "/proc/nope/x", "i"])).code, 1);
    // the test thread's own environment, not the process's
    karo_text::env::set("AGENT_WATCH_TICKS", "2");
    karo_text::env::set("AGENT_TICK_S", "0");
    assert_eq!(cli(&args(&["watch", at])).code, 0);
    assert_eq!(cli(&args(&["ack", at])).code, 2);
    assert_eq!(cli(&args(&[])).code, 2);
}

// A short last record is found in a few kilobytes from the end, not a 64 KiB step: a prompt may read hundreds of transcripts.
// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn a_short_last_record_is_read_in_a_few_kilobytes() {
    let d = dir("short");
    let p = d.join("agent-big.jsonl");
    let body = format!("{{\"x\":\"{}\"}}\n", "y".repeat(100));
    std::fs::write(&p, format!("{}{{\"type\":\"user\"}}\n", body.repeat(2_000))).unwrap();
    let (line, read) = karo_os::transcript::last_line(&p).unwrap();
    assert_eq!(line, b"{\"type\":\"user\"}");
    assert!(read <= 4_096, "read {read} bytes");
}

// A stale transcript's last type is read once and kept while its time and size stand, and read again once it moves. Where the kept
// file does not parse, every stale transcript is read again.
// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn a_stale_transcript_is_read_again_only_when_it_moves() {
    let d = dir("kept");
    agent(&d, "a", "user", 600);
    let kind = |d: &Path| scan(d, 300, u64::MAX, Look::All)[0].kind.clone();
    assert_eq!(kind(&d), "user");
    let p = d.join("agent-a.jsonl");
    let at = std::fs::metadata(&p).unwrap().modified().unwrap();
    std::fs::write(&p, "{\"type\":\"assistant\"}\n{\"type\":\"xxxx\"}\n").unwrap();
    let f = std::fs::File::options().write(true).open(&p).unwrap();
    f.set_modified(at).unwrap();
    assert_eq!(kind(&d), "user", "the same time and size: kept, not read");
    agent(&d, "a", "assistant", 600);
    assert_eq!(kind(&d), "assistant", "moved: read again");
    std::fs::write(d.join("../stall-types.json"), "not json").unwrap();
    assert_eq!(kind(&d), "assistant");
}

// A prompt asks a settled transcript's time once in [`SHARES`] prompts, so an agent that ended, or one past the two days, and was
// sent a new message is named within that many. One that ended lately, or still waits, is looked at every time, and so is every one
// by a scan run by hand.
// Asserts AGENT_STALL_REPORTED.settled_in_turn.
#[test]
fn a_settled_transcript_is_looked_at_in_its_turn_alone() {
    let d = dir("turn");
    let shares = 0..SHARES;
    for (id, age) in [("done", 10_000), ("old", 259_200), ("lately", 600)] {
        agent(&d, id, "assistant", age);
    }
    agent(&d, "waits", "user", 10_000);
    let named = |look: Look| {
        report(&d, &limits(), look, None)
            .iter()
            .map(|l| l.split(':').next().unwrap().replace("STALLED ", ""))
            .collect::<Vec<_>>()
    };
    assert_eq!(named(Look::Share(0)), ["waits"]);
    for id in ["done", "old", "lately"] {
        agent(&d, id, "user", 600);
    }
    let kept = std::fs::read(d.join("../stall-types.json")).unwrap();
    let turns: Vec<Vec<String>> = shares
        .map(|t| {
            std::fs::write(d.join("../stall-types.json"), &kept).unwrap();
            named(Look::Share(t))
        })
        .collect();
    let times = |id: &str| turns.iter().filter(|t| t.iter().any(|n| n == id)).count();
    assert_eq!(
        (times("done"), times("old"), times("lately"), times("waits")),
        (1, 1, 8, 8)
    );
    std::fs::write(d.join("../stall-types.json"), &kept).unwrap();
    assert_eq!(named(Look::All), ["done", "lately", "old", "waits"]);
}

// Each prompt takes the next turn; a turn that cannot be read begins again.
// Asserts AGENT_STALL_REPORTED.settled_in_turn.
#[test]
fn each_prompt_takes_the_next_turn() {
    let d = dir("next");
    assert_eq!([next_turn(&d), next_turn(&d), next_turn(&d)], [0, 1, 2]);
    std::fs::write(d.join("../stall-turn"), "no number").unwrap();
    assert_eq!(next_turn(&d), 0);
}
