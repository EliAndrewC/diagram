// The line on a turn the GM did not start: which prompts say it, and that a turn says it once.

use serde_json::{json, Value};

use super::{note, LINE};
use crate::guards::escalation_hooks::{judge, woken::JUDGE};
use karo_hooks::protocol::{Answer, Event};
use karo_lane_facts::shown;
use karo_os::session::Session;
use karo_os::tempdir::TempDir;

const NOTICE: &str = "<task-notification>\n<task-id>b1</task-id>";
const PEER: &str = "<cross-session-message from=\"u\">done</cross-session-message>";
const HELPER: &str = "<agent-message from=\"a8e\">\nKeep it from a builder.\n</agent-message>";

// The line as a turn that no hook's wake opened has it.
fn plain() -> Answer {
    Answer::Print(LINE.to_owned())
}

fn ended() -> Value {
    json!({"type": "system", "subtype": "turn_duration"})
}

fn wrote() -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "Done."}]}})
}

fn opened(origin: &str) -> Value {
    json!({"type": "user", "origin": {"kind": origin}, "message": {"content": "words"}})
}

fn queued(origin: &str) -> Value {
    json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": origin}}})
}

// Whether the line is said at `prompt` over a transcript of `records`.
fn said(records: &[Value], prompt: &str) -> bool {
    let d = TempDir::new("escalation-unasked");
    let at = d.join("t.jsonl");
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(&at, lines.join("\n") + "\n").unwrap();
    note(prompt, &at.to_string_lossy()).is_some()
}

// Would catch a job's end, another session's message, a helper's (2026-12-25T22:49Z) or the session's timer that says nothing, before the harness has written the prompt's
// record and after; and the line said to a prompt the GM typed.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_turn_the_gm_did_not_start_says_it() {
    let hook = json!({"type": "attachment", "attachment": {"type": "hook_success"}});
    let interrupted = opened("task-notification");
    let summary = json!({"type": "system", "subtype": "away_summary"});
    let fired = json!({"type": "system", "subtype": "scheduled_task_fire"});
    let timed = json!({"type": "user", "scheduledTaskId": "f9", "message": {"content": "CHECK"}});
    // the record not yet written: the last turn's end stands last, or what the harness adds after it
    assert!(said(&[wrote(), ended()], NOTICE));
    assert!(said(&[wrote(), ended(), summary, hook], NOTICE));
    assert!(said(&[wrote(), ended()], PEER));
    assert!(said(&[wrote(), ended()], HELPER));
    assert!(said(&[wrote(), ended(), fired.clone()], "CHECK"));
    assert!(!said(&[wrote(), ended()], "Go on"));
    // the record written
    assert!(said(&[ended(), opened("task-notification")], NOTICE));
    assert!(said(&[ended(), opened("peer")], PEER));
    assert!(said(&[ended(), opened("peer")], HELPER));
    assert!(said(&[ended(), fired, timed], "CHECK"));
    assert!(!said(&[ended(), opened("human")], "Go on"));
    // a turn of another prompt's that the GM broke off before a word of it was written
    assert!(!said(&[ended(), interrupted], "Go on"));
    let timer = json!({"type": "user", "scheduledTaskId": "f9", "message": {"content": "CHECK"}});
    assert!(!said(&[ended(), timer], "Go on"));
    let fire = json!({"type": "system", "subtype": "scheduled_task_fire", "prompt": "CHECK"});
    assert!(!said(&[ended(), fire], "Go on"));
}

// Would catch a timer whose prompt is longer than its mark keeps read as the GM's own, and a short timer's prompt taken for the start of what the GM typed.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_timers_long_prompt_is_known_by_the_start_its_mark_keeps() {
    let long = format!("PROGRESS CHECK {}", "one command to read, ".repeat(30));
    let fire =
        |own: &str| json!({"type": "system", "subtype": "scheduled_task_fire", "prompt": own});
    assert!(said(&[wrote(), ended(), fire(&long[..200])], &long));
    assert!(!said(&[wrote(), ended(), fire(&long[..200])], "Go on"));
    assert!(!said(&[wrote(), ended(), fire("Go")], "Go on"));
}

// Would catch a notice that comes in the middle of a turn, the GM's or another, saying the line there; and one said where no transcript
// reads.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_notice_within_a_turn_says_nothing() {
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result"}]}});
    let start = [ended(), opened("human")];
    for last in [
        wrote(),
        result,
        queued("human"),
        queued("task-notification"),
    ] {
        let records = [&start[..], std::slice::from_ref(&last)].concat();
        assert!(!said(&records, NOTICE), "{last}");
    }
    assert!(!said(&start, NOTICE));
    assert!(!said(&[], NOTICE));
    assert_eq!(note(NOTICE, "/nowhere/t.jsonl"), None);
}

