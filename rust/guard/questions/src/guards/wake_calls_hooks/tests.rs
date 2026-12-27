// `wake-calls-hooks` on a fixture clone with a pool and a transcript: a wake's tool-calling turns counted from its last wake, the
// notice past the bar on a turn's first call alone, the Stop's one log line, and everyone but the coordinator passing.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, notice, read, Wake, SRC};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;

pub(super) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone `c` with a pool of one tree, and its events directory.
pub(super) fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-wake-calls-{tag}"));
    let base = dir.path().canonicalize().unwrap();
    let clone = base.join("c");
    let pool = json!({"trees": [{"tree": base.join("c-t1"), "feature": "470", "tasks": ["T1"], "since": ""}]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    (dir, clone)
}

pub(super) fn user(content: &str, t: &str) -> Value {
    json!({"type": "user", "timestamp": t, "message": {"role": "user", "content": content}})
}

pub(super) fn result(id: &str) -> Value {
    json!({"type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": id}]}})
}

// One assistant record of message `msg`: a tool call `id`, or words where `id` is "".
fn said(msg: &str, id: &str) -> Value {
    let block = if id.is_empty() {
        json!({"type": "text", "text": "done"})
    } else {
        json!({"type": "tool_use", "id": id, "name": "Bash", "input": {}})
    };
    json!({"type": "assistant", "message": {"id": msg, "role": "assistant", "content": [block]}})
}

// A transcript: an old wake and its turn, then `wake`, then `turns` turns of one call each (`m<i>`, `u<i>`), the last one's second
// parallel call `u<n>b` written beside it.
fn transcript(clone: &Path, wake: &str, turns: usize) -> String {
    let mut rows = vec![
        user(
            "<task-notification>\n<task-id>old</task-id>",
            "2026-12-02T10:00:00.000Z",
        ),
        said("m-old", "u-old"),
        result("u-old"),
        user(wake, "2026-12-02T11:22:33.000Z"),
    ];
    for i in 1..=turns {
        rows.push(said(&format!("m{i}"), ""));
        rows.push(said(&format!("m{i}"), &format!("u{i}")));
        if i == turns {
            rows.push(said(&format!("m{i}"), &format!("u{i}b")));
        } else {
            rows.push(result(&format!("u{i}")));
        }
    }
    let path = clone.join("s.jsonl");
    let text: Vec<String> = rows.iter().map(Value::to_string).collect();
    put(&path, &(text.join("\n") + "\n"));
    path.to_string_lossy().into_owned()
}

// The answers to an event where every other guard passes it: the writes kept for that are made, and left out.
pub(super) fn ask(clone: &Path, name: &str, input: &Value) -> Vec<Answer> {
    let mut answers = asked(clone, name, input);
    answers.retain(|a| match a {
        Answer::OnPass(w) => {
            (w.apply)(&w.with);
            false
        }
        _ => true,
    });
    answers
}

// The answers as the guard gives them, its kept writes not made: what stands where another guard refuses the call.
fn asked(clone: &Path, name: &str, input: &Value) -> Vec<Answer> {
    l7r_os::log::quiet();
    l7r_text::env::set("L7R_EVENTS_DIR", clone.join("events"));
    let e = Event {
        name: name.to_owned(),
        input: input.clone(),
    };
    judge(
        &e,
        &Session::from_input(&e.input),
        Some(clone),
        &l7r_text::env::opt,
    )
}

fn bash(clone: &Path, path: &str, id: &str) -> Value {
    json!({"tool_name": "Bash", "tool_input": {"command": "true"}, "tool_use_id": id, "transcript_path": path, "session_id": "s1", "cwd": clone})
}

fn pre(clone: &Path, path: &str, id: &str) -> Vec<Answer> {
    ask(clone, "PreToolUse", &bash(clone, path, id))
}

fn lines(clone: &Path) -> Vec<Value> {
    let Ok(dir) = std::fs::read_dir(clone.join("events")) else {
        return Vec::new();
    };
    dir.flatten()
        .flat_map(|f| {
            let text = std::fs::read_to_string(f.path()).unwrap_or_default();
            text.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect::<Vec<Value>>()
        })
        .collect()
}

// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn a_wakes_turns_are_its_tool_calling_messages_since_its_last_wake() {
    let (_dir, clone) = world("read");
    let path = transcript(&clone, "<task-notification>\n<task-id>b1</task-id>", 3);
    let w = read(&path, "u3");
    let want = Wake {
        kind: "task-notification".into(),
        at: "2026-12-02T11:22:33.000Z".into(),
        turns: 3,
        calls: 3,
        found: true,
        first: true,
        heard: String::new(),
        heard_words: String::new(),
    };
    assert_eq!(w, want);
    // the turn's parallel call is no first; a call not yet written is one turn more
    assert!(!read(&path, "u3b").first);
    let unseen = read(&path, "u9");
    assert_eq!((unseen.turns, unseen.found, unseen.first), (4, false, true));
}

// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn each_wake_kind_is_told_by_its_record() {
    let (_dir, clone) = world("kinds");
    for (text, kind) in [
        ("Stop hook feedback:\npool-idle: a tree is free", "stop"),
        ("please look at the map", "gm"),
        (
            "<task-notification>\n<task-id>x</task-id>",
            "task-notification",
        ),
    ] {
        let got = read(&transcript(&clone, text, 1), "u1").kind;
        assert_eq!(got, kind, "{text}");
    }
    let path = clone.join("c.jsonl");
    let rec = json!({"type": "user", "isCompactSummary": true, "timestamp": "t", "message": {"content": "summary"}});
    put(&path, &(rec.to_string() + "\n"));
    assert_eq!(read(&path.to_string_lossy(), "").kind, "compact");
}

// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn the_notice_speaks_past_the_bar_on_a_turns_first_call_alone() {
    let (_dir, clone) = world("notice");
    let at_bar = transcript(&clone, "<task-notification>", 4);
    assert!(pre(&clone, &at_bar, "u4").is_empty());
    let past = transcript(&clone, "<task-notification>", 5);
    let got = pre(&clone, &past, "u5");
    // One notice, read as its Debug form so that no arm goes unreached.
    let said = format!("{got:?}");
    let head = "[Notice(\"WAKE NOTICE: turn 5 since the 11:22Z task-notification woke you";
    assert!(said.starts_with(head), "{said}");
    assert!(said.ends_with("ONE message.\")]"), "{said}");
    assert!(pre(&clone, &past, "u5b").is_empty());
    l7r_text::env::set("WAKE_CALLS_BAR", "8");
    assert!(pre(&clone, &past, "u5").is_empty());
}

// The notice is said on the first turn past the bar of a wake and not on the wake's later turns; a new wake past the bar is told
// again.
// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn the_notice_is_said_once_a_wake() {
    let (_dir, clone) = world("once");
    let five = transcript(&clone, "<task-notification>", 5);
    assert_eq!(pre(&clone, &five, "u5").len(), 1);
    let six = transcript(&clone, "<task-notification>", 6);
    assert!(pre(&clone, &six, "u6").is_empty());
    let seven = transcript(&clone, "<task-notification>", 7);
    assert!(pre(&clone, &seven, "u7").is_empty());
    // the next wake, at another time, past the bar: said again
    let text = std::fs::read_to_string(&seven).unwrap();
    put(Path::new(&seven), &text.replace("11:22:33", "12:00:00"));
    let said = format!("{:?}", pre(&clone, &seven, "u7"));
    let want = "WAKE NOTICE: turn 7 since the 12:00Z";
    assert!(said.contains(want), "{said}");
}

// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn the_notice_names_the_count_the_wake_and_the_batch() {
    let w = Wake {
        kind: "gm".into(),
        at: "2026-12-02T09:05:00Z".into(),
        turns: 7,
        ..Wake::default()
    };
    assert_eq!(
        notice(&w, 4),
        "WAKE NOTICE: turn 7 since the 09:05Z gm woke you (bar 4). Batch what you already know you need (reads, brief, dispatch) as \
parallel calls in ONE message."
    );
}

