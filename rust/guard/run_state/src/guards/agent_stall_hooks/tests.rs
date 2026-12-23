// The decider on the suite's shapes (`tests/hooks/test-agent-stall-hooks.sh`, replayed through the shim, is the verdict).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{cli, decide, judge, last_line, last_type, report, scan, Limits};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

fn dir(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let root = l7r_base::tempdir::TempDir::new(&format!("guard-stall-{tag}"));
    let d = root.join("sess/subagents");
    std::fs::create_dir_all(&d).unwrap();
    root.hold(d)
}

// A transcript ending on a record of `kind`, last written `age` seconds ago.
fn agent(d: &Path, id: &str, kind: &str, age: u64) {
    let p = d.join(format!("agent-{id}.jsonl"));
    std::fs::write(
        &p,
        format!("{{\"type\":\"assistant\"}}\n{{\"type\":\"{kind}\"}}\n"),
    )
    .unwrap();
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
    let got = report(&d, &limits(), None);
    assert!(
        got.len() == 1
            && got[0].contains("STALLED stall:")
            && got[0].contains("TaskStop")
            && got[0].ends_with(&format!("ack {} stall", d.display()))
    );
    assert!(report(Path::new("/no/such/dir"), &limits(), None).is_empty());
}

// Asserts AGENT_STALL_REPORTED.ack_ends_it.
// Asserts AGENT_STALL_REPORTED.watched_midturn.
#[test]
fn an_acked_stall_is_silent_and_a_watch_says_each_stall_once() {
    let d = dir("once");
    agent(&d, "a", "user", 600);
    let mut seen = HashSet::new();
    assert_eq!(report(&d, &limits(), Some(&mut seen)).len(), 1);
    assert!(report(&d, &limits(), Some(&mut seen)).is_empty());
    agent(&d, "a", "user", 0);
    assert!(report(&d, &limits(), Some(&mut seen)).is_empty() && seen.is_empty());
    agent(&d, "a", "user", 600);
    assert_eq!(report(&d, &limits(), Some(&mut seen)).len(), 1);
    assert_eq!(cli(&args(&["ack", d.to_str().unwrap(), "a"])).code, 0);
    assert!(report(&d, &limits(), None).is_empty());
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
    assert!(scan(&d, 0, u64::MAX)
        .iter()
        .any(|(id, _, kind)| id == "folder" && kind == "-"));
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
        matches!(&got[..], [Answer::Print(t)] if t.starts_with("agent-stall: STALLED s:") && t.ends_with("(scripts/hooks/agent-stall-hooks.sh)."))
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
    // the test thread's own environment (feature 451 T32), not the process's
    l7r_base::env::set("AGENT_WATCH_TICKS", "2");
    l7r_base::env::set("AGENT_TICK_S", "0");
    assert_eq!(cli(&args(&["watch", at])).code, 0);
    assert_eq!(cli(&args(&["ack", at])).code, 2);
    assert_eq!(cli(&args(&[])).code, 2);
}

// RED FIRST (477 T303): a short last record is found in a few kilobytes from the end, not a 64 KiB step - the 470 transcripts
// past `AGENT_STALE_S` of a day's session (their last lines 2.1 KB at the median, 26.6 KB at most, 2026-12-09) were 30 MB read at
// every prompt.
// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn a_short_last_record_is_read_in_a_few_kilobytes() {
    let d = dir("short");
    let p = d.join("agent-big.jsonl");
    let body = format!("{{\"x\":\"{}\"}}\n", "y".repeat(100));
    std::fs::write(&p, format!("{}{{\"type\":\"user\"}}\n", body.repeat(2_000))).unwrap();
    let (line, read) = last_line(&p).unwrap();
    assert_eq!(line, b"{\"type\":\"user\"}");
    assert!(read <= 4_096, "read {read} bytes");
}

// 501 T20: a stale transcript's last type is read once and kept while its time and size stand, read again once it moves; a kept
// record that does not parse reads every transcript.
// Asserts AGENT_STALL_REPORTED.moved_alone_read.
#[test]
fn a_stale_transcript_is_read_again_only_when_it_moves() {
    let d = dir("kept");
    agent(&d, "a", "user", 600);
    let kind = |d: &Path| scan(d, 300, u64::MAX)[0].2.clone();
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
