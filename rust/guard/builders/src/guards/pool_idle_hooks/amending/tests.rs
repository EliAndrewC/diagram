// The session's `spec-cycle` or `spec-amend` dispatch on a feature whose spec-cycle still runs is refused at `PreToolUse`, naming it;
// a finished, stale, other-feature or other-type agent, a subagent's dispatch and the escape pass.

use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use super::super::GUARD;
use super::{feature_of, prompt_of, running, WINDOW_S};
use karo_hooks::protocol::{run, Event, Reply};
use karo_os::tempdir::TempDir;

fn agent(dir: &Path, id: &str, meta: &Value, first: &Value) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(format!("agent-{id}.meta.json")), meta.to_string()).unwrap();
    std::fs::write(dir.join(format!("agent-{id}.jsonl")), format!("{first}\n")).unwrap();
}

fn user(text: &str) -> Value {
    json!({"type": "user", "message": {"role": "user", "content": text}})
}

fn dispatch(transcript: &Path, kind: &str, prompt: &str, extra: &Value) -> Reply {
    let mut input = json!({"hook_event_name": "PreToolUse", "tool_name": "Agent",
        "transcript_path": transcript.to_string_lossy(),
        "tool_input": {"subagent_type": kind, "description": "spec cycle", "prompt": prompt}});
    for (k, v) in extra.as_object().unwrap() {
        input[k] = v.clone();
    }
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    run(&mut event, &[GUARD])
}

// A finished spec-cycle resumed by a `SendMessage` runs again (the harness drops its meta's `finished` flag), and a second one
// dispatched on its feature would draft beside it. The second dispatch, and a spec-amend on the feature, are refused naming the running
// agent; the escape passes with its reason and is refused bare; another feature, another type, a subagent's own dispatch and a
// finished agent pass.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn a_session_spec_cycle_beside_a_running_one_on_its_feature_is_refused() {
    karo_os::log::quiet();
    let dir = TempDir::new("guard-pool-idle-amending");
    let transcript = dir.join("sess.jsonl");
    let subs = dir.join("sess/subagents");
    let meta =
        json!({"agentType": "spec-cycle", "description": "483 amendment: the GM's pilot review"});
    agent(
        &subs,
        "abb4",
        &meta,
        &user("TREE=/t FEATURE=483 WHAT=the pilot review"),
    );
    let none = json!({});
    let second = "TREE=/t FEATURE=483 WHAT=round 2";

    let r = dispatch(&transcript, "spec-cycle", second, &none);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("pool-idle: feature 483 already has a spec-cycle running (agent abb4, \"483 amendment: the GM's pilot review\", last written "));
    assert!(r
        .stderr
        .contains("a second spec-cycle would draft beside it"));
    let r = dispatch(
        &transcript,
        "spec-amend",
        "Feature 483 in /t: draft it",
        &none,
    );
    assert_eq!(r.code, 2);
    let r = dispatch(
        &transcript,
        "spec-cycle",
        &format!("{second}\nSPEC_CYCLE_OK: x"),
        &none,
    );
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("SPEC_CYCLE_OK with no reason given"));

    for (kind, prompt, extra) in [
        (
            "spec-cycle",
            format!("{second}\nSPEC_CYCLE_OK: its agent was stopped by hand"),
            none.clone(),
        ),
        (
            "spec-cycle",
            "TREE=/t FEATURE=484 WHAT=x".to_owned(),
            none.clone(),
        ),
        (
            "spec-cycle",
            "TREE=/t WHAT=no feature named".to_owned(),
            none.clone(),
        ),
        ("spec-fidelity", second.to_owned(), none.clone()),
        (
            "spec-amend",
            "Feature 483 in /t".to_owned(),
            json!({"agent_id": "abb4"}),
        ),
        (
            "spec-cycle",
            second.to_owned(),
            json!({"transcript_path": ""}),
        ),
    ] {
        let r = dispatch(&transcript, kind, &prompt, &extra);
        assert_eq!((r.code, r.stdout.as_str(), r.stderr.as_str()), (0, "", ""));
    }
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "transcript_path": transcript.to_string_lossy(),
            "tool_input": {"command": "true"}}),
    };
    assert_eq!(run(&mut event, &[GUARD]).code, 0);

    agent(
        &subs,
        "abb4",
        &json!({"agentType": "spec-cycle", "finished": true}),
        &user("FEATURE=483"),
    );
    assert_eq!(dispatch(&transcript, "spec-cycle", second, &none).code, 0);
}