// Asserts TOOL_CALLS_BATCHED.wake_count_logged.
#[test]
fn a_stop_logs_the_wakes_turns_and_calls_as_a_phase_line() {
    let (_dir, clone) = world("stop");
    let path = transcript(&clone, "Stop hook feedback:\nx", 2);
    let mut rows: Vec<String> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    rows.push(result("u2").to_string());
    rows.push(result("u2b").to_string());
    rows.push(said("m-end", "").to_string());
    put(Path::new(&path), &(rows.join("\n") + "\n"));
    let input = json!({"transcript_path": path, "session_id": "s1", "cwd": clone});
    assert!(ask(&clone, "Stop", &input).is_empty());
    let got = lines(&clone);
    assert_eq!(got.len(), 1, "{got:?}");
    let l = &got[0];
    assert_eq!(
        (l["ev"].as_str(), l["src"].as_str(), l["step"].as_str()),
        (Some("Phase"), Some(SRC), Some("stop"))
    );
    assert_eq!(
        (l["turns"].as_u64(), l["calls"].as_u64()),
        (Some(2), Some(3))
    );
    assert_eq!(l["t0"], "2026-12-02T11:22:33Z");
    assert_eq!(l["sid"], "s1");
}

// The Stop hook's re-prompt as the harness writes it, an `isMeta` record, is a wake of its own.
// Asserts TOOL_CALLS_BATCHED.wake_count_logged.
#[test]
fn a_stop_reprompts_meta_record_is_a_wake_of_its_own_logged_once() {
    let (_dir, clone) = world("meta");
    let path = transcript(&clone, "<task-notification>\n<task-id>b1</task-id>", 1);
    let input = json!({"transcript_path": path, "session_id": "s1", "cwd": clone});
    let mut rows: Vec<String> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    rows.push(result("u1").to_string());
    rows.push(result("u1b").to_string());
    rows.push(said("m-end", "").to_string());
    put(Path::new(&path), &(rows.join("\n") + "\n"));
    assert!(ask(&clone, "Stop", &input).is_empty());
    let feedback = json!({"type": "user", "isMeta": true, "timestamp": "2026-12-02T11:30:00.000Z",
        "message": {"role": "user", "content": [{"type": "text", "text": "Stop hook feedback:\npool-idle: a tree is free"}]}});
    rows.push(feedback.to_string());
    // a user record with no content is no wake and no turn
    rows.push(json!({"type": "user"}).to_string());
    rows.push(said("m-re", "u-re").to_string());
    rows.push(result("u-re").to_string());
    rows.push(said("m-re2", "").to_string());
    put(Path::new(&path), &(rows.join("\n") + "\n"));
    assert!(ask(&clone, "Stop", &input).is_empty());
    let got: Vec<(String, String, u64, u64)> = lines(&clone)
        .iter()
        .map(|l| {
            let s = |k: &str| l[k].as_str().unwrap_or("").to_owned();
            (
                s("step"),
                s("t0"),
                l["turns"].as_u64().unwrap_or(0),
                l["calls"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let want = vec![
        (
            "task-notification".to_owned(),
            "2026-12-02T11:22:33Z".to_owned(),
            1,
            2,
        ),
        ("stop".to_owned(), "2026-12-02T11:30:00Z".to_owned(), 1, 2),
    ];
    assert_eq!(got, want);
}

#[test]
fn the_hook_reads_its_clone_from_coordinator_root() {
    let (_dir, clone) = world("decide");
    let path = transcript(&clone, "<task-notification>", 6);
    l7r_os::log::quiet();
    l7r_text::env::set("COORDINATOR_ROOT", &clone);
    l7r_text::env::set("L7R_EVENTS_DIR", clone.join("events"));
    let input = json!({"tool_name": "Bash", "tool_use_id": "u6", "transcript_path": path, "session_id": "s1"});
    let e = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    let got = super::decide(&e, &Session::from_input(&e.input));
    let said = format!("{got:?}");
    assert!(said.contains("WAKE NOTICE: turn 6"), "{said}");
}

// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
// Asserts TOOL_CALLS_BATCHED.wake_count_logged.
#[test]
fn a_subagent_a_clone_with_no_pool_and_no_transcript_pass() {
    let (_dir, clone) = world("pass");
    let path = transcript(&clone, "<task-notification>", 6);
    let sub = json!({"tool_name": "Bash", "tool_use_id": "u6", "transcript_path": path, "agent_id": "a1"});
    assert!(ask(&clone, "PreToolUse", &sub).is_empty());
    assert!(ask(&clone, "Stop", &sub).is_empty());
    assert!(lines(&clone).is_empty());
    let none = json!({"tool_name": "Bash", "tool_use_id": "u6"});
    assert!(ask(&clone, "PreToolUse", &none).is_empty());
    let (_d2, bare) = world("bare");
    std::fs::remove_file(bare.join(".git/builder-pool.json")).unwrap();
    let path = transcript(&bare, "<task-notification>", 6);
    assert!(pre(&bare, &path, "u6").is_empty());
    // the coordinator's own registry entry is no pool
    let own =
        json!({"trees": [{"tree": bare, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    put(&bare.join(".git/builder-pool.json"), &own.to_string());
    assert!(pre(&bare, &path, "u6").is_empty());
}

// A session that the lane's runner started (its environment marker, `l7r_lane::lane_wake::agent`) is no coordinator: past the bar
// its call has no notice and its Stop logs no line, where the coordinator's are said and logged.
// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
// Asserts TOOL_CALLS_BATCHED.wake_count_logged.
#[test]
fn a_session_the_lane_s_runner_started_is_not_counted() {
    let (_dir, clone) = world("runner-agent");
    let path = transcript(&clone, "<task-notification>", 6);
    assert!(!pre(&clone, &path, "u6").is_empty());
    l7r_text::env::set(l7r_lane_facts::agent::ENV, "468-1");
    let said = pre(&clone, &path, "u6");
    let stop = json!({"transcript_path": path, "session_id": "s1", "cwd": clone});
    let stopped = ask(&clone, "Stop", &stop);
    l7r_text::env::unset(l7r_lane_facts::agent::ENV);
    // Nor is a child session (`claude -p --agent builder`), which carries no runner's marker.
    let builder = l7r_lane_facts::agent::testkit::hook(true);
    let (child, child_stop) = (pre(&clone, &path, "u6"), ask(&clone, "Stop", &stop));
    drop(builder);
    assert!(said.is_empty(), "{said:?}");
    assert!(stopped.is_empty(), "{stopped:?}");
    assert!(child.is_empty(), "{child:?}");
    assert!(child_stop.is_empty(), "{child_stop:?}");
    assert!(lines(&clone).is_empty());
    // The main session, whose hooks carry `CLAUDE_CODE_CHILD_SESSION` as a child's do though its own process does not, is judged
    // as the coordinator - in a clone where its wake is not yet told.
    let (_other, clone) = world("main-session");
    let path = transcript(&clone, "<task-notification>", 6);
    let main = l7r_lane_facts::agent::testkit::hook(false);
    let own = pre(&clone, &path, "u6");
    drop(main);
    assert!(!own.is_empty());
}

// A message the GM typed while a turn ran, as the harness writes it: an `attachment` record of type `queued_command`, its origin
// human (a background task's notification arrives the same way, its origin `task-notification`).
fn queued(kind: &str, t: &str) -> Value {
    json!({"type": "attachment", "timestamp": t, "attachment": {"type": "queued_command", "commandMode": "prompt",
        "origin": {"kind": kind}, "prompt": "Okay, I am about to leave for work", "timestamp": t}})
}

// A transcript of a GM wake and one turn (`m1`, `u1`), then `after` and the asked turn's call `u2`.
fn mid_turn(clone: &Path, after: &[Value]) -> String {
    let mut rows = vec![
        user("please look at the map", "2026-12-10T13:21:17.000Z"),
        said("m1", "u1"),
        result("u1"),
    ];
    rows.extend(after.iter().cloned());
    rows.push(said("m2", "u2"));
    let path = clone.join("mid.jsonl");
    let text: Vec<String> = rows.iter().map(Value::to_string).collect();
    put(&path, &(text.join("\n") + "\n"));
    path.to_string_lossy().into_owned()
}

// A message that the GM typed mid-turn is told on the next call, quoted, below the wake's bar too, once for that message.
// Asserts GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told.
#[test]
fn a_gm_message_typed_mid_turn_is_told_once() {
    let (_dir, clone) = world("mid-turn");
    let path = mid_turn(&clone, &[queued("human", "2026-12-10T13:25:34.857Z")]);
    let said = format!("{:?}", pre(&clone, &path, "u2"));
    let want = "GM MESSAGE (13:25Z, mid-turn): \"Okay, I am about to leave for work\". If no line of yours has acknowledged it yet, \
acknowledge it in one line of text before your next tool call.";
    assert_eq!(said, format!("[Notice({want:?})]"));
    // the same message: said once
    assert!(pre(&clone, &path, "u2").is_empty());
    // a later message is told again
    let later = mid_turn(&clone, &[queued("human", "2026-12-10T13:26:20.499Z")]);
    assert_eq!(pre(&clone, &later, "u2").len(), 1);
}

// Catches a notice noted as said beside a call that another guard refuses, which drops it: 15 of the GM's messages of 2026-12-12 to
// 2026-12-25 were told so and never again. The wake's notice is kept the same way, and each is said once the call passes.
// Asserts GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told.
// Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
#[test]
fn a_notice_on_a_call_another_guard_refuses_is_told_on_the_next_one() {
    let (_dir, clone) = world("refused");
    let heard = mid_turn(&clone, &[queued("human", "2026-12-10T13:25:34.857Z")]);
    let past = transcript(&clone, "<task-notification>", 5);
    for (path, id) in [(&heard, "u2"), (&past, "u5")] {
        let refused = asked(&clone, "PreToolUse", &bash(&clone, path, id));
        assert!(matches!(
            refused[..],
            [Answer::Notice(_), Answer::OnPass(_)]
        ));
        assert_eq!(pre(&clone, path, id).len(), 1, "{id}");
        assert!(pre(&clone, path, id).is_empty(), "{id}");
    }
}

// A line of text after the message does not silence the notice, since a hook cannot tell an acknowledgement from a progress line.
// A task's notification says nothing, and of two messages the newest is quoted.
// Asserts GM_MESSAGE_ACKNOWLEDGED.text_is_no_bar.
// Asserts GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told.
#[test]
fn a_line_of_text_after_the_message_is_no_bar_and_a_tasks_notification_says_nothing() {
    let (_dir, clone) = world("mid-turn-text");
    let texted = mid_turn(
        &clone,
        &[queued("human", "2026-12-10T13:25:34.857Z"), said("m1b", "")],
    );
    assert_eq!(pre(&clone, &texted, "u2").len(), 1);
    let task = mid_turn(
        &clone,
        &[queued("task-notification", "2026-12-10T13:22:55.882Z")],
    );
    assert!(pre(&clone, &task, "u2").is_empty());
    let mut newer = queued("human", "2026-12-10T13:26:20.499Z");
    newer["attachment"]["prompt"] = json!("Also, implement the guard changes");
    let two = mid_turn(
        &clone,
        &[queued("human", "2026-12-10T13:25:36.000Z"), newer],
    );
    let w = read(&two, "u2");
    assert_eq!(
        (w.heard.as_str(), w.heard_words.as_str()),
        (
            "2026-12-10T13:26:20.499Z",
            "Also, implement the guard changes"
        )
    );
}

// Asserts GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told.
#[test]
fn the_notice_quotes_the_messages_first_line_cut_at_eighty_characters() {
    let long = format!("  {}\nsecond line", "word ".repeat(30));
    let cut = super::opening(&long);
    assert_eq!(cut, format!("{}...", "word ".repeat(16)));
    assert_eq!(super::opening("short\nmore"), "short");
    assert_eq!(super::opening(""), "");
}
