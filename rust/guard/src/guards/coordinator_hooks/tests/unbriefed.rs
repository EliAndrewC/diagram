// A subagent dispatched with no BUILDER-BRIEF line (470 T13), moved out of `tests.rs` at the 1,000-line bar by 485 T143.

use std::path::Path;

use serde_json::json;

use super::{ask, common, event, put, refused, world};
use crate::guards::coordinator_hooks::{judge, PERMIT_FILE};
use crate::protocol::Answer;
use crate::shared::session::Session;

// A subagent's Edit of `file` in `clone`, its type `kind`, dispatched with `brief` (its own transcript's first row; none written
// where `brief` is None).
fn sub_edit(clone: &Path, file: &str, kind: &str, brief: Option<&str>, at: f64) -> Vec<Answer> {
    let session = clone.parent().unwrap().join("sess.jsonl");
    let agent = "a5dd43c87068bca07";
    if let Some(text) = brief {
        let row = json!({"type": "user", "message": {"role": "user", "content": text}});
        put(
            &clone
                .parent()
                .unwrap()
                .join(format!("sess/subagents/agent-{agent}.jsonl")),
            &format!("{row}\n"),
        );
    }
    let input = json!({"file_path": clone.join(file), "old_string": "x", "new_string": "y"});
    let mut e = event("Edit", &input, clone);
    e.input["agent_id"] = json!(agent);
    e.input["agent_type"] = json!(kind);
    e.input["transcript_path"] = json!(session);
    ask(&e, clone, at)
}

// 470 T13 (451 T484): an ad-hoc subagent dispatched with no BUILDER-BRIEF line - a builder briefed by hand, with no STOP POINT
// line and no pool tree named, which builder-brief-hooks cannot see - is refused its first Edit or Write of a held file of the
// coordinator's tree; a briefed builder, a defined agent, a dispatch that escaped builder-brief, the clone's permit, a kept file
// and a subagent whose brief cannot be read pass.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits.
#[test]
fn an_unbriefed_subagents_edit_of_the_coordinators_tree_is_refused() {
    let (_dir, clone) = world("unbriefed");
    let hand = "Fix the barracks Guesses tab in /c. Run make quick, then commit.";
    let got = sub_edit(
        &clone,
        "rust/guard/src/lib.rs",
        "general-purpose",
        Some(hand),
        0.0,
    );
    assert!(refused(
        &got,
        "BLOCKED: rust/guard/src/lib.rs - this subagent was dispatched with no BUILDER-BRIEF line"
    ));
    assert!(refused(
        &got,
        "make builder-brief T=<task> F=<feature> KIND=fix"
    ));
    assert!(refused(
        &sub_edit(&clone, "docs/x.md", "", Some(hand), 0.0),
        "BLOCKED: docs/x.md"
    ));
    // kept files, scratch and a pool tree's files are no rule's
    assert!(sub_edit(&clone, "specs/461-lane/tasks.md", "", Some(hand), 0.0).is_empty());
    let report = common(&clone).join("l7r-reports/461-T1.md");
    assert!(sub_edit(&clone, &report.to_string_lossy(), "", Some(hand), 0.0).is_empty());
    // a briefed builder, a defined agent, an escaped dispatch, the permit, an unreadable brief
    let marked = "BUILDER-BRIEF 461 T1 KIND=fix JOBS=1 TREE=/x/.worktrees/b1\nbuild it";
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(marked), 0.0).is_empty());
    put(&clone.join(".claude/agents/spec-amend.md"), "x\n");
    // 470 T103: the builder's own defined agent, unbriefed, is held as an ad-hoc one is
    put(&clone.join(".claude/agents/builder.md"), "x\n");
    assert!(refused(
        &sub_edit(&clone, "rust/guard/src/lib.rs", "builder", Some(hand), 0.0),
        "BLOCKED: rust/guard/src/lib.rs"
    ));
    assert!(sub_edit(
        &clone,
        "rust/guard/src/lib.rs",
        "spec-amend",
        Some(hand),
        0.0
    )
    .is_empty());
    let escaped = format!("{hand}\nBUILDER_BRIEF_OK: a docs sweep, no task");
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(&escaped), 0.0).is_empty());
    let bare = format!("{hand}\nBUILDER_BRIEF_OK: x");
    assert!(refused(
        &sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(&bare), 0.0),
        "BLOCKED"
    ));
    put(
        &common(&clone).join(PERMIT_FILE),
        &json!({"at": 500.0, "reason": "a typo fixed"}).to_string(),
    );
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(hand), 600.0).is_empty());
    std::fs::remove_file(common(&clone).join(PERMIT_FILE)).unwrap();
    std::fs::remove_dir_all(clone.parent().unwrap().join("sess")).unwrap();
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", None, 0.0).is_empty());
    // a subagent's shell write is not read (only the Edit and Write tools)
    std::fs::create_dir_all(clone.parent().unwrap().join("sess/subagents")).unwrap();
    let _ = sub_edit(&clone, "x", "", Some(hand), 0.0);
    let mut sh = event(
        "Bash",
        &json!({"command": "echo y > rust/guard/src/lib.rs"}),
        &clone,
    );
    sh.input["agent_id"] = json!("a5dd43c87068bca07");
    sh.input["transcript_path"] = json!(clone.parent().unwrap().join("sess.jsonl"));
    assert!(ask(&sh, &clone, 0.0).is_empty());
}

// 470 T13: an unbriefed subagent's edit passes where the session has no clone, and where the clone has no builder pool to brief one.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits.
#[test]
fn an_unbriefed_subagent_passes_with_no_clone_and_no_pool() {
    let (_dir, clone) = world("unbriefed-none");
    let hand = "Fix the barracks Guesses tab in /c. Run make quick, then commit.";
    let input = json!({"file_path": clone.join("rust/guard/src/lib.rs"), "old_string": "x", "new_string": "y"});
    let mut e = event("Edit", &input, &clone);
    e.input["agent_id"] = json!("a5dd43c87068bca07");
    crate::shared::log::quiet();
    assert!(judge(&e, &Session::from_input(&e.input), None, 0.0).is_empty());
    std::fs::remove_file(common(&clone).join("builder-pool.json")).unwrap();
    assert!(sub_edit(&clone, "rust/guard/src/lib.rs", "", Some(hand), 0.0).is_empty());
}
