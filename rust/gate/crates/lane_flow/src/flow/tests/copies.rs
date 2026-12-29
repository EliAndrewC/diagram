// A PAGE THAT AN AGENT FILE REPEATS, THROUGH THE FLOW: a page of guidelines reaches `staging` with its copies as they were, T01's hand-in
// lands on it, and the promotion takes both with the copies written again (S1777), as the project's program gives their text (F532.T96).

use karo_gate_core::ci::fixtures::put;

use super::{handed, listed, World, DEVELOP, STAGING};

const PAGE: &str = "docs/page.md";
const COPY: &str = ".claude/agents/a.md";

// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_page_s_copies_are_written_by_the_promotion_and_the_hand_in_lands_with_them() {
    let w = World::new("flow-copies");
    let answer =
        format!("echo '{{\"changed\": [\"{PAGE}\"], \"files\": {{\"{COPY}\": \"rule two\"}}}}'\n");
    listed(&w, ("landing", "agent-copies"), "echo '{}'\n");
    w.file_tasks(&|tree| {
        put(tree, COPY, "rule one");
        put(tree, PAGE, "rule one");
    });
    assert!(w.promote());
    w.file_tasks(&|tree| put(tree, PAGE, "rule two"));
    let script = w.root.parent().unwrap().join("agent-copies.sh");
    std::fs::write(script, answer).unwrap();
    handed(&w.hand_in());
    // the test that compares the two, as the tier's check
    let differ = |tree: &std::path::Path| {
        let at = |path: &str| std::fs::read_to_string(tree.join(path)).unwrap();
        at(PAGE) != at(COPY)
    };
    assert!(w.promote_by(&|tree, _| i32::from(differ(tree))));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(w.ticked_at(DEVELOP, "T01"));
}
