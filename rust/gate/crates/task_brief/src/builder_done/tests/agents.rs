// A NEW AGENT TYPE NEEDS A SESSION RESTART (483 T21): Claude Code loads `.claude/agents/` at a session's start, so the running
// coordinating session cannot dispatch a type a hand-in adds - 483 T14's `process-format` went out as general-purpose reading its
// definition (2026-12-12), and 483 T18's three history-quiz types meet the same case. The hand-in says so, with the fallback.

use super::super::agents::{ask, notice};
use super::{world, SHA};

const NOTICE: &str = "builder-done: NEW AGENT TYPE(S) quiz-grader, quiz-writer - the running session loaded its agent types at its start and cannot dispatch these by type until it restarts; until then dispatch each as general-purpose, its prompt opening \"Read .claude/agents/<name>.md and act as that agent.\" - name this in your report's FOR THE SESSION line (483 T21)\n";

#[test]
fn a_hand_in_adding_an_agent_definition_says_it_needs_a_restart_and_prints_the_general_purpose_fallback(
) {
    let w = world("done-agents", "T01");
    let added = ".claude/agents/quiz-writer.md\n.claude/agents/quiz-grader.md\n";
    w.says.borrow_mut().added = added.to_owned();
    let f = w.found("T01", "two agent types").ok().unwrap();
    let said = f.kept(SHA, Some("staged"));
    assert_eq!(said.code, 0);
    assert!(said.stdout.ends_with(NOTICE), "{}", said.stdout);
}

// Git is asked for the files the commit ADDS under the agents' directory, so a definition changed is never among them; a file below
// it, or of another kind, is no definition.
#[test]
fn a_hand_in_changing_but_adding_no_agent_definition_says_nothing_of_a_restart() {
    assert!(ask(SHA).contains(&"--diff-filter=A"), "{:?}", ask(SHA));
    assert_eq!(ask(SHA)[7], ".claude/agents/");
    assert_eq!(notice(""), "");
    let none = ".claude/agents/old/quiz.md\n.claude/agents/quiz.txt\nscripts/a.py\n";
    assert_eq!(notice(none), "");
}
