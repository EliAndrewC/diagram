// The work-under-way Stop rule, on a final message that promised work with nothing running and the shapes beside it.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::underway;
use crate::guards::escalation_hooks::judge;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const SAID: &str = "I'm checking that now and will report the figures once it closes.";

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-underway-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

// The whole Stop's refusals over `input`.
fn refused(d: &Path, input: Value) -> Vec<String> {
    let event = Event {
        name: "Stop".to_owned(),
        input,
    };
    let session = Session::from_input(&event.input);
    let text = |a: Answer| format!("{a:?}").replace("\\n", "\n").replace("\\\"", "\"");
    judge(&event, &session, d).into_iter().map(text).collect()
}

// A Stop whose final message is `last`, the harness listing `tasks` as running.
fn stop(d: &Path, last: &str, tasks: &Value) -> Vec<String> {
    refused(
        d,
        json!({"session_id": "t", "last_assistant_message": last, "background_tasks": tasks}),
    )
}

// Words that say the session's own work goes on past the turn.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn what_says_work_is_under_way() {
    for s in [
        SAID,
        "I'm checking that now.",
        "I am now running the gate again.",
        "I'm currently looking into the b1 reuse.",
        "Right now I'm measuring the two arms.",
        "I'm still investigating at the moment.",
        "I'll report the figures once it closes.",
        "I will let you know when T54 lands.",
        "Once the close-out ends, I'll tell you what it found.",
        "I've started the gate and will report back as soon as it ends.",
    ] {
        assert!(underway(s), "{s}");
    }
}

// Another's work, a finished act, what is left, and a report that waits on the GM's own act say none.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn what_says_none() {
    for s in [
        "Two builders are running now, and the tier is building its snapshot.",
        "The builder will report back once it hands in.",
        "I'm letting the builder run; it will report when it ends.",
        "I'm keeping owed #302 open until T08 and T01 hand in.",
        "I'm not checking that now.",
        "I checked that just now.",
        "What is left: check b1's ledger writes against T01, then report the figures.",
        "When you're back, I'll report where things stand, and you can decide whether to keep going.",
        "Say go and I'll report the figures once it closes.",
        "I'll report it separately.",
        "I'm leaving T29 held for now.",
        "So I'm running the old wait, which still wakes on every note.",
    ] {
        assert!(!underway(s), "{s}");
    }
}

// Nothing listed as running, and the final message says the check is under way: held, its line quoted as said, the three ways out
// named.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn a_promise_of_work_with_nothing_running_is_held() {
    let d = world("held");
    let before = "That step accepts changes inside the decision's own folder alone. ".repeat(4);
    let last = format!("{before}My suspicion is that `b1` was reused. {SAID}");
    let got = stop(&d, &last, &json!([]));
    assert_eq!(got.len(), 1, "{got:?}");
    for words in [
        "WORK SAID TO BE UNDER WAY, NOTHING RUNNING",
        &format!("runs:\n  {SAID}\nDo one"),
        "run_in_background",
        "make owe NOTE=",
        "what is left",
        "UNDERWAY_OK: <reason: 2+ words, 8+ characters>",
    ] {
        assert!(got[0].contains(words), "{words}: {}", got[0]);
    }
}

// The sentence is quoted as said, its code span kept; where no sentence alone says it (a quotation across two), the line is.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn the_sentence_is_quoted() {
    let d = world("quoted");
    let quotes = |last: &str| stop(&d, last, &json!([]))[0].clone();
    let got = quotes("It stopped. I'm checking `b1` now. Then the rest.");
    assert!(got.contains("runs:\n  I'm checking `b1` now.\n"), "{got}");
    let got = quotes("I'm checking \"the first. the second\" now.");
    let whole = "runs:\n  I'm checking \"the first. the second\" now.\n";
    assert!(got.contains(whole), "{got}");
}

// A shell that only watches - the watchdog, the lane's wait, behind a `cd` or not - does none of the work said.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn a_watcher_alone_is_no_work() {
    let d = world("watcher");
    for command in [
        "make watchdog",
        "cd /x && make -C /x -s watchdog",
        "make -C /x lane-wait; karo-gate lane wait",
    ] {
        let tasks = json!([{"id": "b1", "type": "shell", "command": command}]);
        assert_eq!(stop(&d, SAID, &tasks).len(), 1, "{command}");
    }
}

// An agent, a workflow or a shell at work passes it, a watcher beside it or not; so does a conditional waiter, a wake itself.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn anything_at_work_passes() {
    let d = world("at-work");
    let watch = json!({"id": "b0", "type": "shell", "command": "make watchdog"});
    for task in [
        json!({"id": "a1", "type": "subagent"}),
        json!({"id": "w1", "type": "workflow"}),
        json!({"id": "b1", "type": "shell", "command": "make quick"}),
        json!({"id": "b2", "type": "shell", "command": "make quick; make watchdog"}),
        json!({"id": "b3", "type": "shell", "command": "make wait-for WHAT=x"}),
        json!({"id": "b4", "type": "shell", "command": "echo 'unclosed"}),
    ] {
        assert_eq!(stop(&d, SAID, &json!([watch, task])), [""; 0], "{task}");
    }
}

