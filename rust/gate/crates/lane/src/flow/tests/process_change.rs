// A PROCESS CHANGE AT ITS HAND-IN: what its task's field `rule` has it leave behind.

use l7r_gate_core::ci::fixtures::put;

use super::standalone::{cleared, filed_beside, files, hand_in, CLOSED, LARGE, OPEN, OWN};
use super::{handed, World, STAGING, WORK};

// Would catch: a task that names a process rule handed in with the rule cited nowhere, no entry in its history and no look to come, or one
// that brings all three held.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_process_change_is_handed_in_with_its_citation_its_entry_and_its_looks() {
    let w = World::new("flow-process-change");
    let home = "docs/process/NEW_RULE";
    let was = filed_beside(
        &w,
        &[
            (
                &format!("{home}/CLAUDE.md"),
                "sum\n\n- `bites`: it bites.\n",
            ),
            (&format!("{home}/why.md"), "why\n"),
        ],
    );
    w.review_by_builder();
    let code = LARGE.repeat(60);
    put(&w.tree, WORK, &code);
    let named = "kind: mechanism/tooling\nrule: serves NEW_RULE.bites\n";
    put(
        &w.tree,
        OPEN,
        &OWN.replace("kind: mechanism/tooling\n", named),
    );
    cleared(&w, "S2");
    let said = hand_in(&w, "S2");
    assert_ne!(said.code, 0, "{}", said.stdout);
    let lacks = "S2 is a change to our process by its field `rule`, and its work lacks: an entry in docs/process/NEW_RULE/history.md naming S2; a line";
    assert!(said.stderr.contains(lacks), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    put(
        &w.tree,
        WORK,
        &format!("// {}: NEW_RULE.bites\n{code}", "PROCESS"),
    );
    put(&w.tree, &format!("{home}/history.md"), "## A bite (S2)\n");
    let looks = "{\"triggers\": [{\"kind\": \"looks\", \"task\": \"S2\"}]}\n";
    put(&w.tree, &format!("{home}/ident.json"), looks);
    cleared(&w, "S2");
    handed(&hand_in(&w, "S2"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}
