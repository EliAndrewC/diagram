use serde_json::{json, Value};

use super::{run, Answer, Event, Guard, Reply};
use crate::session::Session;

fn bash(command: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": command}}),
    }
}

fn refuse(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Refuse("no".to_owned())]
}
fn refuse_too(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Refuse("nor this".to_owned())]
}
fn upper(e: &Event, _: &Session) -> Vec<Answer> {
    let c = e.input["tool_input"]["command"]
        .as_str()
        .unwrap_or_default()
        .to_uppercase();
    vec![Answer::Rewrite(json!({ "command": c }))]
}
fn suffix(e: &Event, _: &Session) -> Vec<Answer> {
    let c = e.input["tool_input"]["command"]
        .as_str()
        .unwrap_or_default();
    vec![Answer::Rewrite(json!({ "command": format!("{c} !") }))]
}
fn note(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Notice("a notice".to_owned())]
}
fn note_too(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Notice("another".to_owned())]
}
fn hold(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::StopBlock("held".to_owned())]
}
fn allow(_: &Event, _: &Session) -> Vec<Answer> {
    Vec::new()
}

fn guard(decide: fn(&Event, &Session) -> Vec<Answer>) -> Guard {
    Guard {
        name: "g",
        events: &["PreToolUse", "Stop"],
        matcher: "Bash|Edit",
        decide,
    }
}

fn out(r: &Reply) -> Value {
    serde_json::from_str(&r.stdout).unwrap()
}

#[test]
fn no_guard_allows_with_no_output() {
    let none = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    assert_eq!(run(&mut bash("ls"), &[]), none);
    assert_eq!(run(&mut bash("ls"), &[guard(allow)]), none);
}

#[test]
fn every_refusal_is_reported_and_wins() {
    let r = run(
        &mut bash("ls"),
        &[guard(note), guard(refuse), guard(upper), guard(refuse_too)],
    );
    assert_eq!(
        (r.code, r.stderr.as_str(), r.stdout.as_str()),
        (2, "no\n\nnor this", "")
    );
}

#[test]
fn rewrites_apply_in_order_and_a_later_guard_sees_the_earlier() {
    let r = run(&mut bash("ls"), &[guard(upper), guard(suffix)]);
    let want = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": {"command": "LS !"}}});
    assert_eq!(out(&r), want);
}

#[test]
fn notices_join_and_ride_with_a_rewrite() {
    let r = run(
        &mut bash("ls"),
        &[guard(note), guard(upper), guard(note_too)],
    );
    let o = out(&r);
    assert_eq!(
        o["hookSpecificOutput"]["additionalContext"],
        "a notice\n\nanother"
    );
    assert_eq!(
        o["hookSpecificOutput"]["updatedInput"],
        json!({"command": "LS"})
    );
}

#[test]
fn a_stop_block_joins_its_reasons() {
    let mut e = Event {
        name: "Stop".to_owned(),
        input: json!({}),
    };
    let one = Guard {
        name: "s",
        events: &["Stop"],
        matcher: "*",
        decide: hold,
    };
    let two = Guard {
        name: "s2",
        events: &["Stop"],
        matcher: "*",
        decide: hold,
    };
    let r = run(&mut e, &[one, two]);
    assert_eq!(
        out(&r),
        json!({"decision": "block", "reason": "held\n\nheld"})
    );
}

#[test]
fn a_guard_decides_only_its_events_and_its_tools() {
    let g = guard(refuse);
    assert!(g.takes(&bash("ls")));
    let mut read = bash("ls");
    read.input["tool_name"] = json!("Read");
    assert!(!g.takes(&read) && read.tool() == "Read");
    let prompt = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    assert!(!g.takes(&prompt) && prompt.tool().is_empty());
    let stop = Event {
        name: "Stop".to_owned(),
        input: json!({}),
    };
    assert!(g.takes(&stop));
}

// GUARD_EDIT_OK: feature 461 T152 - fixing a lost block: RED FIRST, a guard's printed line at a Stop no longer drops another's block
/// RED FIRST (461 T152): a guard that prints at a Stop (finished-run's reminder, pool-idle's standing hold) no longer drops
/// another guard's block of the same Stop: the block is the reply, the printed line after its reason.
#[test]
fn a_stop_block_wins_over_a_printed_line_and_carries_it() {
    let mut e = Event {
        name: "Stop".to_owned(),
        input: json!({}),
    };
    let prints = Guard {
        name: "p",
        events: &["Stop"],
        matcher: "*",
        decide: say,
    };
    let holds = Guard {
        name: "s",
        events: &["Stop"],
        matcher: "*",
        decide: hold,
    };
    let r = run(&mut e, &[prints, holds]);
    assert_eq!(
        out(&r),
        json!({"decision": "block", "reason": "held\n\nsubset_pending=0"})
    );
}

fn say(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Print("subset_pending=0".to_owned())]
}

