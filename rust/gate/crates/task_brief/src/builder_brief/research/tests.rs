use super::{line, DEFERRED};
use l7r_gate_core::ci::fixtures::{put, scratch};

// Catches a drawing task's builder left to ask for the switch, or one told of research that is open, or a tooling task told at all.
// Asserts RESEARCH_WAITS_ON_SWITCH.open_is_silent.
#[test]
fn a_drawing_task_s_brief_says_that_research_is_deferred_and_no_other_does() {
    let dir = scratch("brief-research");
    let task = |tag: &str| vec![("T01".to_owned(), format!("- [ ] T01 [kind: {tag}] x"))];
    assert_eq!(line(&dir, &task("local/map")), "");
    put(
        &dir,
        ".settings/switches.toml",
        "[research]\nstate = \"deferred\"\nwhy = \"w\"\nwho = \"x\"\nutc = \"2026-12-25T00:00:00Z\"\n",
    );
    assert_eq!(line(&dir, &task("local/map")), DEFERRED);
    assert_eq!(line(&dir, &task("local/tooling")), "");
    let both = [task("local/tooling"), task("docs/map")].concat();
    assert_eq!(line(&dir, &both), DEFERRED);
}
