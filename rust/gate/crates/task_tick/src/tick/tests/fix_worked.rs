// An open tooling fix whose task is being worked holds the ruling's own task, the fix's and the feature's closing, and no other tick.
// Without the last part, a task of the ruling's feature that has no part in the fix waits for as long as the fix takes.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_text::builder_pool::{self, Tree};

use super::{checks, words, Section};
use crate::tests::{env_of, held_repo, root_of, REASON};

const RULING: &str = "ask:t92-baseline-row";

// Feature 9001 with the open tasks `tasks` and the ruling's fix open, and 9005's T21, whose line cites the ruling.
fn world(root: &Path, tasks: &str) {
    task_files(&root.join("specs/open/features/9001-x"), tasks);
    let open = serde_json::json!({"trigger": RULING, "fix": "open", "tooling_fix": "build it"});
    put(
        root,
        "specs/open/features/9001-x/arbiter.jsonl",
        &format!("{open}\n"),
    );
    task_files(
        &root.join("specs/open/features/9005-y"),
        &format!("- [ ] T21 the close-out's rule ({RULING})\n"),
    );
}

// The pool's one builder tree holding `tasks` of 9005.
fn held_by_a_builder(root: &Path, tasks: &[&str]) {
    let tree = Tree {
        tree: PathBuf::from("/nonexistent/b1"),
        feature: "9005".to_owned(),
        tasks: words(tasks),
        since: "2026-12-19T09:20:00Z".to_owned(),
    };
    builder_pool::write(&root.join(".git"), &[tree]).unwrap();
}

// The first pass's refusal of `task`.
fn refusal(root: &Path, task: &str) -> String {
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("KARO_GATE_TREE", &root.to_string_lossy()),
    ]);
    let d = root.join("specs/open/features/9001-x");
    checks(root, &d, "n", &words(&[task]), false, &env, Section::Owed).unwrap()[0]
        .refusal
        .clone()
}

// The first pass's refusal of `task` names the open fix.
fn held(root: &Path, task: &str) -> bool {
    refusal(root, task).contains("tooling fix is open")
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_a_builder_is_working_holds_the_ruling_s_task_and_no_other() {
    let dir = held_repo("fix-worked");
    let root = root_of(&dir);
    world(&root, "- [ ] T92 ruled on\n- [ ] T94 no part in it\n");
    // no one works the fix: every tick of the feature is held
    assert!(held(&root, "T92") && held(&root, "T94"));
    held_by_a_builder(&root, &["T21"]);
    assert!(held(&root, "T92"));
    assert!(!held(&root, "T94"));
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_being_worked_still_holds_the_feature_s_closing() {
    let dir = held_repo("fix-worked-close");
    let root = root_of(&dir);
    world(&root, "- [ ] T94 the last open task\n");
    held_by_a_builder(&root, &["T21"]);
    assert!(held(&root, "T94"));
}

// The fix's task is held by a builder, but its line words the trigger without its `ask:` form: the refusal says no task cites it and
// gives the citation, and with the citation added the tick passes. The ruling's own task, held either way, is told nothing of it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_no_open_task_cites_is_refused_with_the_citation_to_add() {
    let dir = held_repo("fix-uncited");
    let root = root_of(&dir);
    world(&root, "- [ ] T92 ruled on\n- [ ] T94 no part in it\n");
    held_by_a_builder(&root, &["T21"]);
    let line = |said: &str| {
        let text = format!("- [ ] T21 the close-out's rule {said}\n");
        task_files(&root.join("specs/open/features/9005-y"), &text);
    };
    line("(ask t92-baseline-row)");
    let why = refusal(&root, "T94");
    let citation = format!("({RULING})");
    let told = format!("no open task cites this ruling, so it holds every tick of the feature: add {citation} to the line");
    assert!(why.contains(&told), "{why}");
    let ruled = refusal(&root, "T92");
    assert!(held(&root, "T92") && !ruled.contains("cites"), "{ruled}");
    line(&citation);
    assert!(!held(&root, "T94"));
}
