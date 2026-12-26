// Check 13: an open GM review box in a feature with no row that waits on him.

use super::*;
use l7r_gate_core::ci::fixtures::task_files;

// Catches his box written with a feature's first plan and no row behind it, which then stands for nothing and is taken for work: it is named,
// and with a row that waits, or ticked, it is not.
// Asserts GM_REVIEW_AFTER_LANDING.box_follows_rows.
#[test]
fn check_13_a_gm_box_with_no_row_that_waits() {
    let gm = "- [ ] T01 a\n- [ ] GM review (make gm-reviewed F=999)\n";
    let (_dir, dir) = feature("# A\n", Some(gm), None);
    let named = || {
        let found = lint(&dir, &dir.join("../.."));
        found
            .iter()
            .filter(|f| f.contains("an open GM review box"))
            .count()
    };
    assert_eq!(named(), 1);
    std::fs::write(
        dir.join("gm-review.jsonl"),
        "{\"finding\": \"f\", \"reviewed\": \"x\"}\n",
    )
    .unwrap();
    assert_eq!(named(), 1);
    std::fs::write(dir.join("gm-review.jsonl"), "{\"finding\": \"f\"}\n").unwrap();
    assert_eq!(named(), 0);
    std::fs::remove_file(dir.join("gm-review.jsonl")).unwrap();
    task_files(&dir, gm.replace("[ ] GM", "[x] GM"));
    assert_eq!(named(), 0);
}
