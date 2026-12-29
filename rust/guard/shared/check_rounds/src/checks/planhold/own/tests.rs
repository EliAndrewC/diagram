use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::{hold, launched, refusal, restore, snapshot};
use karo_os::tempdir::TempDir;

const HOME: &str = "specs/open/standalone-tasks";
const HEADER: &str = "---\nid: S7\ntitle: the well\ntype: Hook\n---\n\n";
const SECTION: &str =
    "### S7 (the well)\n\nheld body of the section stands here\n\n### S7 Approach\n\n1. dig it\n";

// Writes `text` to `rel` under `root`; its path.
fn put(root: &Path, rel: &str, text: &str) -> PathBuf {
    let at = root.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, text).unwrap();
    at
}

// The state once a review on the bundle `name`, its blocks' keys `keys`, was dispatched for the tree `root` and launched.
fn reviewed(root: &Path, name: &str, keys: &[&str]) -> Value {
    let sha = "0123abcd".repeat(8);
    let text: String = keys
        .iter()
        .map(|k| format!("<!-- block \"{k}\" sha256 {sha} -->\n"))
        .collect();
    put(root, &format!("out/{name}/blocks.md"), &text);
    let mut state = json!({});
    let prompt = format!("Read {}/out/{name}/MANIFEST.md", root.display());
    hold(&mut state, "h", &prompt, 900.0, Some(root));
    launched(&mut state, "h", "ag", true, "");
    state
}

fn edit(state: &Value, root: &Path, file: &Path, old: &str) -> String {
    let ti = json!({"file_path": file, "old_string": old});
    refusal(state, Some(root), "Edit", &ti, 1000.0)
}

fn shell(state: &Value, root: &Path, command: &str) -> String {
    let ti = json!({ "command": command });
    refusal(state, Some(root), "Bash", &ti, 1000.0)
}

// What the end of a call that wrote `text` to `file` says.
fn after(state: &mut Value, root: &Path, file: &Path, text: &str) -> String {
    snapshot(state, Some(root), 1000.0);
    std::fs::write(file, text).unwrap();
    restore(state, Some(root), "call")
}

// A standalone task's section is held in its own file. Would catch a hold that looks in a plan.md alone, which the standalone tasks' home
// has none of: every write below would pass.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_standalone_tasks_section_is_held_in_its_own_file() {
    let root = TempDir::new("planhold-own");
    let whole = format!("{HEADER}{SECTION}");
    let file = put(&root, &format!("{HOME}/S7.md"), &whole);
    let state = reviewed(&root, "plan-standalone-tasks-S7-0123abcd", &[]);
    let said = edit(&state, &root, &file, "held body");
    let running = "the plan review of S7's section in specs/open/standalone-tasks/S7.md is running (agent ag)";
    assert!(said.contains(running), "{said}");
    let write = |content: &str| {
        let ti = json!({"file_path": file, "content": content});
        refusal(&state, Some(&root), "Write", &ti, 1000.0)
    };
    assert!(write("another text").contains(running));
    assert_eq!(write(&whole.replace("type: Hook", "type: Review")), "");
    // its header is no part of the section, and another task's file is another plan
    assert_eq!(edit(&state, &root, &file, "type: Hook"), "");
    let other = put(&root, &format!("{HOME}/S8.md"), &whole.replace("S7", "S8"));
    assert_eq!(edit(&state, &root, &other, "held body"), "");
    // a shell write names the file, from any folder
    let sed = "sed -i 's/held body of the section stands here/x/' S7.md";
    assert!(shell(&state, &root, sed).contains(running));
    let echo = "echo 'held body of the section' > S7.md";
    assert!(shell(&state, &root, echo).contains(running));
    assert_eq!(shell(&state, &root, &sed.replace("S7", "S8")), "");
    assert_eq!(shell(&state, &root, "grep 'held body of the' S7.md"), "");
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_changed_section_is_written_back_into_its_own_file() {
    let root = TempDir::new("planhold-own-back");
    let whole = format!("{HEADER}{SECTION}");
    let file = put(&root, &format!("{HOME}/S7.md"), &whole);
    let mut state = reviewed(&root, "plan-standalone-tasks-S7-0123abcd", &[]);
    // the header's change stays, the section's goes, and so does a line put after it
    let new = whole
        .replace("type: Hook", "type: Review")
        .replace("held body", "CHANGED body")
        + "\na line more\n";
    let msg = after(&mut state, &root, &file, &new);
    let said = "changed S7's section of specs/open/standalone-tasks/S7.md while";
    assert!(msg.contains(said), "{msg}");
    assert!(msg.contains("the held text is written back"), "{msg}");
    let back = std::fs::read_to_string(&file).unwrap();
    assert_eq!(back, whole.replace("type: Hook", "type: Review"));
    // the file gone is said once, and nothing is claimed of it
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::remove_file(&file).unwrap();
    let msg = restore(&mut state, Some(&root), "call");
    assert!(msg.contains("NOTHING of it is written back"), "{msg}");
    assert_eq!(restore(&mut state, Some(&root), "call"), "");
}

