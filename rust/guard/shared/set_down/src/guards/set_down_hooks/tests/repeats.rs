// An unchanged block is said once, until it changes or a check passes without it. And a builder's own sub-agent runs while its
// dispatcher does, so that the run it started is its own.

use std::path::Path;

use serde_json::json;

use super::super::still_running;
use super::{append, judge, notice, world, FINISHED};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;

fn stop(c: &Path, tr: &Path, input: serde_json::Value) -> String {
    hook(c, tr, "Stop", input)
}

// The guard's answer to hook event `name` with `input`, its transcript `tr`, in the clone `c`: a refusal's or a notice's words, or ""
// for none.
fn hook(c: &Path, tr: &Path, name: &str, input: serde_json::Value) -> String {
    let mut input = input;
    input["transcript_path"] = json!(tr.to_string_lossy());
    let s = Session::from_input(&input);
    let e = Event {
        name: name.to_owned(),
        input,
    };
    match judge(&e, &s, Some(c.to_string_lossy().into_owned())).as_slice() {
        [Answer::Refuse(t) | Answer::Notice(t)] => t.clone(),
        [] => String::new(),
        other => format!("{other:?}"),
    }
}

// The idle check's block is said once while its text is unchanged: a repeat would only wake a session that heard it and chose to
// wait. Another session, or none, is told it in full. So is a changed text, and the block's return after a check that passed
// without it.
// Asserts SESSION_SET_DOWN_CHECKED.said_once.
#[test]
fn an_unchanged_idle_block_is_said_once_until_it_changes_or_a_check_passes_without_it() {
    let (_dir, c, tr) = world("once", "no");
    l7r_text::env::set("L7R_WAITS_NOW", "2026-11-23T05:45:00Z");
    let me = json!({"session_id": "s1"});
    let first = stop(&c, &tr, me.clone());
    assert!(first.contains("make set-down F=385 WHY="), "{first}");
    l7r_text::env::set("L7R_WAITS_NOW", "2026-11-23T06:10:00Z");
    assert_eq!(stop(&c, &tr, me.clone()), "");
    // another session, or none, is said the block in full
    assert_eq!(stop(&c, &tr, json!({"session_id": "s2"})), first);
    assert_eq!(stop(&c, &tr, json!({})), first);
    assert_eq!(stop(&c, &tr, json!({})), first);
    // changed: in full
    std::fs::write(
        c.join("specs/open/features/385-x/tasks.md"),
        "- [x] T02 the next thing\n- [ ] T03 later\n",
    )
    .unwrap();
    let changed = stop(&c, &tr, me.clone());
    assert!(changed.contains("has 1 open task(s)") && changed.contains("make set-down"));
    assert_eq!(stop(&c, &tr, me.clone()), "");
    // a check passes because work is running; when the block returns, it is said in full
    append(&tr, r#"{"toolUseResult": {"backgroundTaskId": "b1"}}"#);
    assert_eq!(stop(&c, &tr, me.clone()), "");
    append(&tr, "<task-id>b1</task-id>");
    assert_eq!(stop(&c, &tr, me.clone()), changed);
    l7r_text::env::unset("L7R_WAITS_NOW");
}

// After a compaction the context may no longer hold the block said in full, so a `SessionStart` whose source is `compact`,
// `clear` or `resume` has the next idle check say it in full again. A `startup`, or a `SessionStart` that names no source,
// forgets nothing. A `SessionStart` itself refuses nothing.
// Asserts SESSION_SET_DOWN_CHECKED.said_once.
#[test]
fn a_compaction_clear_or_resume_has_the_next_refusal_said_in_full() {
    let (_dir, c, tr) = world("forget", "no");
    let me = json!({"session_id": "s1"});
    let first = stop(&c, &tr, me.clone());
    assert!(first.contains("make set-down F=385 WHY="), "{first}");
    assert_eq!(stop(&c, &tr, me.clone()), "");
    for source in ["compact", "clear", "resume"] {
        let start = json!({"session_id": "s1", "source": source});
        assert_eq!(hook(&c, &tr, "SessionStart", start), "", "{source}");
        assert_eq!(stop(&c, &tr, me.clone()), first, "{source}");
        assert_eq!(stop(&c, &tr, me.clone()), "");
    }
    for start in [json!({"session_id": "s1", "source": "startup"}), me.clone()] {
        assert_eq!(hook(&c, &tr, "SessionStart", start), "");
        assert_eq!(stop(&c, &tr, me.clone()), "");
    }
}

// A builder's sub-agent, launched in the builder's own transcript and never in the session's, runs while the builder does and the
// builder's transcript reads it so. A sub-agent with no dispatcher, one whose dispatcher's transcript is missing, and a cycle of
// dispatchers are not running.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
#[test]
fn a_builder_s_own_sub_agent_runs_while_its_dispatcher_does() {
    let (_dir, _c, tr) = world("nested", "no");
    let dir = tr.with_extension("").join("subagents");
    super::agent(&tr, "b1", 1, "385 T02: the next thing");
    std::fs::write(
        dir.join("agent-b1.jsonl"),
        "{\"agentId\":\"b1\",\"toolUseResult\":{\"agentId\":\"c1\"}}\n",
    )
    .unwrap();
    let meta = |id: &str, parent: &str| {
        std::fs::write(
            dir.join(format!("agent-{id}.meta.json")),
            json!({"spawnDepth": 2, "parentAgentId": parent}).to_string(),
        )
        .unwrap();
    };
    meta("c1", "b1");
    assert!(still_running(&tr, "c1").unwrap());
    // no meta, a dispatcher with no transcript, a cycle
    assert!(!still_running(&tr, "c9").unwrap());
    meta("c2", "b2");
    assert!(!still_running(&tr, "c2").unwrap());
    meta("x1", "x2");
    meta("x2", "x1");
    std::fs::write(dir.join("agent-x1.jsonl"), "").unwrap();
    std::fs::write(dir.join("agent-x2.jsonl"), "").unwrap();
    assert!(!still_running(&tr, "x1").unwrap());
    // the sub-agent's notice in its dispatcher's transcript ends it; the dispatcher's end ends it too
    let own = std::fs::read_to_string(dir.join("agent-b1.jsonl")).unwrap();
    std::fs::write(
        dir.join("agent-b1.jsonl"),
        own + &notice("c1", FINISHED) + "\n",
    )
    .unwrap();
    assert!(!still_running(&tr, "c1").unwrap());
    meta("c3", "b1");
    append(
        &dir.join("agent-b1.jsonl"),
        r#"{"toolUseResult": {"agentId": "c3"}}"#,
    );
    assert!(still_running(&tr, "c3").unwrap());
    append(&tr, &notice("b1", FINISHED));
    assert!(!still_running(&tr, "c3").unwrap());
}

// The owed list reads each running agent's description and prompt. An ended agent and a missing transcript give none.
#[test]
fn the_running_agents_briefs_are_their_descriptions_and_prompts() {
    use super::super::{running_briefs, young_briefs};
    use std::time::Duration;
    let (_dir, _c, tr) = world("briefs", "no");
    super::agent(&tr, "m1", 1, "Measure tick routes to main");
    let dir = tr.with_extension("").join("subagents");
    let first = json!({"type": "user", "message": {"content": "for owed #140: count them"}});
    std::fs::write(dir.join("agent-m1.jsonl"), format!("{first}\n")).unwrap();
    super::agent(&tr, "m2", 1, "ended");
    append(
        &tr,
        "<task-notification><task-id>m2</task-id></task-notification>",
    );
    let briefs = running_briefs(&tr).unwrap();
    assert_eq!(
        briefs,
        vec!["Measure tick routes to main\nfor owed #140: count them".to_owned()]
    );
    assert!(running_briefs(&tr.with_extension("gone")).is_err());
    // by the age of an agent's meta
    assert_eq!(
        young_briefs(&tr, Duration::from_secs(3600)).unwrap(),
        briefs
    );
    assert!(young_briefs(&tr, Duration::ZERO).unwrap().is_empty());
}

// Whether one agent runs is not read from the whole transcript at each Stop. The first reading folds it whole, once, and each
// later one only what was appended, for an id it never names too.
#[test]
fn one_agent_s_last_word_is_read_from_the_end() {
    let (_dir, _c, tr) = world("last-word", "no");
    let head = format!(
        "{}\n",
        r#"{"type":"assistant","message":{"content":"filler"}}"#
    )
    .repeat(60_000);
    std::fs::write(&tr, head + &std::fs::read_to_string(&tr).unwrap()).unwrap();
    super::agent(&tr, "b1", 1, "385 T02: the next thing");
    let size = || std::fs::metadata(&tr).unwrap().len();
    let (is, read) = super::super::last_words::still_running(&tr, "b1").unwrap();
    assert_eq!((is, read), (true, size()));
    let before = size();
    append(&tr, &notice("b1", FINISHED));
    let (is, read) = super::super::last_words::still_running(&tr, "b1").unwrap();
    assert_eq!((is, read), (false, size() - before));
    assert_eq!(
        super::super::last_words::still_running(&tr, "n1").unwrap(),
        (false, 0)
    );
}

// A reading after the transcript grew scans only the bytes appended since the last, and answers as a whole reading does.
#[test]
fn a_second_reading_scans_only_the_bytes_appended() {
    let (_dir, _c, tr) = world("last-word-grown", "no");
    super::agent(&tr, "b1", 1, "385 T02: the next thing");
    append(
        &tr,
        &format!(
            "{}\n",
            r#"{"type":"assistant","message":{"content":"filler"}}"#
        )
        .repeat(60_000),
    );
    let size = || std::fs::metadata(&tr).unwrap().len();
    assert!(
        super::super::last_words::still_running(&tr, "b1")
            .unwrap()
            .0
    );
    let before = size();
    append(
        &tr,
        r#"{"type":"assistant","message":{"content":"one more"}}"#,
    );
    let (is, read) = super::super::last_words::still_running(&tr, "b1").unwrap();
    assert_eq!((is, read), (true, size() - before));
    let before = size();
    append(&tr, &notice("b1", FINISHED));
    let (is, read) = super::super::last_words::still_running(&tr, "b1").unwrap();
    assert_eq!((is, read), (false, size() - before));
}