// GUARD_EDIT_OK: feature 461 T152 - fixing a lost notice: RED FIRST, a guard's printed line at a prompt no longer drops another's notice
/// RED FIRST (461 T152): a guard that prints at a prompt (clone-sync's lines, a standing lane hold's among them) no longer drops
/// another guard's notice of the same prompt, nor a rewrite: the printed line is first among the notices. At a Stop, where a
/// notice would keep the turn going, the printed line is the reply as it was.
#[test]
fn a_printed_line_is_said_with_another_guard_s_notice_and_rewrite() {
    let guards = |event: &'static str| {
        [
            Guard {
                name: "n",
                events: &["UserPromptSubmit", "Stop", "PreToolUse"],
                matcher: "*",
                decide: if event == "PreToolUse" { to_b } else { note },
            },
            Guard {
                name: "p",
                events: &["UserPromptSubmit", "Stop", "PreToolUse"],
                matcher: "*",
                decide: say,
            },
        ]
    };
    let ask = |name: &'static str| {
        let mut e = Event {
            name: name.to_owned(),
            input: json!({"tool_input": {"command": "a"}}),
        };
        run(&mut e, &guards(name))
    };
    assert_eq!(
        out(&ask("UserPromptSubmit")),
        json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "subset_pending=0\n\na notice"}})
    );
    assert_eq!(
        out(&ask("PreToolUse")),
        json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": {"command": "b"}, "additionalContext": "subset_pending=0"}})
    );
    assert_eq!(ask("Stop").stdout, "subset_pending=0");
}

fn to_b(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Rewrite(json!({"command": "b"}))]
}

#[test]
fn a_hand_run_mode_prints_its_text_as_it_is() {
    let mut e = Event {
        name: "status".to_owned(),
        input: json!({}),
    };
    let g = Guard {
        name: "s",
        events: &["status"],
        matcher: "*",
        decide: say,
    };
    assert_eq!(run(&mut e, &[g]).stdout, "subset_pending=0");
}

fn every(_: &Event, _: &Session) -> Vec<Answer> {
    vec![
        Answer::Refuse("no".to_owned()),
        Answer::StopBlock("held".to_owned()),
        Answer::Notice("a notice".to_owned()),
        Answer::Print("printed".to_owned()),
        Answer::Rewrite(json!({})),
    ]
}

#[test]
fn a_suite_run_keeps_each_message_for_its_budget_and_a_session_keeps_none() {
    let d = crate::tempdir::TempDir::new("protocol-corpus");
    let g = |events: &'static [&'static str]| Guard {
        name: "kept-hooks",
        events,
        matcher: "*",
        decide: every,
    };
    // no corpus named: nothing is written
    let _ = run(&mut bash("x"), &[g(&["PreToolUse"])]);
    assert!(!d.join("messages.jsonl").exists());
    crate::env::set("L7R_MESSAGE_CORPUS", d.join("m").as_os_str());
    let _ = run(&mut bash("x"), &[g(&["PreToolUse"])]);
    let mut prompt = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    let _ = run(&mut prompt, &[g(&["UserPromptSubmit"])]);
    crate::env::unset("L7R_MESSAGE_CORPUS");
    let kept = std::fs::read_to_string(d.join("m/messages.jsonl")).unwrap();
    let lines: Vec<Value> = kept
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let kinds: Vec<(&str, &str)> = lines
        .iter()
        .map(|l| (l["event"].as_str().unwrap(), l["kind"].as_str().unwrap()))
        .collect();
    // a hand-run mode's printed answer is no hook's; a prompt's is its context
    assert_eq!(
        kinds,
        [
            ("PreToolUse", "refuse"),
            ("PreToolUse", "block"),
            ("PreToolUse", "notice"),
            ("UserPromptSubmit", "refuse"),
            ("UserPromptSubmit", "block"),
            ("UserPromptSubmit", "notice"),
            ("UserPromptSubmit", "notice"),
        ]
    );
    assert_eq!(lines[6]["text"], "printed");
    assert_eq!(lines[0]["guard"], "kept-hooks");
    // a corpus that cannot be opened keeps nothing and decides as before
    std::fs::write(d.join("file"), "").unwrap();
    crate::env::set("L7R_MESSAGE_CORPUS", d.join("file").as_os_str());
    assert_eq!(run(&mut bash("x"), &[g(&["PreToolUse"])]).code, 2);
    crate::env::unset("L7R_MESSAGE_CORPUS");
}

/// 477 T129: an answer said outside `run` (the Stop's idle check) is kept as a hook's where a suite names a corpus, and nowhere
/// where none is named (lane-283's r342: `keep_said` reached by no test of this crate).
#[test]
fn an_answer_said_outside_run_is_kept_only_under_a_suite_s_corpus() {
    let d = crate::tempdir::TempDir::new("protocol-said");
    let said = Answer::Refuse("idle".to_owned());
    super::keep_said("set-down-hooks", "Stop", &said);
    assert!(!d.join("m").exists());
    crate::env::set("L7R_MESSAGE_CORPUS", d.join("m").as_os_str());
    super::keep_said("set-down-hooks", "Stop", &said);
    crate::env::unset("L7R_MESSAGE_CORPUS");
    let kept = std::fs::read_to_string(d.join("m/messages.jsonl")).unwrap();
    let line: Value = serde_json::from_str(kept.trim_end()).unwrap();
    assert_eq!(
        (&line["guard"], &line["event"], &line["kind"], &line["text"]),
        (
            &json!("set-down-hooks"),
            &json!("Stop"),
            &json!("refuse"),
            &json!("idle")
        )
    );
}
