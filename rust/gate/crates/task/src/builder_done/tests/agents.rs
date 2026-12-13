//! A NEW AGENT TYPE NEEDS A SESSION RESTART (483 T21): Claude Code loads `.claude/agents/` at a session's start, so the running
//! coordinating session cannot dispatch a type a hand-in adds - 483 T14's `process-format` went out as general-purpose reading its
//! definition (2026-12-12), and 483 T18's three history-quiz types meet the same case. The hand-in says so, with the fallback.

use super::*;

#[test]
fn a_hand_in_adding_an_agent_definition_says_it_needs_a_restart_and_prints_the_general_purpose_fallback(
) {
    let (_dir, root, _e, tree) = held("done-agents", "T01");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &tree,
        ".claude/agents/quiz-writer.md",
        "---\nname: quiz-writer\n---\n",
    );
    put(
        &tree,
        ".claude/agents/quiz-grader.md",
        "---\nname: quiz-grader\n---\n",
    );
    put(&tree, "scripts/a.py", "x = 3\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: two agent types"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    let f = super::super::found(&words(&["T01", "9001"]), &tree, "two agent types", "").unwrap();
    let said = f.kept(&sha, Some("staged"));
    assert_eq!(said.code, 0);
    assert!(said.stdout.contains("builder-done: NEW AGENT TYPE(S) quiz-grader, quiz-writer - the running session loaded its agent types at its start and cannot dispatch these by type until it restarts; until then dispatch each as general-purpose, its prompt opening \"Read .claude/agents/<name>.md and act as that agent.\" - name this in your report's FOR THE SESSION line (483 T21)\n"), "{}", said.stdout);
}

#[test]
fn a_hand_in_changing_but_adding_no_agent_definition_says_nothing_of_a_restart() {
    let (_dir, root, _e, tree) = held("done-agents-none", "T01");
    put(&tree, ".claude/agents/README.md", "x\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: a readme"]);
    let base = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", &base]);
    put(&tree, ".claude/agents/README.md", "y\n");
    put(&tree, "scripts/a.py", "x = 3\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: changed"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    let f = super::super::found(&words(&["T01", "9001"]), &tree, "changed", "").unwrap();
    let said = f.kept(&sha, Some("staged"));
    assert_eq!(said.code, 0);
    assert!(!said.stdout.contains("NEW AGENT TYPE"), "{}", said.stdout);
}
