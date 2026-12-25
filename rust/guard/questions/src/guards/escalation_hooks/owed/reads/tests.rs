// The prompt's readings are made beside the session and kept: what a prompt takes from them, what it reads itself, and what is done
// where none come.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{at_prompt, file, make, start, start_by, Reads, HOW, LOST_S};
use crate::guards::escalation_hooks::owed::{arbiter, note};

// A clone whose list holds an item with no date, one due and one in hand, and which owes a ruling.
fn world(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-reads-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let row = |note: &str, when: &str| json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": when, "state": "open", "reminded": 0});
    let rows = [
        row("words", "it lands"),
        row("dated", "1970-01-01T00:00"),
        row("in hand", "1970-01-01T00:00"),
    ];
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(d.join(".git/l7r-owed.jsonl"), text).unwrap();
    let owed = json!({"ask:x": {"kind": "ask", "t": 1.0}});
    std::fs::write(d.join(".git/arbiter-owed.json"), owed.to_string()).unwrap();
    l7r_base::env::set("L7R_OWED_NOW", "1000000");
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
    let none = at_prompt(&d, &t);
    assert_eq!(none, Reads::default());
    let said = note(&d, &none).unwrap();
    assert!(said.contains("#2 dated") && said.contains("#3 in hand"));
    assert_eq!(arbiter(&d, &none), None);
    make(&d, &t);
    let kept = at_prompt(&d, &t);
    assert_eq!(kept, Reads::made(&d, &t));
    assert_eq!(
        (&kept.taken, &kept.rule),
        (&vec![3], &vec!["ask:x".to_owned()])
    );
    let said = note(&d, &kept).unwrap();
    assert!(said.contains("#2 dated") && !said.contains("#3"), "{said}");
    assert!(arbiter(&d, &kept).unwrap().contains("ask:x"));
    // what another session's agents have in hand is not this one's
    assert!(at_prompt(&d, "/other.jsonl").taken.is_empty());
    // a condition kept as holding names its item; one since closed, and a trigger since ruled, are not named
    let held = Reads {
        held: vec![1],
        ..kept
    };
    assert!(note(&d, &held).unwrap().contains("#1 words"));
    std::fs::write(d.join(".git/arbiter-owed.json"), "{}").unwrap();
    std::fs::write(d.join(".git/l7r-owed.jsonl"), "").unwrap();
    assert_eq!((note(&d, &held), arbiter(&d, &held)), (None, None));
}

// A maker that is broken must not leave the prompt with old readings for good.
// Asserts STOP_HOOKS_TIME_BUDGET.prompt_reads_after.
#[test]
fn readings_that_never_come_are_made_in_the_prompt() {
    let d = world("lost");
    start_by(&d, "", Path::new("true"));
    assert_eq!(at_prompt(&d, ""), Reads::default());
    // asked again, the first asking still stands
    l7r_base::env::set("L7R_OWED_NOW", (1_000_000 + LOST_S - 1).to_string());
    start(&d, "");
    assert_eq!(at_prompt(&d, ""), Reads::default());
    l7r_base::env::set("L7R_OWED_NOW", (1_000_000 + LOST_S).to_string());
    assert_eq!(at_prompt(&d, "").rule, ["ask:x"]);
    assert!(!file(&d, ".asked").exists());
}

// Asserts STOP_HOOKS_TIME_BUDGET.prompt_reads_after.
#[test]
fn one_reading_is_made_at_a_time_and_a_test_may_have_it_in_the_prompt() {
    use l7r_base::os_lock::{asked, LOCK_EX};
    let d = world("one");
    let lock = std::fs::File::create(file(&d, ".lock")).unwrap();
    assert!(asked(&lock, LOCK_EX).unwrap());
    make(&d, "");
    assert!(!file(&d, "").exists());
    drop(lock);
    make(&d, "");
    assert!(file(&d, "").exists());
    std::fs::remove_file(file(&d, "")).unwrap();
    l7r_base::env::set(HOW, "now");
    start(&d, "");
    assert!(!file(&d, ".asked").exists());
    assert_eq!(at_prompt(&d, "").rule, ["ask:x"]);
}
