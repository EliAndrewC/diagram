use serde_json::{json, Value};

use super::{run, Answer, Event, Guard, Reply, REFUSED};
use karo_os::session::Session;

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

fn tells(e: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Refuse(format!("before: {}", e.input[REFUSED]))]
}

// Catches a guard that counts the call as it judges it told nothing of a refusal before it, so that it counts a call that never runs.
#[test]
fn a_later_guard_is_told_that_the_call_is_refused() {
    let r = run(&mut bash("ls"), &[guard(tells), guard(allow), guard(tells)]);
    assert_eq!(r.stderr, "before: null\n\nbefore: true");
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

// A guard that prints at a Stop drops no other guard's block of the same Stop: the block is the reply, with the printed line
// after its reason.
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

// A guard that prints at a prompt drops neither another guard's notice of the same prompt nor a rewrite: the printed line is
// first among the notices. At a Stop too: the notice, which the model is to read, is not lost to a line it cannot.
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
    assert_eq!(
        out(&ask("Stop")),
        json!({"hookSpecificOutput": {"hookEventName": "Stop", "additionalContext": "subset_pending=0\n\na notice"}})
    );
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

fn shows(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Show("Woken: a job ended".to_owned())]
}

// Would catch a line for the GM's screen dropped, said to the model as well, or taking the model's own text with it.
#[test]
fn a_line_for_the_screen_goes_beside_the_model_s_text() {
    let at = |decide| Guard {
        name: "s",
        events: &["UserPromptSubmit"],
        matcher: "*",
        decide,
    };
    let mut e = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    assert_eq!(
        out(&run(&mut e, &[at(shows)])),
        json!({"systemMessage": "Woken: a job ended"})
    );
    assert_eq!(
        out(&run(&mut e, &[at(say), at(shows)])),
        json!({"systemMessage": "Woken: a job ended", "hookSpecificOutput":
            {"hookEventName": "UserPromptSubmit", "additionalContext": "subset_pending=0"}})
    );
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

// Asserts GUARD_MESSAGE_TERSE.budget_by_kind.
#[test]
fn a_suite_run_keeps_each_message_for_its_budget_and_a_session_keeps_none() {
    let d = karo_os::tempdir::TempDir::new("protocol-corpus");
    let g = |events: &'static [&'static str]| Guard {
        name: "kept-hooks",
        events,
        matcher: "*",
        decide: every,
    };
    // no corpus named: nothing is written
    let _ = run(&mut bash("x"), &[g(&["PreToolUse"])]);
    assert!(!d.join("messages.jsonl").exists());
    karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("m").as_os_str());
    let _ = run(&mut bash("x"), &[g(&["PreToolUse"])]);
    let mut prompt = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    let _ = run(&mut prompt, &[g(&["UserPromptSubmit"])]);
    karo_text::env::unset("KARO_MESSAGE_CORPUS");
    let kept = std::fs::read_to_string(d.join("m/messages.jsonl")).unwrap();
    let lines: Vec<Value> = kept
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let kinds: Vec<(&str, &str)> = lines
        .iter()
        .map(|l| (l["event"].as_str().unwrap(), l["kind"].as_str().unwrap()))
        .collect();
    // a text printed at a prompt is context and is kept; one printed at another event is not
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
    karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("file").as_os_str());
    assert_eq!(run(&mut bash("x"), &[g(&["PreToolUse"])]).code, 2);
    karo_text::env::unset("KARO_MESSAGE_CORPUS");
}

// An answer said outside `run`, as the Stop's idle check says its block, is kept as a hook's is where a suite names a corpus, and
// nowhere where none is named.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn an_answer_said_outside_run_is_kept_only_under_a_suite_s_corpus() {
    let d = karo_os::tempdir::TempDir::new("protocol-said");
    let said = Answer::Refuse("idle".to_owned());
    super::keep_said("set-down-hooks", "Stop", &said);
    assert!(!d.join("m").exists());
    karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("m").as_os_str());
    super::keep_said("set-down-hooks", "Stop", &said);
    karo_text::env::unset("KARO_MESSAGE_CORPUS");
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

fn slow(_: &Event, _: &Session) -> Vec<Answer> {
    std::thread::sleep(std::time::Duration::from_millis(30));
    Vec::new()
}

fn stop_guard(name: &'static str, decide: fn(&Event, &Session) -> Vec<Answer>) -> Guard {
    Guard {
        name,
        events: &["Stop", "SubagentStop"],
        matcher: "*",
        decide,
    }
}