// Would catch the session's agent started beside the program's drafter, in one feature's directory.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn a_spec_cycle_beside_the_program_s_on_its_feature_is_refused() {
    karo_os::log::quiet();
    let dir = TempDir::new("guard-pool-idle-amending-program");
    let asks = dir.join("repo/.git/karo-spec-cycle/asks");
    std::fs::create_dir_all(&asks).unwrap();
    std::fs::write(dir.join("repo/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let at = json!({"cwd": dir.join("repo").to_string_lossy()});
    let sent = || {
        dispatch(
            &dir.join("sess.jsonl"),
            "spec-cycle",
            "TREE=/t FEATURE=483 WHAT=x",
            &at,
        )
    };
    std::fs::write(asks.join("484.json"), "{}").unwrap();
    assert_eq!(sent().code, 0);
    std::fs::write(asks.join("483.json"), "{}").unwrap();
    let r = sent();
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("feature 483 already has a cycle by `make spec-cycle` standing; a second spec-cycle would draft"));
}

// The feature is the prompt's first form of four, in order; a prompt naming none has none.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn the_feature_is_read_from_the_prompt_s_first_form() {
    assert_eq!(
        feature_of("CLONE=/c FEATURE=461-landing-lane. Finish").as_deref(),
        Some("461")
    );
    assert_eq!(
        feature_of("`export SPECIFY_FEATURE=479-process-idents`").as_deref(),
        Some("479")
    );
    assert_eq!(
        feature_of("Feature 481 (specs/open/features/482-x/): carry").as_deref(),
        Some("481")
    );
    assert_eq!(
        feature_of("amend specs/open/features/483-process-ident-format/spec.md").as_deref(),
        Some("483")
    );
    assert_eq!(feature_of("FEATURE=12 feature 13").as_deref(), Some("12"));
    assert_eq!(feature_of("features 483"), None);
    let moved = "amend specs/open/features/483-process-ident-format/spec.md"; // where open features stand
    assert_eq!(feature_of(moved).as_deref(), Some("483"));
}

// The prompt is the first record's message, a string or a text block; an unreadable or malformed one has none.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn the_prompt_is_the_transcript_s_first_message() {
    let dir = TempDir::new("guard-pool-idle-amending-prompt");
    let at = dir.join("t.jsonl");
    std::fs::write(
        &at,
        format!(
            "{}\n{}\n",
            json!({"message": {"content": [{"type": "text", "text": "FEATURE=7"}]}}),
            user("later")
        ),
    )
    .unwrap();
    assert_eq!(prompt_of(&at).as_deref(), Some("FEATURE=7"));
    std::fs::write(&at, "not json\n").unwrap();
    assert_eq!(prompt_of(&at), None);
    assert_eq!(prompt_of(&dir.join("absent.jsonl")), None);
}

