// The turns that drew a line on the GM's screen: which count, which are the GM's or marked news, and the stretch of time that is read.

use std::io::Write as _;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::cli;

pub(in crate::turns) const JOB: &str = "<task-notification>\n<task-id>bab12</task-id>";

pub(in crate::turns) fn at(minute: u32, mut r: Value) -> Value {
    r["timestamp"] = json!(format!("2026-12-25T12:{minute:02}:00.000Z"));
    r
}

pub(in crate::turns) fn sent(said: &str) -> Value {
    json!({"type": "user", "promptSource": "system", "message": {"content": said}})
}

pub(in crate::turns) fn from(kind: &str) -> Value {
    json!({"type": "user", "origin": {"kind": kind}, "message": {"content": "hello"}})
}

fn queued() -> Value {
    json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": "wait"}})
}

pub(in crate::turns) fn quiet() -> Value {
    let said = karo_lane_facts::shown::HELD_WORDS;
    json!({"type": "attachment", "attachment": {"hookEvent": "UserPromptSubmit", "content": said}})
}

pub(in crate::turns) fn wrote(said: &str) -> Value {
    json!({"type": "assistant", "requestId": "r", "message": {"content": [{"type": "text", "text": said}]}})
}

pub(in crate::turns) fn call() -> Value {
    json!({"type": "assistant", "requestId": "r", "message": {"content": [{"type": "tool_use", "name": "Bash"}]}})
}

// A clone whose counts name a transcript of `records`, and one the harness has deleted.
pub(in crate::turns) fn world(tag: &str, records: &[Value]) -> TempDir {
    let d = TempDir::new(tag);
    let lane = karo_text::names::lane_dir(&d);
    std::fs::create_dir_all(&lane).unwrap();
    let mut files = json!({});
    for name in ["s.jsonl", "gone.jsonl"] {
        files[d.join(name).display().to_string()] = json!({"at": 0});
    }
    let state = json!({"files": files}).to_string();
    std::fs::write(lane.join("turns.json"), state).unwrap();
    let mut f = std::fs::File::create(d.join("s.jsonl")).unwrap();
    writeln!(f, "a line with no time").unwrap();
    for r in records {
        writeln!(f, "{r}").unwrap();
    }
    d
}

fn last(d: &TempDir, since: &str, until: &str) -> String {
    let said = cli(d, (since, until), "2026-12-25T14:00:00Z");
    said.stdout.lines().last().unwrap().to_owned()
}

pub(in crate::turns) const NOON: &str = "2026-12-25T12:00:00Z";

// Would catch a held text taken for a quiet screen, news counted against the session, and a turn of the GM's own counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_turn_counts_where_it_drew_a_line_and_carried_no_marked_news() {
    let d = world(
        "screen-kinds",
        &[
            // a text held back: the notice is drawn all the same
            at(1, sent(JOB)),
            at(1, quiet()),
            at(1, wrote("Nothing to do.")),
            // news
            at(2, sent(JOB)),
            at(2, quiet()),
            at(2, wrote("CHANGED: the map is up.")),
            // another session's message, answered by nothing, and then one by a command
            at(3, from("peer")),
            at(4, from("peer")),
            at(4, call()),
            // the GM's own, and one they write into
            at(5, from("human")),
            at(5, call()),
            at(6, sent(JOB)),
            at(6, queued()),
            at(6, call()),
            // all shown, so no mark sets it apart
            at(7, sent(JOB)),
            at(7, wrote("CHANGED: the map is up.")),
        ],
    );
    let said = cli(&d, (NOON, "2026-12-25T13:00:00Z"), "");
    let lines: Vec<&str> = said.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "2026-12-25T12:01:00.000Z command: 0 texts shown, 0 tool calls",
            "2026-12-25T12:04:00.000Z session: 0 texts shown, 1 tool calls",
            "2026-12-25T12:07:00.000Z command: 1 texts shown, 0 tool calls",
            "3 of the 5 turns the GM did not start drew a line on their screen, in 1.0 hours",
            "BY CAUSE, an hour: command 2.0 ± 1.41, agent 0.0 ± 1.00, hook 0.0 ± 1.00, watchdog 0.0 ± 1.00, news 0.0 ± 1.00, session 1.0 ± 1.00, check 0.0 ± 1.00, other 0.0 ± 1.00",
            "NUMBER 3.0 ± 1.73, with its standard error",
            "NUMBER 3.0 WORK 3",
        ]
    );
}

// Would catch a wake that brings the GM news counted among the watchdog's others, or left out where the session answered it with nothing: a change
// that holds news back would then be judged by turns it cannot move, as S2441 was, or read as working with the wakes going on.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn the_turns_that_news_opened_have_a_rate_of_their_own() {
    let wake = |line: &str| {
        let label = "<summary>Stop hook feedback</summary>";
        sent(&format!("<task-notification>{label} \"Stop\": {line}"))
    };
    let d = world(
        "screen-news",
        &[
            at(1, wake("watchdog: news for the GM: it is live")),
            at(2, wake("watchdog: a tree is empty")),
            at(3, wake("watchdog: news for the GM: builds are slower")),
            at(3, wrote("Builds are slower.")),
            at(4, sent(JOB)),
        ],
    );
    let said = cli(&d, (NOON, "2026-12-25T14:00:00Z"), "");
    assert!(said.stdout.contains("\nBY CAUSE, an hour: command 0.5 ± 0.50, agent 0.0 ± 0.50, hook 0.0 ± 0.50, watchdog 0.5 ± 0.50, news 1.0 ± 0.71, session 0.0 ± 0.50, "));
    assert!(said.stdout.ends_with("\nNUMBER 2.0 WORK 1\n"));
}

// Would catch what the session said of a wake left off its line, by which the look at finished tasks tells a needless one from a right one.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_wake_s_line_ends_with_the_session_s_word_on_it() {
    let d = world(
        "screen-verdict",
        &[
            at(1, sent(JOB)),
            at(1, wrote("Filed as one.\nNOT NEEDED: a job does it")),
            at(1, wrote("NEEDED: no")),
        ],
    );
    let said = cli(&d, (NOON, "2026-12-25T13:00:00Z"), "");
    let first = said.stdout.lines().next().unwrap();
    assert!(first.ends_with("0 tool calls, NOT NEEDED: a job does it"));
}

// Would catch a rate over other hours than those asked, and a turn that began before them counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn only_the_stretch_asked_for_is_read() {
    let d = world(
        "screen-window",
        &[at(1, sent(JOB)), at(31, call()), at(40, sent(JOB))],
    );
    let half = "2026-12-25T12:30:00Z";
    assert_eq!(last(&d, half, "2026-12-25T13:00:00Z"), "NUMBER 2.0 WORK 1");
    // now, where no end is given: 14:00
    assert_eq!(last(&d, NOON, ""), "NUMBER 1.0 WORK 2");
}

// Would catch a figure given for a stretch that is none, or for a transcript that could not be read.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_or_a_transcript_that_cannot_be_read_is_refused() {
    let d = world("screen-refused", &[]);
    for (since, until) in [("", ""), (NOON, NOON), (NOON, "soon")] {
        let said = cli(&d, (since, until), "2026-12-25T14:00:00Z");
        assert_eq!(said.code, 2);
        assert!(said.stderr.contains("is no stretch of time"));
    }
    std::fs::create_dir(d.join("gone.jsonl")).unwrap();
    let said = cli(&d, (NOON, ""), "2026-12-25T14:00:00Z");
    assert!(said.stderr.contains("could not be read"));
}