// Each guard that decides a Stop leaves a timing row - when, the event, the guard, its seconds, the session and its directory. A
// fast guard of another event leaves none, nor does a suite's run (a message corpus named).
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn each_guard_of_a_stop_leaves_a_timing_row() {
    let d = karo_os::tempdir::TempDir::new("protocol-timing");
    karo_text::env::set("GUARD_LOG_DIR", d.path().as_os_str());
    let rows = || {
        std::fs::read_to_string(d.join("stop-timing.tsv"))
            .unwrap_or_default()
            .lines()
            .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    run(
        &mut bash("ls"),
        &[guard(allow), stop_guard("slow-hooks", slow)],
    );
    assert!(rows().is_empty());
    let mut stop = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "s-1", "cwd": "/t", "tool_name": "Bash"}),
    };
    let pre = Guard {
        name: "pre-hooks",
        events: &["PreToolUse"],
        matcher: "*",
        decide: allow,
    };
    run(
        &mut stop,
        &[
            stop_guard("slow-hooks", slow),
            pre,
            stop_guard("held-hooks", hold),
        ],
    );
    let got = rows();
    // the Stop's rows end with its total
    assert_eq!(got.len(), 3);
    assert_eq!(got[2][2], super::timing::TOTAL);
    let named: Vec<_> = got[..2]
        .iter()
        .map(|r| (r[1].as_str(), r[2].as_str(), r[4].as_str(), r[5].as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("Stop", "slow-hooks", "s-1", "/t"),
            ("Stop", "held-hooks", "s-1", "/t")
        ]
    );
    assert!(got[0][0].ends_with('Z') && got[0][0].len() == 20);
    assert_eq!(got[0][6], "Bash");
    assert!(got[0][3].parse::<f64>().unwrap() >= 0.03);
    assert!(got[1][3].parse::<f64>().unwrap() < 0.03);
    // a subagent's Stop is timed as well; a suite's run is not
    stop.name = "SubagentStop".to_owned();
    run(&mut stop, &[stop_guard("held-hooks", hold)]);
    assert_eq!(rows()[3][1], "SubagentStop");
    karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("corpus").as_os_str());
    run(&mut stop, &[stop_guard("held-hooks", hold)]);
    karo_text::env::unset("KARO_MESSAGE_CORPUS");
    karo_text::env::unset("GUARD_LOG_DIR");
    assert_eq!(rows().len(), 5);
}

fn mark(with: &Value) {
    std::fs::write(with["path"].as_str().unwrap(), "kept").unwrap();
}
// A write kept for the call's passing, at the path the call's command names.
fn keeps(e: &Event, _: &Session) -> Vec<Answer> {
    let path = e.input["tool_input"]["command"].clone();
    vec![Answer::OnPass(super::OnPass {
        apply: mark,
        with: json!({ "path": path }),
    })]
}

fn once(e: &Event, _: &Session) -> Vec<Answer> {
    let path = e.input["tool_input"]["command"].as_str().unwrap();
    super::notice_once(Some(path.as_ref()), "k", "text", "told".to_owned())
}

// Catches a notice said once that a refused call used up; with no record to keep, it is said at each call.
#[test]
fn a_notice_said_once_is_said_again_where_the_call_was_refused() {
    let d = karo_os::tempdir::TempDir::new("protocol-notice-once");
    let at = d.join("said.json");
    let mut call = bash(&at.to_string_lossy());
    assert_eq!(run(&mut call, &[guard(once), guard(refuse)]).code, 2);
    assert!(run(&mut call, &[guard(once)]).stdout.contains("told"));
    assert_eq!(run(&mut call, &[guard(once)]).stdout, "");
    let unkept = super::notice_once(None, "k", "text", "told".to_owned());
    assert_eq!(unkept, [Answer::Notice("told".to_owned())]);
}

// A guard's kept write is applied only when no guard refuses or holds the call, whichever guard decides first.
#[test]
fn a_kept_write_waits_for_the_call_to_pass() {
    let d = karo_os::tempdir::TempDir::new("protocol-on-pass");
    let at = d.join("mark");
    let call = || bash(&at.to_string_lossy());
    let refused = run(&mut call(), &[guard(refuse), guard(keeps)]);
    assert_eq!(refused.code, 2);
    run(&mut call(), &[guard(keeps), guard(refuse)]);
    assert!(!at.exists());
    let passed = run(&mut call(), &[guard(keeps), guard(note)]);
    assert_eq!(passed.code, 0);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), "kept");
}

// Catches a program's guard timed twice, on its own and as the time of the guard that starts it, and a message of the one guard a suite
// asked of a program kept under the asking guard's name too, where no review of it is owed.
#[test]
fn a_listed_program_s_guards_are_a_part_of_the_guard_that_asks_it() {
    let d = karo_os::tempdir::TempDir::new("protocol-part");
    karo_text::env::set("GUARD_LOG_DIR", d.path());
    let stop = |more: Value| Event {
        name: "Stop".to_owned(),
        input: more,
    };
    let (said, _) = super::judged(&mut stop(json!({})), &[guard(refuse)]);
    assert_eq!(said.code, 2);
    let rows = std::fs::read_to_string(d.join("stop-timing.tsv")).unwrap();
    let names: Vec<&str> = rows.lines().filter_map(|l| l.split('\t').nth(2)).collect();
    assert_eq!(names, ["listed-hooks/g"]);
    karo_text::env::set("KARO_MESSAGE_CORPUS", d.join("m"));
    run(&mut stop(json!({ super::ONLY: "x" })), &[guard(refuse)]);
    assert!(!d.join("m").exists());
    run(&mut stop(json!({})), &[guard(refuse)]);
    assert!(d.join("m/messages.jsonl").is_file());
}
