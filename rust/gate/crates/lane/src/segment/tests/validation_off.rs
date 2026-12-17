// The status segment with the validation switch off (489 T08).

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use super::{lines, segment, AT, BATCH_AT};

// RED FIRST (489 T08): validation switched off reads `validation off`, a batch open parked, never `validating`; hand-ins waiting
// are counted beside it.
#[test]
fn validation_switched_off_reads_off_and_its_queue() {
    let dir = repo("lane-segment-validation-off");
    let batch =
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-569", "changes": ["aaaaaaa1"]});
    lines(dir.path(), &[batch]);
    put(
        dir.path(),
        l7r_shared::switches::FILE,
        &json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": AT}}).to_string(),
    );
    assert_eq!(
        segment(dir.path()),
        "promotion queue empty · validation off\n"
    );
    assert_eq!(super::super::switched_off(3), "validation off, 3 queued");
}
