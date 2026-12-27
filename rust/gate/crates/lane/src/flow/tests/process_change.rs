// A PROCESS CHANGE AT ITS HAND-IN: what its task's field `rule` has it leave behind.

use l7r_gate_core::ci::fixtures::put;

use super::standalone::{cleared, filed_beside, files, hand_in, CLOSED, LARGE, OPEN, OWN};
use super::{handed, World, STAGING, WORK};

// Would catch: a task that names a process rule handed in with the rule cited nowhere, no entry in its history and no look to come, or one
// that brings all three held; and a look whose figure the task's own answer calls ongoing damage taken with no mark on it.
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
    let own = OWN.replace("kind: mechanism/tooling\n", named);
    let one = |n: usize| format!("{n}. **q**\n   - **Answer**: The second: `x` stops work.\n");
    let six: String = (1..7).map(one).collect();
    let six = format!(
        "### S2 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n{six}"
    );
    let own = format!(
        "{own}\n### S2 (the flow's own task)\n\nWhy.\n\n{six}\n**Changed what was done**: none\n"
    );
    put(&w.tree, OPEN, &own);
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
    let looks = |figures: &str| {
        let text = format!("{{\"triggers\": [{{\"kind\": \"looks\", \"task\": \"S2\", \"figures\": {{{figures}}}}}]}}\n");
        put(&w.tree, &format!("{home}/ident.json"), &text);
        cleared(&w, "S2");
    };
    looks("");
    let said = hand_in(&w, "S2");
    let mark =
        "its work lacks: `\"ongoing\": true` in its trigger in docs/process/NEW_RULE/ident.json";
    assert!(said.stderr.contains(mark), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    looks("\"unbroken\": {\"ongoing\": true}");
    handed(&hand_in(&w, "S2"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}
