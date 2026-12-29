// The decider over fixture transcripts; `tests/hooks/test-wakeup-hooks.sh` proves the built guard.

use serde_json::{json, Value};

use super::decide;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const WAKE: &str = "Continue feature 262.";
const LOOP: &str = "/loop check the deploy";

fn tool(name: &str, input: &Value) -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "toolu_1", "name": name, "input": input}]}})
}

fn loop_command() -> Value {
    json!({"type": "user", "message": {"content": "<command-name>/loop</command-name>"}})
}

fn wake(prompt: &str) -> Value {
    tool("ScheduleWakeup", &json!({"prompt": prompt}))
}

// The result of the call `tool` makes: that it ran, or a guard's refusal, which the harness writes as an error.
fn result(refused: bool) -> Value {
    json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "toolu_1", "is_error": refused, "content": "said"}]}})
}

// A row as the transcript's ended lines, a call followed by the result that says it ran.
fn ran(row: &Value) -> String {
    if row["message"]["content"][0]["type"] == "tool_use" {
        format!("{row}\n{}\n", result(false))
    } else {
        format!("{row}\n")
    }
}

fn append(tr: &str, text: &str) {
    let mut f = std::fs::OpenOptions::new().append(true).open(tr).unwrap();
    std::io::Write::write_all(&mut f, text.as_bytes()).unwrap();
}

fn transcript(tag: &str, rows: &[Value]) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let dir = karo_os::tempdir::TempDir::new(&format!("guard-wakeup-{tag}"));
    let path = dir.join("transcript.jsonl");
    std::fs::write(&path, rows.iter().map(ran).collect::<String>()).unwrap();
    let held = path.to_string_lossy().into_owned();
    dir.hold(held)
}

fn call(tr: &str, input: &Value) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "ScheduleWakeup", "transcript_path": tr, "tool_input": input}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn turn_end(tr: &str, crons: &Value) -> Vec<Answer> {
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"transcript_path": tr, "session_crons": crons}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn cron(id: &str, prompt: &str) -> Value {
    json!({"id": id, "schedule": "51 20 * * *", "prompt": prompt})
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn a_call_outside_a_live_loop_is_refused() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.outside_loop_refused.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.live_loop_read.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.ending_passes.
    let plain = transcript(
        "plain",
        &[
            wake(WAKE),
            tool("Read", &json!({"file_path": "/loop"})),
            json!({"type": "user", "note": "/loop"}),
        ],
    );
    assert!(refused(
        &call(&plain, &json!({"prompt": WAKE})),
        "outside /loop"
    ));
    assert!(call(&plain, &json!({"stop": true})).is_empty());
    let stopped = transcript(
        "stopped",
        &[
            loop_command(),
            tool("ScheduleWakeup", &json!({"stop": true})),
        ],
    );
    assert!(refused(
        &call(&stopped, &json!({"prompt": LOOP})),
        "outside /loop"
    ));
}

#[test]
fn a_live_loops_own_prompt_passes_and_a_fallback_inside_it_does_not() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.fallback_in_loop_refused.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.live_loop_read.
    let live = transcript("live", &[loop_command()]);
    assert!(call(&live, &json!({"prompt": LOOP})).is_empty());
    assert!(call(&live, &json!({"prompt": "/loop"})).is_empty());
    assert!(call(&live, &json!({"prompt": "<<autonomous-loop-dynamic>>"})).is_empty());
    assert!(refused(
        &call(&live, &json!({"prompt": WAKE})),
        "OWN prompt"
    ));
    let skill = transcript("skill", &[tool("Skill", &json!({"skill": "loop"}))]);
    assert!(call(&skill, &json!({"prompt": LOOP})).is_empty());
    let blocks = json!({"type": "user", "message": {"content": [{"text": "<command-name>/loop</command-name>"}]}});
    let listed = transcript("listed", &[blocks]);
    assert!(call(&listed, &json!({"prompt": LOOP})).is_empty());
}

