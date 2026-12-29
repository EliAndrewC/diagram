// The program's answers by the hook protocol. What each guard judges is its own tests'.

use serde_json::{json, Value};

use super::{all, answer, judge, NAME};
use l7r_hooks::protocol::{Answer, Event, Guard, OnPass};
use l7r_os::session::Session;

fn asked(words: &[&str], input: &[u8]) -> (i32, String, String) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = answer(&words, &mut &*input);
    (r.code, r.stdout, r.stderr)
}

// Catches a mistyped line of the list, or an input cut short, that would refuse every call: only exit 2 refuses.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn words_and_input_it_does_not_know_are_no_verdict() {
    for words in [&[] as &[&str], &["judge", "more"]] {
        let (code, _, said) = asked(words, b"{}");
        assert_eq!(code, 64);
        assert!(said.starts_with(&format!("usage: {NAME} judge")), "{said}");
    }
    for input in [b"{" as &[u8], &[0xff]] {
        let (code, _, said) = asked(&["judge"], input);
        assert_eq!(code, 1);
        assert!(said.contains("the input: "), "{said}");
    }
}

// Catches a guard this program leaves out, and one asked at the event the list names for now, which would judge a call twice.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_call_is_refused_and_a_subagent_s_start_asks_no_guard() {
    l7r_os::log::quiet();
    let input = |event: &str| {
        json!({"hook_event_name": event, "tool_name": "Bash",
            "tool_input": {"command": "make budget-change PHASE=web"}})
        .to_string()
    };
    let (code, out, why) = asked(&["judge"], input("PreToolUse").as_bytes());
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(why.contains("no WORDS= given"), "{why}");
    assert_eq!(
        asked(&["judge"], input("SubagentStart").as_bytes()),
        (0, String::new(), String::new())
    );
    assert_eq!(all().len(), 12);
    assert!(all().iter().all(|g| !g.events.contains(&"SubagentStart")));
}

fn keeps(e: &Event, _: &Session) -> Vec<Answer> {
    let mut said = vec![Answer::OnPass(OnPass {
        apply: drop_it,
        with: json!({"id": 7}),
    })];
    match e.input["say"].as_str() {
        Some("print") => said.push(Answer::Print("plain".to_owned())),
        Some("notice") => said.push(Answer::Notice("told".to_owned())),
        Some("refuse") => said.push(Answer::Refuse("no".to_owned())),
        _ => {}
    }
    said
}

fn drop_it(_: &Value) {}

// Catches a dispatch counted by this program though a guard of `l7r-guard` refuses it afterwards, and words lost beside what is kept.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn what_is_written_once_the_call_has_passed_is_handed_back() {
    drop_it(&Value::Null);
    let guards = [Guard {
        name: "keeps",
        events: &["PreToolUse"],
        matcher: "*",
        decide: keeps,
    }];
    let say = |what: &str| {
        let input = json!({"hook_event_name": "PreToolUse", "tool_name": "Agent", "say": what});
        judge(input, &guards)
    };
    let out = |what: &str| serde_json::from_str::<Value>(&say(what).stdout).unwrap();
    assert_eq!(out(""), json!({"onPass": [{"id": 7}]}));
    assert_eq!(out("print")["systemMessage"], "plain");
    let notice = out("notice");
    assert_eq!(notice["hookSpecificOutput"]["additionalContext"], "told");
    assert_eq!(notice["onPass"], json!([{"id": 7}]));
    let refused = say("refuse");
    assert_eq!((refused.code, refused.stdout.as_str()), (2, ""));
}

// Catches a kept write that is never made: the dispatch comes back with the call passed, and is marked so.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn what_was_kept_is_written_when_it_comes_back() {
    let d = l7r_os::testkit::dir("maps-guards-passed");
    let root = d.canonicalize().unwrap();
    assert!(l7r_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q"]).ok());
    let state = l7r_check_rounds::checks::state_path(&root.to_string_lossy()).unwrap();
    let row = json!({"dispatches": {"t1": {"check": "record-format", "t": l7r_os::iso::now()}}});
    std::fs::write(&state, row.to_string()).unwrap();
    let with = json!({"tool_use_id": "t1", "cwd": root, "tool_name": "Agent"});
    let input = json!({"hook_event_name": "OnPass", "with": [with]}).to_string();
    assert_eq!(asked(&["judge"], input.as_bytes()).0, 0);
    let passed = &l7r_check_rounds::checks::load(&state)["dispatches"]["t1"]["passed"];
    assert_eq!(passed, &json!(true));
}