// An open owed item the line names, by its id or its words, is the wake: one item holds each line it names. One named elsewhere in
// the message, or closed, holds none.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn an_owed_wake_naming_the_work_passes() {
    let d = world("owed");
    karo_text::env::set("KARO_OWED_NOW", "2");
    let list = |state: &str| {
        let row = json!({"utc": "2026-12-18T14:20:00Z", "at": 1, "state": state,
                         "note": "check procedure-close's ledger file", "when": "T54 lands"});
        std::fs::write(d.join(".git/karo-owed.jsonl"), format!("{row}\n")).unwrap();
    };
    let none = json!([]);
    list("open");
    for last in [
        "I'm checking that now (owed #1).\nI'll report once it closes (#1).",
        "I'll report on procedure-close's ledger file once T54 lands.",
    ] {
        assert_eq!(stop(&d, last, &none), [""; 0], "{last}");
    }
    let elsewhere = format!("{SAID}\n\nAlso open: #1.");
    assert_eq!(stop(&d, &elsewhere, &none).len(), 1);
    list("done");
    let named = "I'm checking that now (owed #1).";
    assert_eq!(stop(&d, named, &none).len(), 1);
}

// No list from the harness (one before the field) is nothing known, not nothing running; a subagent's Stop is never read; quoted,
// fenced and cited words are not the session's; the reworded message passes.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn what_is_not_judged() {
    let d = world("unjudged");
    let unlisted = json!({"session_id": "t", "last_assistant_message": SAID});
    assert_eq!(refused(&d, unlisted), [""; 0]);
    let agent = json!({"session_id": "t", "last_assistant_message": SAID, "background_tasks": [], "agent_id": "a1"});
    assert_eq!(refused(&d, agent), [""; 0]);
    for last in [
        format!("> {SAID}"),
        format!("```\n{SAID}\n```"),
        format!("The message ended \"{SAID}\""),
        "Not yet checked: b1's ledger writes against T01's hand-in.".to_owned(),
    ] {
        assert_eq!(stop(&d, &last, &json!([])), [""; 0], "{last}");
    }
}

// The escape with a reason passes; with none it is held.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn the_escape() {
    let d = world("escape");
    let with = |why: &str| stop(&d, &format!("{SAID}\nUNDERWAY_OK:{why}"), &json!([]));
    assert_eq!(with(" a cron of this session wakes it"), [""; 0]);
    let got = with("");
    assert_eq!(got.len(), 1);
    assert!(got[0].contains("UNDERWAY_OK WITH NO REASON"), "{got:?}");
}

// Each branch of each pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn each_branch_of_work_under_way_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::WORKING,
        &[
            "I'm now checking",
            "I am right currently testing",
            "I'm also fixing it now",
            "I'm building it at the moment",
            "Currently, I'm going",
            "still I'm reading",
        ],
    );
    matched(
        &super::REPORTS,
        &[
            "I'll report once it closes",
            "I will tell  you when",
            "I'm on it and  will report after",
            "I'll let you know later",
            "I'll update you as soon as",
            "I'll get  back to you once",
            "I'll follow up afterwards",
            "once it is, I'll come back",
        ],
    );
    matched(
        &super::GM_BACK,
        &[
            "when you're back",
            "once you return",
            "after you are  ready",
            "as soon as you're here",
            "when you're awake",
            "when you are up",
        ],
    );
    matched(&super::SENTENCE, &["a b."]);
}

// A quiet job at work (`make quiet-job`) is work under way, though the harness lists nothing: its failure wakes the session.
// Asserts COORDINATOR_KEPT_AWAKE.under_way_said_held.
#[test]
fn a_quiet_job_at_work_is_work_under_way() {
    let d = world("quiet-job");
    let mut job = std::process::Command::new("bash")
        .args(["-c", "read -r _", karo_lane::quiet_job::FLAG, "j"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    karo_lane::quiet_job::write(&d.join(".git"), "j", "land it", job.id()).unwrap();
    // a process just started can show an empty command line for a moment, which a loaded host makes long enough to read
    let secs = std::time::Duration::from_secs;
    let up = || karo_lane::quiet_job::running(&d.join(".git"), std::path::Path::new("/proc"));
    assert!(karo_base::poll::until(secs(20), secs(1) / 100, up));
    assert!(stop(&d, SAID, &json!([])).is_empty());
    drop(job.stdin.take());
    job.wait().unwrap();
    assert_eq!(stop(&d, SAID, &json!([])).len(), 1);
}