#[test]
fn the_call_fails_closed_and_the_turn_end_open() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.unreadable_split.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.ending_passes.
    assert!(refused(
        &call("/no/such", &json!({"prompt": WAKE})),
        "could not establish"
    ));
    assert!(call("/no/such", &json!({"stop": true})).is_empty());
    let dir = karo_os::tempdir::TempDir::new("guard-wakeup-broken");
    let path = dir.join("broken.jsonl");
    std::fs::write(&path, "[\"/loop x\"]\n{not json /loop\n").unwrap();
    let broken = path.to_string_lossy().into_owned();
    assert!(refused(
        &call(&broken, &json!({"prompt": WAKE})),
        "could not establish"
    ));
    assert!(turn_end("/no/such", &json!([cron("a", WAKE)])).is_empty());
    let skipped = dir.join("skipped.jsonl");
    std::fs::write(&skipped, "{not json /loop\nunrelated\n").unwrap();
    assert!(refused(
        &call(&skipped.to_string_lossy(), &json!({"prompt": WAKE})),
        "outside /loop"
    ));
}

#[test]
fn other_tools_pass() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.outside_loop_refused.
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
    let none = transcript("none", &[]);
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"transcript_path": none, "tool_input": {"prompt": WAKE}}),
    };
    assert!(decide(&bare, &Session::from_input(&bare.input)).is_empty());
}

#[test]
fn a_stale_wakeup_blocks_every_turn_end_and_a_reminder_never() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.stale_blocks_turn_end.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named.
    let plain = transcript("stale", &[wake(WAKE)]);
    let got = turn_end(
        &plain,
        &json!([cron("rem", "Remind the GM."), cron("e1f0", WAKE), {"prompt": WAKE}]),
    );
    assert!(refused(
        &got,
        "CronDelete e1f0      (51 20 * * *: Continue feature 262.)"
    ));
    assert!(!refused(&got, "rem"));
    assert!(turn_end(&plain, &json!([cron("rem", "Remind the GM.")])).is_empty());
    assert!(turn_end(&plain, &json!([])).is_empty());
    let live = transcript("stale-live", &[loop_command(), wake(LOOP)]);
    assert!(turn_end(&live, &json!([cron("own", LOOP)])).is_empty());
    let empty = transcript("no-crons", &[tool("ScheduleWakeup", &json!({}))]);
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"transcript_path": empty}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A turn end with no cron pending reads no transcript, since only a pending cron can be a stale wakeup and the read of a long
// transcript would hold the Stop; a pending cron still reads it.
#[test]
fn a_turn_end_with_no_cron_pending_reads_no_transcript() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain.
    let plain = transcript("unread", &[wake(WAKE)]);
    let reads = || super::READS.with(std::cell::Cell::get);
    let before = reads();
    assert!(turn_end(&plain, &json!([])).is_empty());
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"transcript_path": &*plain}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
    assert_eq!(reads() - before, 0);
    assert!(refused(
        &turn_end(&plain, &json!([cron("e1f0", WAKE)])),
        "CronDelete e1f0"
    ));
    assert_eq!(reads() - before, 1);
}

// A turn end with a cron pending reads only what the transcript gained since the last read of it, and a wakeup appended since is
// still seen, as is a loop started since.
#[test]
fn a_turn_end_reads_only_what_the_transcript_gained() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain.
    let tr = transcript("gained", &[wake(WAKE)]);
    let bytes = || super::BYTES.with(std::cell::Cell::get);
    let crons = json!([cron("e1f0", WAKE), cron("a2b3", "Later.")]);
    assert!(refused(&turn_end(&tr, &crons), "CronDelete e1f0"));
    let before = bytes();
    assert!(refused(&turn_end(&tr, &crons), "CronDelete e1f0"));
    assert_eq!(bytes() - before, 0);
    let more = ran(&wake("Later."));
    append(&tr, &more);
    let got = turn_end(&tr, &crons);
    assert!(refused(&got, "CronDelete a2b3") && refused(&got, "CronDelete e1f0"));
    assert_eq!(bytes() - before, more.len());
    // a loop started since makes its own wakeup no stale one; a transcript replaced by a shorter one is read again from its start
    append(&tr, &(ran(&loop_command()) + &ran(&wake(LOOP))));
    assert!(turn_end(&tr, &json!([cron("c4d5", LOOP)])).is_empty());
    std::fs::write(&*tr, ran(&wake(LOOP))).unwrap();
    assert!(refused(
        &turn_end(&tr, &json!([cron("c4d5", LOOP)])),
        "CronDelete c4d5"
    ));
}

