use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use super::{briefed, DEFERRED};
use crate::tests::{held_repo, root_of};

// Catches a drawing task's builder left to ask for the switch, or one told of research that is open, or a tooling task told at all.
// Asserts RESEARCH_WAITS_ON_SWITCH.open_is_silent.
#[test]
fn a_drawing_task_s_brief_says_that_research_is_deferred_and_no_other_does() {
    let dir = held_repo("brief-research");
    let root = root_of(&dir);
    let line = |tags: &[&str]| {
        let tasks = tags
            .iter()
            .map(|tag| json!({"id": "T01", "text": format!("- [ ] T01 [kind: {tag}] x")}));
        let input = json!({"feature": "9001-x", "tasks": tasks.collect::<Vec<_>>()});
        let said = briefed(&root, &mut input.to_string().as_bytes());
        assert_eq!(said.code, 0, "{}", said.stderr);
        said.stdout
    };
    assert_eq!(line(&["local/map"]), "");
    put(
        &root,
        ".settings/switches.toml",
        "[research]\nstate = \"deferred\"\nwhy = \"w\"\nwho = \"x\"\nutc = \"2026-12-25T00:00:00Z\"\n",
    );
    assert_eq!(line(&["local/map"]), DEFERRED);
    assert_eq!(line(&["local/tooling"]), "");
    assert_eq!(line(&["local/tooling", "docs/map"]), DEFERRED);
}
