// The status segment with the validation switch off.

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use super::{lines, segment, AT, BATCH_AT};

// Validation switched off reads `validation off`, with an open batch parked and never `validating`; the hand-ins waiting are
// counted beside it, the parked batch's own among them.
#[test]
fn validation_switched_off_reads_off_and_its_queue() {
    let dir = repo("lane-segment-validation-off");
    let batch =
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-569", "changes": ["aaaaaaa1"]});
    lines(dir.path(), &[batch]);
    put(
        dir.path(),
        l7r_lane::switches::FILE,
        &json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": AT}}).to_string(),
    );
    assert_eq!(
        segment(dir.path()),
        "promotion queue empty · validation off, 1 queued\n"
    );
    let a = super::hand_in(dir.path(), "470 T1");
    for b in ["develop", "staging"] {
        l7r_gate_core::ci::fixtures::git(
            dir.path(),
            &["update-ref", &format!("refs/heads/{b}"), &a],
        );
    }
    let line = segment(dir.path());
    assert!(line.ends_with(" · validation off, 2 queued\n"), "{line}");
}
