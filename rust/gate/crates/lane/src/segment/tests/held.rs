// A `stop` line marked open (`karo_lane_facts::runner::OPEN_FIELD`) holds one change for the round arbiter and not the batch, whose rest runs
// again. Read as the batch's end, it would make the line say `validation queue empty` while the batch ran on.

use crate::asks::tests::repo;
use serde_json::json;

use super::{lines, local, segment, BATCH_AT};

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
    // a plain stop the batch goes on from, the held change's revert written after it
    let revert = json!({"event": "revert", "batch": "lane-7", "change": "b"});
    lines(root, &[formed.clone(), red.clone(), stop(false), revert]);
    let said = segment(root);
    assert!(
        said.contains(" validating since ") && said.ends_with(" (gate run #2)\n"),
        "{said}"
    );
    lines(root, &[formed, red, stop(false)]);
    assert!(segment(root).ends_with(" · validation queue empty\n"));
}