// A section with no heading of its own is reviewed under one made of its title, which its file does not have.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_section_with_no_heading_is_held_from_its_first_word() {
    let root = TempDir::new("planhold-own-bare");
    let whole = format!("{HEADER}held body of the section stands here\n\n#### Why\n\nthe reason\n");
    let file = put(&root, &format!("{HOME}/S7.md"), &whole);
    let keys = ["### S7 (the well)"];
    let mut state = reviewed(&root, "plan-standalone-tasks-blocks-S7-0123abcd", &keys);
    let said = edit(&state, &root, &file, "held body");
    assert!(said.contains("the plan review of 1 block(s) in"), "{said}");
    assert_eq!(edit(&state, &root, &file, "the reason"), "");
    let new = whole.replace("held body", "CHANGED");
    let msg = after(&mut state, &root, &file, &new);
    assert!(msg.contains("written back"), "{msg}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), whole);
}

// One review's blocks may stand in the plan and in several tasks' files, a heading two files share counted over the whole plan. Would
// catch a hold that stops at the first file, or takes the shared heading for the first file's.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_reviews_blocks_are_held_in_every_file_they_stand_in() {
    let root = TempDir::new("planhold-own-blocks");
    let d = "specs/open/features/900-a";
    let plan = "# plan\n\n## T01 the bath\n\nthe plan's own words\n";
    let plan_md = put(&root, &format!("{d}/plan.md"), plan);
    let text = |id: &str| {
        format!("---\nid: F900.{id}\ntitle: t\ntype: Hook\n---\n\n### {id} (t)\n\nfirst of {id}\n\n### Notes\n\nnotes of {id}\n")
    };
    let two = put(&root, &format!("{d}/tasks/F900.T02.md"), &text("T02"));
    let three = put(&root, &format!("{d}/tasks/F900.T03.md"), &text("T03"));
    let keys = ["## T01 the bath", "### T02 (t)", "### Notes#2"];
    let mut state = reviewed(&root, "plan-900-a-blocks-T01-T02-0123abcd", &keys);
    let said = edit(&state, &root, &plan_md, "own words");
    assert!(said.contains("in feature 900-a's plan.md is"), "{said}");
    let said = edit(&state, &root, &two, "first of T02");
    assert!(said.contains("F900.T02.md is running"), "{said}");
    assert_eq!(edit(&state, &root, &two, "notes of T02"), "");
    let said = edit(&state, &root, &three, "notes of T03");
    assert!(said.contains("F900.T03.md is running"), "{said}");
    assert_eq!(edit(&state, &root, &three, "first of T03"), "");
    // one call changes a block in each of two files: both are put back
    snapshot(&mut state, Some(&root), 1000.0);
    std::fs::write(&plan_md, plan.replace("own words", "other words")).unwrap();
    let new = text("T03").replace("notes of", "CHANGED");
    let msg = after(&mut state, &root, &three, &new);
    assert!(msg.contains("plan.md, "), "{msg}");
    assert!(msg.contains("F900.T03.md while"), "{msg}");
    assert_eq!(std::fs::read_to_string(&plan_md).unwrap(), plan);
    assert_eq!(std::fs::read_to_string(&three).unwrap(), text("T03"));
}

// A feature's task with a file of its own is held there though the plan names it; a finished one's file is held by nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_features_task_file_is_held_while_it_is_open() {
    let root = TempDir::new("planhold-own-feature");
    let d = "specs/open/features/900-a";
    let plan = "# plan\n\n## About T02\n\nwords of it\n";
    let plan = put(&root, &format!("{d}/plan.md"), plan);
    let text = "---\nid: F900.T02\ntitle: t\ntype: Hook\n---\n\n### T02 (t)\n\nheld body\n";
    let file = put(&root, &format!("{d}/tasks/F900.T02.md"), text);
    let state = reviewed(&root, "plan-900-a-T02-0123abcd", &[]);
    let said = edit(&state, &root, &file, "held body");
    assert!(said.contains("F900.T02.md is running"), "{said}");
    assert_eq!(edit(&state, &root, &plan, "words of it"), "");
    std::fs::remove_file(&file).unwrap();
    let done = put(&root, &format!("{d}/tasks/closed/F900.T02.md"), text);
    let state = reviewed(&root, "plan-900-a-T02-0123abcd", &[]);
    assert_eq!(edit(&state, &root, &done, "held body"), "");
}
