// A MEASUREMENT THROUGH THE HAND-IN: a standalone task whose Measurement question list stands in the plan review's place, at review-tier
// `builder`.

use karo_gate_core::ci::fixtures::put;

use super::standalone::{filed, files, hand_in_as, CLOSED, LARGE, OPEN, OWN};
use super::{handed, World, STAGING};

// Would catch: a measurement held at its hand-in for a plan review, or for the filing checklist's items, though its Measurement list is
// answered; one let through with a question due after the work open; and one that changed code let through with no review. Its message says a find was filed and carries no `Completes:` line,
// which no hand-in is asked for: it is ticked all the same.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_measurement_is_handed_in_on_its_list_with_no_plan_review() {
    let w = World::new("flow-standalone-measured");
    let was = filed(&w);
    w.review_by_builder();
    let brief = serde_json::json!({"utc": "2026-12-24T18:01:00Z", "event": "brief", "tree": w.tree, "detail": "standalone S2", "kind": "measurement"});
    let log = w.common.join("builder-pool.log");
    let had = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{had}{brief}\n")).unwrap();
    let block = karo_gate_plan::plan::checklist::by_list().replace("{T}", "S2");
    let section = |left: &str| {
        format!("{OWN}\n### S2 (the flow's own task)\n\n- **Approach**: a count.\n{block}\n### S2 Questions: Measurement, quick count (docs/process/question-lists/measurements.md)\n\n1. **What will be decided from it?** (when: before)\n   - **Answer**: S3 reads it.\n10. **Is everything that was asked answered?** (when: after)\n   - **Answer**: {left}\n")
    };
    let done = || hand_in_as(&w, "S2: the flow's count, a find filed as S3");
    let record = "docs/process/NO_POLLING/measurements/2026-12-24/flow/results.md";
    put(&w.tree, record, &LARGE.repeat(10));
    put(&w.tree, OPEN, &section("<what>"));
    let said = done();
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "S2's questions are not all answered - Measurement: 10 not answered";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    put(&w.tree, OPEN, &section("Nothing left; the count is S2's."));
    put(&w.tree, "rust/count.rs", "fn count() {}\n");
    let said = done();
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "but rust/count.rs changed";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    std::fs::remove_file(w.tree.join("rust/count.rs")).unwrap();
    handed(&done());
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}
