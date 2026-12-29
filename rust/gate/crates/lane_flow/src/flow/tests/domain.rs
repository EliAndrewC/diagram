// THE CHECKLIST OF A TASK'S DOMAIN AT ITS HAND-IN: the tooling's or the map's, and none by default.

use karo_gate_core::ci::fixtures::put;

use super::standalone::{cleared, filed_beside, files, hand_in, CLOSED, LARGE, OPEN, OWN};
use super::{handed, World, STAGING, WORK};

// Would catch: a task that names no domain handed in under the map checklist by default, and a tooling task held at its hand-in for the block on
// a process change, which `make decide` asks.
// Asserts TASK_APPROACH_ANSWERED.no_domain_refused.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn a_task_of_no_domain_is_not_handed_in_and_a_tooling_task_is_by_its_own_checklist() {
    let w = World::new("flow-standalone-domain");
    let list = |items: &str| format!("# The questions of a task\n\n## A. At task start\n\n{items}");
    let was = filed_beside(
        &w,
        &[
            (
                "docs/process/approach-checklist.md",
                &list("1. one\n2. two\n"),
            ),
            ("docs/process/tooling-checklist.md", &list("1. one\n")),
        ],
    );
    w.review_by_builder();
    put(&w.tree, WORK, &LARGE.repeat(60));
    let block = "### S2 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **Which rule?**\n   - **Answer**: <what>\n";
    let section =
        format!("{OWN}\n### S2 Approach (checklist part A)\n\n1. **one** answered\n\n{block}");
    put(
        &w.tree,
        OPEN,
        &section.replace("kind: mechanism/tooling\n", ""),
    );
    cleared(&w, "S2");
    let said = hand_in(&w, "S2");
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(
        said.stderr.contains("S2 names no domain"),
        "{}",
        said.stderr
    );
    assert_eq!(w.tip(STAGING), was);
    put(&w.tree, OPEN, &section);
    cleared(&w, "S2");
    handed(&hand_in(&w, "S2"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}
