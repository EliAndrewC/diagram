// Rule `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads`, `scratch` (470 T102): the main session's Read of a scratchpad file is refused with its Bash read named; a subagent's,
// a file outside a scratchpad and a clone with no pool pass; `SCRATCH_READ_OK` opens a permit, refused bare.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::judge;
use super::{compliant, scratch, PERMIT_FILE};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;
use crate::shared::tempdir::TempDir;

const PAD: &str = "/tmp/claude-1000/-diagram/c6fd72d1/scratchpad";

fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-coordinator-scratch-{tag}"));
    let base = dir.path().canonicalize().unwrap();
    let clone = base.join("c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let pool = json!({"trees": [{"tree": base.join("c-t1"), "feature": "470", "tasks": ["T1"], "since": ""}]});
    std::fs::write(clone.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    (dir, clone)
}

fn ask(tool: &str, input: &Value, clone: &Path, agent: &str, at: f64) -> Vec<Answer> {
    crate::shared::log::quiet();
    let mut row = json!({"tool_name": tool, "tool_input": input, "cwd": clone});
    if !agent.is_empty() {
        row["agent_id"] = json!(agent);
    }
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: row,
    };
    judge(&e, &Session::from_input(&e.input), Some(clone), at)
}

fn read(clone: &Path, file: &str, agent: &str, at: f64) -> Vec<Answer> {
    ask("Read", &json!({ "file_path": file }), clone, agent, at)
}

fn refused(answers: &[Answer]) -> String {
    let [Answer::Refuse(text)] = answers else {
        panic!("expected one refusal, got {answers:?}")
    };
    text.clone()
}

// The helper's own miss, so its panic is a line a test reaches (repair r214).
#[test]
#[should_panic(expected = "expected one refusal, got []")]
fn the_helper_panics_where_no_refusal_came() {
    refused(&[]);
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
#[test]
fn the_main_sessions_read_of_a_scratchpad_file_is_refused_naming_cat() {
    let (_d, clone) = world("refused");
    let file = format!("{PAD}/handover-12-03.md");
    let text = refused(&read(&clone, &file, "", 1000.0));
    let head = format!("BLOCKED: a Read of {file}");
    assert!(text.starts_with(&head), "{text}");
    assert!(text.contains(&format!("cat {file}")), "{text}");
    let escape = "SCRATCH_READ_OK=\"<why, two words or more>\" true";
    assert!(text.contains(escape), "{text}");
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
#[test]
fn a_part_read_names_its_sed_lines() {
    let (_d, clone) = world("part");
    let file = format!("{PAD}/briefs/470-T1.txt");
    let input = json!({"file_path": file, "offset": 40, "limit": 20});
    let text = refused(&ask("Read", &input, &clone, "", 1000.0));
    assert!(text.contains(&format!("sed -n '40,59p' {file}")), "{text}");
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
#[test]
fn the_compliant_read_by_offset_and_limit() {
    assert_eq!(compliant("/p/x", &json!({})), "cat /p/x");
    let offset = compliant("/p/x", &json!({"offset": 5}));
    assert_eq!(offset, "sed -n '5,$p' /p/x");
    let limit = compliant("/p/x", &json!({"limit": 3}));
    assert_eq!(limit, "sed -n '1,3p' /p/x");
    assert_eq!(compliant("/p/x y", &json!({})), "cat '/p/x y'");
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
#[test]
fn what_a_scratchpad_file_is() {
    assert!(scratch(&format!("{PAD}/x.md")));
    assert!(scratch(&format!("{PAD}/briefs/470-T1.txt")));
    let other = "/tmp/claude-1000/-diagram/other-session/scratchpad/old.md";
    assert!(scratch(other));
    assert!(!scratch(PAD), "the directory itself");
    let output = "/tmp/claude-1000/-diagram/c6fd72d1/tasks/b1.output";
    assert!(!scratch(output));
    assert!(!scratch("/home/agent/scratchpad/x.md"));
    assert!(!scratch("/diagram/specs/470-builder-throughput/tasks.md"));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
#[test]
fn what_passes() {
    let (_d, clone) = world("passes");
    let file = format!("{PAD}/x.md");
    // a builder reads its brief
    let builder = read(&clone, &file, "a5dd43c87068bca07", 1000.0);
    assert!(builder.is_empty());
    let tasks = clone.join("specs/470/tasks.md");
    let clones = read(&clone, &tasks.to_string_lossy(), "", 1000.0);
    assert!(clones.is_empty());
    let output = "/tmp/claude-1000/-diagram/s/tasks/b.output";
    assert!(read(&clone, output, "", 1000.0).is_empty());
    // no pool, no coordinator
    std::fs::remove_file(clone.join(".git/builder-pool.json")).unwrap();
    assert!(read(&clone, &file, "", 1000.0).is_empty());
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
#[test]
fn the_escape_opens_a_permit_and_is_refused_bare() {
    let (_d, clone) = world("escape");
    let file = format!("{PAD}/x.md");
    let bash = |cmd: &str, at: f64| ask("Bash", &json!({ "command": cmd }), &clone, "", at);
    let bare = refused(&bash("SCRATCH_READ_OK=x true", 1000.0));
    let unreasoned = bare.contains("SCRATCH_READ_OK with no reason given");
    assert!(unreasoned, "{bare}");
    assert!(!clone.join(".git").join(PERMIT_FILE).exists());
    assert!(bash("SCRATCH_READ_OK=\"an image to view\" true", 1000.0).is_empty());
    // within the permit, then past it
    assert!(read(&clone, &file, "", 1001.0).is_empty());
    assert!(!read(&clone, &file, "", 1700.0).is_empty());
    // the edit permit is not the read's, nor the other way
    assert!(bash("COORDINATOR_EDIT_OK=\"one typo fixed\" true", 2000.0).is_empty());
    assert!(!read(&clone, &file, "", 2001.0).is_empty());
    let input = json!({"file_path": clone.join("rust/x.rs"), "old_string": "x", "new_string": "y"});
    assert!(bash("SCRATCH_READ_OK=\"an image to view\" true", 3000.0).is_empty());
    let mut answers = ask("Edit", &input, &clone, "", 3001.0);
    assert!(matches!(answers.pop(), Some(Answer::Refuse(_))));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
#[test]
fn a_mention_opens_no_permit() {
    let (_d, clone) = world("mention");
    let cmd = "grep -rn 'SCRATCH_READ_OK=\"two words here\" true' docs";
    assert!(ask("Bash", &json!({ "command": cmd }), &clone, "", 1000.0).is_empty());
    assert!(!clone.join(".git").join(PERMIT_FILE).exists());
}
