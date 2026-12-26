// The line on a turn the GM did not start: which prompts say it, and that a turn says it once.

use serde_json::{json, Value};

use super::{listed, note, LINE, MARKED};
use crate::guards::escalation_hooks::{judge, woken::JUDGE};
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane_facts::shown;
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;

const NOTICE: &str = "<task-notification>\n<task-id>b1</task-id>";
const PEER: &str = "<cross-session-message from=\"u\">done</cross-session-message>";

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

// Would catch a job's end, another session's message or the session's timer that says nothing, before the harness has written the prompt's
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
    assert!(said(&[wrote(), ended(), fired.clone()], "CHECK"));
    assert!(!said(&[wrote(), ended()], "Go on"));
    // the record written
    assert!(said(&[ended(), opened("task-notification")], NOTICE));
    assert!(said(&[ended(), opened("peer")], PEER));
    assert!(said(&[ended(), fired, timed], "CHECK"));
    assert!(!said(&[ended(), opened("human")], "Go on"));
    // a turn of another prompt's that the GM broke off before a word of it was written
    assert!(!said(&[ended(), interrupted], "Go on"));
    let timer = json!({"type": "user", "scheduledTaskId": "f9", "message": {"content": "CHECK"}});
    assert!(!said(&[ended(), timer], "Go on"));
    let fire = json!({"type": "system", "subtype": "scheduled_task_fire", "prompt": "CHECK"});
    assert!(!said(&[ended(), fire], "Go on"));
}

// Would catch a timer whose prompt is longer than its mark keeps read as the GM's own, which showed them all that turn wrote and threw
// away the list of what was held; and a short timer's prompt taken for the start of what the GM typed.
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
    assert_eq!(asked(""), [Answer::Print(LINE.to_owned())]);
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

    // What the screen shows of a message's first line; none where it stands.
    fn shows(&self, id: &str, line: &str) -> Option<String> {
        let more = json!({"message_id": id, "index": 0, "final": true, "delta": line});
        let got = self.event("MessageDisplay", more);
        let Some(Answer::Print(out)) = got.first() else {
            assert!(got.is_empty());
            return None;
        };
        let out: Value = serde_json::from_str(out).unwrap();
        assert_eq!(out["hookSpecificOutput"]["hookEventName"], "MessageDisplay");
        let text = &out["hookSpecificOutput"]["displayContent"];
        Some(text.as_str().unwrap().to_owned())
    }
}

// Would catch a routine line of a job's end on the GM's screen, their news held back, a subagent's text touched, or a held text never
// told of.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_quiet_turn_shows_only_what_a_mark_opens() {
    let t = Told::new("unasked-shows");
    assert_eq!(t.shows("a", "Before any prompt."), None);
    t.prompt(NOTICE);
    assert_eq!(t.shows("b", "Queued as S1.").as_deref(), Some(""));
    assert_eq!(
        t.shows("c", "CHANGED: it is in.").as_deref(),
        Some("it is in.")
    );
    let sub = json!({"agent_id": "a1", "message_id": "d", "delta": "x"});
    assert!(t.event("MessageDisplay", sub).is_empty());
    // the ended day's figure with it, once
    std::fs::create_dir_all(l7r_text::names::lane_dir(&t.d.join(".git"))).unwrap();
    shown::day_ended(&t.d.join(".git"), "yesterday: 3\n");
    let line = listed(&["Queued as S1.".to_owned()]).unwrap();
    assert_eq!(
        t.prompt("Go on"),
        [Answer::Print(format!("{line}\nyesterday: 3"))]
    );
    assert!(t.prompt("Go on").is_empty());
}

// Would catch a hook's wake that shows the GM nothing of what came or asks for no verdict, a verdict held back, and one asked where a job's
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
        [Answer::Print(format!("{LINE}\n{JUDGE}")), shown.clone()]
    );
    let not = "NOT NEEDED: it was filled.";
    assert_eq!(t.shows("a", not), Some(format!("{not}\n")));
    std::fs::write(&t.at, format!("{}\n{}\n", ended(), wrote())).unwrap();
    assert_eq!(t.prompt(wake), [shown]);
    std::fs::write(&t.at, format!("{}\n", ended())).unwrap();
    assert_eq!(t.prompt(NOTICE), [Answer::Print(LINE.to_owned())]);
    assert_eq!(t.shows("b", not).as_deref(), Some(""));
}

// Would catch an answer to the GM withheld: after their prompt nothing is, also where it comes while a quiet turn runs or breaks it off.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_typed_prompt_shows_everything() {
    let t = Told::new("unasked-typed");
    t.prompt(NOTICE);
    std::fs::write(&t.at, format!("{}\n{}\n", ended(), wrote())).unwrap();
    assert!(t.prompt("And the lane?").is_empty());
    assert_eq!(t.shows("a", "It runs."), None);
    // a notice that arrives in the GM's turn leaves it theirs
    assert!(t.prompt(NOTICE).is_empty());
    assert_eq!(t.shows("b", "It runs."), None);
}

// Would catch a Stop that judges words the GM was not shown, or passes the same offer where it was shown; and a refused one that does not
// say how the rewritten message is shown.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_held_message_offers_nothing() {
    let t = Told::new("unasked-stop");
    t.prompt(NOTICE);
    let stop = |said: &str| t.event("Stop", json!({"last_assistant_message": said}));
    assert!(stop("I can revert it if you want.").is_empty());
    let shown = stop("CHANGED: it is in. I can revert it if you want.");
    let [Answer::Refuse(why)] = &shown[..] else {
        unreachable!("{shown:?}")
    };
    assert!(why.starts_with("OFFER UNFILTERED") && why.ends_with(MARKED));
}

// Would catch the list growing with the texts held, or the line's words parting from those the count of turns looks for.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn the_list_names_the_last_five() {
    let held: Vec<String> = (0..20).map(|n| format!("line {n}.")).collect();
    let said = listed(&held).unwrap();
    assert!(said.contains("20 of your messages, the last 5") && said.contains("- line 15.\n"));
    assert!(!said.contains("line 14."));
    assert_eq!(listed(&[]), None);
    assert!(LINE.contains(shown::HELD_WORDS));
}
