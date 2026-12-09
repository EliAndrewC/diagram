//! 477 T248: a snapshot batch's change the round arbiter holds ends in a `stop` line marked open (`lane_log::OPEN_FIELD`, 477
//! T244) - it holds the change, not the batch, and the rest runs again. The segment read any `stop` as the batch's end and said
//! `validation queue empty` while the batch ran on.

use serde_json::json;

use super::{lines, local, segment, BATCH_AT};
use l7r_gate_core::ci::fixtures::repo;

#[test]
fn a_stop_marked_open_reads_the_batch_gating_again_and_a_plain_stop_ends_it() {
    let dir = repo("lane-segment-held");
    let root = dir.path();
    let formed =
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-7", "changes": ["a", "b"]});
    let red = json!({"event": "run", "batch": "lane-7", "n": 1, "code": 1});
    let stop = |open: bool| {
        let mut v = json!({"event": "stop", "batch": "lane-7", "why": "arbiter"});
        if open {
            v["open"] = json!(true);
        }
        v
    };
    lines(root, &[formed.clone(), red.clone(), stop(true)]);
    assert_eq!(
        segment(root),
        format!(
            "promotion queue empty · 2 validating since {} (gate run #2)\n",
            local(BATCH_AT)
        )
    );
    lines(root, &[formed, red, stop(false)]);
    assert!(segment(root).ends_with(" · validation queue empty\n"));
}