// Would catch the line left out of what the prompt hook prints, or said to a subagent.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn the_prompt_hook_prints_it_to_the_session_alone() {
    let d = TempDir::new("escalation-unasked-hook");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let at = d.join("t.jsonl");
    std::fs::write(&at, format!("{}\n", ended())).unwrap();
    let asked = |agent: &str| {
        let e = Event {
            name: "UserPromptSubmit".to_owned(),
            input: json!({"session_id": "t", "prompt": NOTICE, "agent_id": agent, "transcript_path": at.to_string_lossy()}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    assert_eq!(asked(""), [plain()]);
    assert!(asked("a1").is_empty());
}

// The session's own events in `d`, in the order the harness sends them.
struct Told {
    d: TempDir,
    at: String,
}

impl Told {
    fn new(name: &str) -> Self {
        let d = TempDir::new(name);
        std::fs::create_dir_all(d.join(".git")).unwrap();
        let at = d.join("t.jsonl");
        std::fs::write(&at, format!("{}\n", ended())).unwrap();
        let at = at.to_string_lossy().into_owned();
        Self { d, at }
    }

    fn event(&self, name: &str, more: Value) -> Vec<Answer> {
        let mut input = json!({"session_id": "t", "transcript_path": self.at});
        for (k, v) in more.as_object().unwrap() {
            input[k] = v.clone();
        }
        let e = Event {
            name: name.to_owned(),
            input,
        };
        judge(&e, &Session::from_input(&e.input), &self.d)
    }

    fn prompt(&self, words: &str) -> Vec<Answer> {
        self.event("UserPromptSubmit", json!({"prompt": words}))
    }
}

// Would catch the ended day's figure given to a turn the GM did not start, lost, or said twice.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn the_gm_s_prompt_brings_the_ended_days_figure_once() {
    let t = Told::new("unasked-day");
    std::fs::create_dir_all(karo_text::names::lane_dir(&t.d.join(".git"))).unwrap();
    shown::day_ended(&t.d.join(".git"), "yesterday: 3\n");
    assert_eq!(t.prompt(NOTICE), [plain()]);
    assert_eq!(
        t.prompt("Go on"),
        [Answer::Print("yesterday: 3".to_owned())]
    );
    assert!(t.prompt("Go on").is_empty());
}

// Would catch a hook that takes any of the session's words off the GM's screen again: the event by which one can has no entry.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn no_hook_stands_between_the_session_s_words_and_the_screen() {
    let settings = include_str!("../../../../../../../.claude/settings.json");
    let settings: Value = serde_json::from_str(settings).unwrap();
    assert!(settings["hooks"]["Stop"].is_array());
    assert!(settings["hooks"]["MessageDisplay"].is_null());
}

// Would catch a hook's wake that shows the GM nothing of what came or asks for no verdict, or asks for one beside an end in a word, and one asked where a job's
// end opened the turn. A wake that comes while a turn runs is said on the screen, and asks for none.
// Asserts GM_ESCALATIONS_FILTERED.wake_said.
#[test]
fn a_hooks_wake_is_said_to_the_gm_and_judged_by_the_session() {
    let t = Told::new("unasked-wake");
    let wake = "<task-notification>\n<summary>Stop hook feedback</summary>\n</task-notification>\n<system-reminder>\nStop hook blocking \
                error from command \"Stop\": watchdog: a tree is free\n</system-reminder>";
    let shown = Answer::Show("Woken: a tree is free".to_owned());
    assert_eq!(
        t.prompt(wake),
        [Answer::Print(JUDGE.to_owned()), shown.clone()]
    );
    std::fs::write(&t.at, format!("{}\n{}\n", ended(), wrote())).unwrap();
    assert_eq!(t.prompt(wake), [shown]);
    std::fs::write(&t.at, format!("{}\n", ended())).unwrap();
    assert_eq!(t.prompt(NOTICE), [plain()]);
}

// Would catch an offer passed because the GM did not start the turn that made it: they are shown it.
// Asserts GM_ESCALATIONS_FILTERED.offer_significant.
#[test]
fn an_offer_in_a_turn_they_did_not_start_is_judged() {
    let t = Told::new("unasked-stop");
    t.prompt(NOTICE);
    let more = json!({"last_assistant_message": "It is in. I can revert it if you want."});
    let held = t.event("Stop", more);
    let [Answer::Refuse(why)] = &held[..] else {
        unreachable!("{held:?}")
    };
    assert!(why.starts_with("OFFER UNFILTERED"));
}

// Would catch the line taken by the count of turns for that of the days when texts were held, which would count none of them as shown.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn the_line_says_that_all_is_shown() {
    assert!(!LINE.contains(shown::HELD_WORDS));
    assert!(LINE.contains("is shown everything you write in it"));
}