// Only a drafter of the feature, unfinished, its transcript moved within the window, runs: a stale transcript, a missing or
// malformed meta, another type, a finished one, another feature and a missing directory are none; several are named by id.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn a_running_drafter_is_unfinished_recent_and_of_the_feature() {
    let dir = TempDir::new("guard-pool-idle-amending-running");
    let subs = dir.join("subagents");
    let cycle = json!({"agentType": "spec-cycle", "description": "d"});
    let first = user("FEATURE=483");
    agent(&subs, "b2", &cycle, &first);
    agent(
        &subs,
        "a1",
        &json!({"agentType": "spec-amend"}),
        &user("Feature 483 in /t"),
    );
    agent(&subs, "c-stale", &cycle, &first);
    let old = SystemTime::now() - Duration::from_secs(WINDOW_S + 60);
    File::options()
        .write(true)
        .open(subs.join("agent-c-stale.jsonl"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    agent(
        &subs,
        "d-fidelity",
        &json!({"agentType": "spec-fidelity"}),
        &first,
    );
    agent(
        &subs,
        "e-done",
        &json!({"agentType": "spec-cycle", "finished": true}),
        &first,
    );
    agent(&subs, "f-other", &cycle, &user("FEATURE=484"));
    agent(&subs, "g-nometa", &cycle, &first);
    std::fs::remove_file(subs.join("agent-g-nometa.meta.json")).unwrap();
    agent(&subs, "h-badmeta", &cycle, &first);
    std::fs::write(subs.join("agent-h-badmeta.meta.json"), "{").unwrap();
    std::fs::write(subs.join("agent-i.meta.json"), "{}").unwrap();
    std::fs::write(subs.join("stall-ack"), "").unwrap();

    let ids: Vec<String> = running(&subs, "483").into_iter().map(|r| r.id).collect();
    assert_eq!(ids, ["a1", "b2"]);
    let first = running(&subs, "483").into_iter().next().unwrap();
    assert_eq!(
        (
            first.kind.as_str(),
            first.description.as_str(),
            first.age < 60
        ),
        ("spec-amend", "", true)
    );
    assert!(running(&dir.join("absent"), "483").is_empty());
}

fn send(transcript: &Path, to: &str, message: &str) -> Reply {
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"hook_event_name": "PreToolUse", "tool_name": "SendMessage",
            "transcript_path": transcript.to_string_lossy(), "tool_input": {"to": to, "message": message}}),
    };
    run(&mut event, &[GUARD])
}

// A `SendMessage` resuming a finished drafter while another drafter of its feature runs is refused naming the running one; the escape
// passes with its reason and is refused bare; the resumed one alone, a non-drafter, an unknown or unreadable target, a target with no
// feature and a call with no tool input pass.
// Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
#[test]
fn a_resume_of_a_drafter_beside_another_running_on_its_feature_is_refused() {
    karo_os::log::quiet();
    let dir = TempDir::new("guard-pool-idle-amending-resume");
    let transcript = dir.join("sess.jsonl");
    let subs = dir.join("sess/subagents");
    let done = json!({"agentType": "spec-cycle", "description": "483 first", "finished": true});
    agent(&subs, "a483", &done, &user("Feature 483 in /t: amend"));
    let ok = |r: Reply| {
        assert_eq!(
            (r.code, r.stdout, r.stderr),
            (0, String::new(), String::new())
        );
    };

    ok(send(&transcript, "a483", "round 2"));
    agent(
        &subs,
        "b483",
        &json!({"agentType": "spec-amend", "description": "483 second"}),
        &user("FEATURE=483"),
    );
    let r = send(&transcript, "a483", "round 2");
    assert_eq!(r.code, 2);
    assert!(r
        .stderr
        .contains("already has a spec-amend running (agent b483, \"483 second\", last written "));
    assert!(r
        .stderr
        .contains("resuming spec-cycle a483 would draft beside it"));
    assert!(r
        .stderr
        .contains("To resume it anyway: a message line SPEC_CYCLE_OK="));
    let r = send(&transcript, "a483", "round 2\nSPEC_CYCLE_OK: x");
    assert!(r.stderr.contains("SPEC_CYCLE_OK with no reason given"));
    ok(send(
        &transcript,
        "a483",
        "round 2\nSPEC_CYCLE_OK: the other was stopped by hand",
    ));
    ok(send(&transcript, "b483", "go on"));

    agent(
        &subs,
        "c-fid",
        &json!({"agentType": "spec-fidelity"}),
        &user("FEATURE=483"),
    );
    agent(&subs, "d-none", &done, &user("no feature named"));
    agent(&subs, "e-bad", &done, &user("FEATURE=483"));
    std::fs::write(subs.join("agent-e-bad.meta.json"), "{").unwrap();
    std::fs::write(subs.join("agent-f-nofile.meta.json"), done.to_string()).unwrap();
    for to in [
        "c-fid", "d-none", "e-bad", "f-nofile", "absent", "../a483", "main", "",
    ] {
        ok(send(&transcript, to, "go on"));
    }
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"hook_event_name": "PreToolUse", "tool_name": "SendMessage", "transcript_path": transcript.to_string_lossy()}),
    };
    assert_eq!(run(&mut event, &[GUARD]).code, 0);
}
