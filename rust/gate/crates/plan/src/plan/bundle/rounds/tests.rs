//! The rounds before, in a plan review's bundle (467 T15).

use std::path::Path;

use serde_json::{json, Value};

use super::super::super::record::record_task;
use super::super::super::sections::{digest, task_sections};
use super::super::super::tests::{git, repo};
use super::super::{delta_prompt, task_prompt};
use crate::checks::scratch;

const PLAN: &str = "# Plan\n\n## Task sections\n\n### T87 (make-only refused a guard file's name)\n\nThe scratch tree is no guard file.\n\n### T87 Approach (checklist part A)\n\n1. **The goal.** The lane.\n\n### T90 (another)\n\nElse.\n";

fn feature() -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = root.join("specs/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("plan.md", PLAN),
        (
            "spec.md",
            "# Spec\n\n## Requirements\n\n- **FR-001 One.** x\n",
        ),
        ("request.md", "> the GM's words\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    (root, dir)
}

fn earlier(prompt: &str) -> String {
    let manifest = prompt
        .split_whitespace()
        .find(|w| w.ends_with("MANIFEST.md"))
        .unwrap();
    std::fs::read_to_string(Path::new(manifest).with_file_name("earlier.md")).unwrap()
}

fn row(verdict: &str, decisions: &Value) -> Value {
    json!({"reviewed": "2026-11-22", "verdict": verdict, "decisions": decisions, "blocks": ["### T87 (make-only refused a guard file's name)", "### T87 Approach (checklist part A)"]})
}

/// T87 on 2026-11-21: rounds CLEAR, BLOCKED, CLEAR, CLEAR after the arbiter's accept of its stub, its section never committed - each
/// round's bundle said "every block here is new". The fifth names the four before, the narrowing that blocked, and no stub round.
#[test]
fn t87_s_fifth_round_names_the_four_before() {
    let (_root, dir) = feature();
    let out = scratch("rounds-out");
    let stub = format!("### T87 {}", l7r_shared::plan_text::STUB_TITLE);
    let within = json!([{"id": "T87-scratch", "class": "within", "summary": "s"}]);
    let blocked = json!([{"id": "D6 worktree", "class": "narrowing", "ruling": "NOT LEGITIMATE", "summary": "a worktree is held"}]);
    let review = json!({
        "block_reviews": [
            {"reviewed": "2026-11-21", "verdict": "CLEAR", "declared": "round-arbiter", "blocks": [stub]},
            row("CLEAR", &within), row("BLOCKED", &blocked), row("CLEAR", &within), row("CLEAR", &within),
            {"verdict": "BLOCKED", "blocks": ["### T90 (another)"]},
        ],
        "tasks": {"T87": {"section_sha256": "0".repeat(64), "verdict": "CLEAR"}},
    });
    std::fs::write(dir.join("plan-review.json"), review.to_string()).unwrap();
    let text = earlier(&task_prompt(&dir, &out, "T87").unwrap());
    assert!(!text.contains("every block here is new"), "{text}");
    let fourth = text.contains("- round 4, 2026-11-22, CLEAR: 1 decision(s), every one within");
    assert!(fourth, "{text}");
    let why = "- round 2, 2026-11-22, BLOCKED: 1 decision(s)\n  - D6 worktree (NOT LEGITIMATE): a worktree is held";
    assert!(text.contains(why), "{text}");
    let past = text.contains("round 5") || text.contains("round arbiter's accept");
    assert!(!past, "{text}");
    // a block review of T87's and T90's blocks names each task's rounds; one naming no reviewed task's is left as it was
    let keys = vec![
        "### T87 (make-only refused a guard file's name)".to_owned(),
        "### T90 (another)".to_owned(),
    ];
    let text = earlier(&delta_prompt(&dir, &out, &keys).unwrap());
    let other = "### T90\n\n- round 1, undated, BLOCKED: 0 decision(s), every one within";
    let both = text.contains("### T87\n\n- round 1,") && text.contains(other);
    assert!(both, "{text}");
    std::fs::write(dir.join("plan-review.json"), "{}").unwrap();
    let text = earlier(&task_prompt(&dir, &out, "T87").unwrap());
    let untouched = !text.contains("The rounds before") && text.contains("every block here is new");
    assert!(untouched, "{text}");
}

/// A section judged and then rewritten before any commit: its verdict's record keeps its text, so the next round shows it.
#[test]
fn an_uncommitted_section_s_judged_text_is_shown_next_round() {
    let (_root, dir) = feature();
    let out = scratch("rounds-kept");
    let judged = PLAN.replace("The lane.", "The judged lane.");
    std::fs::write(dir.join("plan.md"), &judged).unwrap();
    let section = task_sections(&judged)["T87"].clone();
    let review = json!({"section_sha256": digest(section.as_bytes()), "decisions": [{"id": "a", "class": "within", "summary": "s"}]});
    record_task(&dir, "T87", &review, "spec-fidelity", Some("2026-11-22")).unwrap();
    std::fs::write(dir.join("plan.md"), PLAN.replace("The lane.", "The road.")).unwrap();
    let text = earlier(&task_prompt(&dir, &out, "T87").unwrap());
    let shown = text.contains("The judged lane.") && text.contains("verdict CLEAR");
    assert!(shown, "{text}");
    assert!(text.contains("- round 1, 2026-11-22, CLEAR"), "{text}");
}

/// A row naming a task by its `tasks` list alone, past the stub, given by the round arbiter (lane-74's fix-up r118).
#[test]
fn a_row_naming_the_task_by_its_tasks_list_is_a_round() {
    let accept = json!({"verdict": "CLEAR", "declared": "round-arbiter", "tasks": ["T86", "T87"]});
    assert!(super::names(&accept, "T87"));
    assert!(!super::names(&accept, "T88"));
    let review = json!({"block_reviews": [accept]});
    let rounds = super::of_task(&review, "T87");
    assert_eq!(
        rounds,
        "- round 1, undated, CLEAR (the round arbiter's accept): 0 decision(s), every one within\n"
    );
}
