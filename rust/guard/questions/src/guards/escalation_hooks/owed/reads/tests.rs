// The prompt's readings are made beside the session and kept: what a prompt takes from them, what it reads itself, and what is done
// where none come.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{file, latest, make, start, start_by, Reads, HOW, LOST_S};
use crate::guards::escalation_hooks::judge;
use crate::guards::escalation_hooks::owed::{arbiter, note, remind};

// A clone whose list holds an item with no date, one due and one in hand, and which owes a ruling.
fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-reads-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let row = |note: &str, when: &str| json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": when, "state": "open", "reminded": 0});
    let rows = [
        row("words", "it lands"),
        row("dated", "1970-01-01T00:00"),
        row("in hand", "1970-01-01T00:00"),
    ];
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(d.join(".git/karo-owed.jsonl"), text).unwrap();
    let owed = json!({"ask:x": {"kind": "ask", "t": 1.0}});
    std::fs::write(d.join(".git/arbiter-owed.json"), owed.to_string()).unwrap();
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

// A session's transcript in `d` with one agent running, whose prompt names item 3.
fn transcript(d: &Path) -> String {
    let agents = d.join("s/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    let meta = json!({"agentType": "general-purpose", "description": "count"});
    std::fs::write(agents.join("agent-a3.meta.json"), meta.to_string()).unwrap();
    let brief = json!({"type": "user", "message": {"content": "for owed #3: count"}});
    std::fs::write(agents.join("agent-a3.jsonl"), format!("{brief}\n")).unwrap();
    let launched = json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "launched"}]}, "toolUseResult": {"status": "async_launched", "agentId": "a3"}});
    let at = d.join("s.jsonl");
    std::fs::write(&at, format!("{launched}\n")).unwrap();
    at.to_string_lossy().into_owned()
}

// Asserts STOP_HOOKS_TIME_BUDGET.prompt_reads_after.
#[test]
fn a_prompt_takes_what_was_kept_and_reads_the_small_files_itself() {
    let d = world("kept");
    let t = transcript(&d);
    // before any reading: the dates are read, and nothing is known of the rest
    let none = latest(&d, &t);
    assert_eq!(none, Reads::default());
    let said = note(&d, &none, false).unwrap();
    assert!(said.contains("#2 dated") && said.contains("#3 in hand"));
    assert_eq!(arbiter(&d, &none, None), None);
    make(&d, &t);
    let kept = latest(&d, &t);
    assert_eq!(kept, Reads::made(&d, &t));
    assert_eq!(
        (&kept.taken, &kept.rule),
        (&vec![3], &vec!["ask:x".to_owned()])
    );
    let said = note(&d, &kept, false).unwrap();
    assert!(said.contains("#2 dated") && !said.contains("#3"), "{said}");
    assert!(arbiter(&d, &kept, None).unwrap().contains("ask:x"));
    // what another session's agents have in hand is not this one's
    assert!(latest(&d, "/other.jsonl").taken.is_empty());
    // a condition kept as holding names its item; one since closed, and a trigger since ruled, are not named
    let held = Reads {
        held: vec![1],
        ..kept
    };
    assert!(note(&d, &held, false).unwrap().contains("#1 words"));
    std::fs::write(d.join(".git/arbiter-owed.json"), "{}").unwrap();
    std::fs::write(d.join(".git/karo-owed.jsonl"), "").unwrap();
    assert_eq!(
        (note(&d, &held, false), arbiter(&d, &held, None)),
        (None, None)
    );
}

// A maker that is broken must not leave the prompt with old readings for good.
// Asserts STOP_HOOKS_TIME_BUDGET.prompt_reads_after.
#[test]
fn readings_that_never_come_are_made_in_the_prompt() {
    let d = world("lost");
    start_by(&d, "", Path::new("true"));
    assert_eq!(latest(&d, ""), Reads::default());
    // asked again, the first asking still stands
    karo_text::env::set("KARO_OWED_NOW", (1_000_000 + LOST_S - 1).to_string());
    start(&d, "");
    assert_eq!(latest(&d, ""), Reads::default());
    karo_text::env::set("KARO_OWED_NOW", (1_000_000 + LOST_S).to_string());
    assert_eq!(latest(&d, "").rule, ["ask:x"]);
    assert!(!file(&d, ".asked").exists());
}

// Asserts STOP_HOOKS_TIME_BUDGET.prompt_reads_after.
#[test]
fn one_reading_is_made_at_a_time_and_a_test_may_have_it_in_the_prompt() {
    use karo_os::os_lock::{asked, LOCK_EX};
    let d = world("one");
    let lock = std::fs::File::create(file(&d, ".lock")).unwrap();
    assert!(asked(&lock, LOCK_EX).unwrap());
    make(&d, "");
    assert!(!file(&d, "").exists());
    karo_os::tool::flock_released(&lock);
    make(&d, "");
    assert!(file(&d, "").exists());
    std::fs::remove_file(file(&d, "")).unwrap();
    karo_text::env::set(HOW, "now");
    start(&d, "");
    assert!(!file(&d, ".asked").exists());
    assert_eq!(latest(&d, "").rule, ["ask:x"]);
}

// A Stop that asked git itself would wait for it at every turn's end: it goes by the reading kept, so a condition come true since is
// named only once the next reading has it. A date needs no reading.
// Asserts STOP_HOOKS_TIME_BUDGET.stop_reads_kept.
#[test]
fn the_stop_goes_by_the_kept_reading_of_a_condition_and_reads_a_date_itself() {
    use karo_os::testkit::git::run;
    let d = world("stop");
    let at = d.to_string_lossy().into_owned();
    for args in [
        &["init", "-q", "-b", "develop"][..],
        &["commit", "-q", "--allow-empty", "-m", "x"],
    ] {
        assert!(run(&at, args).ok(), "{args:?}");
    }
    let row = |note: &str, when: &str| json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": when, "state": "open", "reminded": 0});
    let rows = [
        row(
            "held",
            &format!(
                "ref:develop {}",
                run(&at, &["rev-parse", "HEAD"]).out.trim()
            ),
        ),
        row("dated", "1970-01-01T00:00"),
    ];
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(d.join(".git/karo-owed.jsonl"), text).unwrap();
    let late = remind(&d, 1_000_000, "", &latest(&d, ""));
    assert_eq!(late.len(), 1);
    assert!(late[0].starts_with("#2 dated"), "{late:?}");
    make(&d, "");
    let late = remind(&d, 1_000_000, "", &latest(&d, ""));
    assert_eq!(late.len(), 1);
    assert!(late[0].starts_with("#1 held"), "{late:?}");
}

// Each rule of the Stop leaves a row of its own, so that a slow Stop names the rule and not the seven of them together.
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn each_rule_of_the_stop_is_timed_by_its_name() {
    use karo_hooks::protocol::{timing::parts, Event};
    let d = world("timed");
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "transcript_path": "", "last_assistant_message": "Done."}),
    };
    parts();
    judge(&e, &karo_os::session::Session::from_input(&e.input), &d);
    let timed: Vec<&str> = parts().into_iter().map(|(name, _)| name).collect();
    for rule in [
        "owed", "standing", "defer", "estimate", "underway", "landing", "unfiled",
    ] {
        assert!(timed.contains(&rule), "{rule}: {timed:?}");
    }
}