// A last line with no newline yet is read for this answer and not kept, and a transcript replaced by another file (another
// inode), even a longer one, is read again from its start.
#[test]
fn an_unended_line_is_read_unkept_and_another_inode_read_whole() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain.
    let tr = transcript("unended", &[]);
    let crons = json!([cron("e1f0", WAKE), cron("a2b3", "Later.")]);
    let text = ran(&wake(WAKE));
    let (called, unended) = text.trim_end().split_once('\n').unwrap();
    std::fs::write(&*tr, format!("{called}\n{unended}")).unwrap();
    assert!(refused(&turn_end(&tr, &crons), "CronDelete e1f0"));
    let bytes = || super::BYTES.with(std::cell::Cell::get);
    let before = bytes();
    assert!(refused(&turn_end(&tr, &crons), "CronDelete e1f0"));
    assert_eq!(bytes() - before, unended.len());
    let other = format!("{}.new", &*tr);
    let longer = ran(&wake("Later.")).repeat(2);
    std::fs::write(&other, longer).unwrap();
    std::fs::rename(&other, &*tr).unwrap();
    let got = turn_end(&tr, &crons);
    assert!(refused(&got, "CronDelete a2b3") && !refused(&got, "e1f0"));
}

// A refused call set no wakeup, so a `CronCreate` reminder in its words holds no turn end, whether the refusal is read with the call
// or by a later read; the same words in a call that ran are a wakeup.
#[test]
fn a_refused_calls_prompt_is_no_wakeup() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named.
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain.
    let crons = json!([cron("rem", WAKE)]);
    let tr = transcript("refused", &[]);
    append(&tr, &format!("{}\n{}\n", wake(WAKE), result(true)));
    assert!(turn_end(&tr, &crons).is_empty());
    append(&tr, &format!("{}\n", wake(WAKE)));
    assert!(turn_end(&tr, &crons).is_empty());
    append(&tr, &format!("{}\n", result(true)));
    assert!(turn_end(&tr, &crons).is_empty());
    append(&tr, &format!("{}\n", wake(WAKE)));
    assert!(turn_end(&tr, &crons).is_empty());
    append(&tr, &format!("{}\n", result(false)));
    assert!(refused(&turn_end(&tr, &crons), "CronDelete rem"));
}

// A refused skill call starts no loop, and a refused stop ends none.
#[test]
fn a_refused_call_changes_no_loop() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.live_loop_read.
    let tr = transcript("refused-loop", &[]);
    let skill = tool("Skill", &json!({"skill": "loop"}));
    append(&tr, &format!("{skill}\n{}\n", result(true)));
    let own = json!({"prompt": LOOP});
    assert!(refused(&call(&tr, &own), "outside /loop"));
    let stop = tool("ScheduleWakeup", &json!({"stop": true}));
    append(&tr, &(ran(&skill) + &format!("{stop}\n{}\n", result(true))));
    assert!(call(&tr, &own).is_empty());
}

// What an older guard kept of a transcript counted a refused call's prompt, so it is not taken: the transcript is read from its start.
#[test]
fn a_record_that_counted_refused_calls_is_read_again() {
    // Asserts WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named.
    let tr = transcript("older", &[]);
    append(&tr, &format!("{}\n{}\n", wake(WAKE), result(true)));
    let crons = json!([cron("rem", WAKE)]);
    assert!(turn_end(&tr, &crons).is_empty());
    let keep = super::kept_path(&tr);
    let mut kept: Value = serde_json::from_str(&std::fs::read_to_string(&keep).unwrap()).unwrap();
    kept["prompts"] = json!([WAKE]);
    kept.as_object_mut().unwrap().remove("waiting");
    std::fs::write(&keep, kept.to_string()).unwrap();
    assert!(turn_end(&tr, &crons).is_empty());
}
