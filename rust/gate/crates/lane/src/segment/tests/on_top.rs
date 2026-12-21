// 477 T587: an eject whose stacked revert would reach past its change's own files reverts nothing and files a fix on top (its
// entry `why` `on-top`); its `eject` line ejects nothing, as a revert that cannot be made's, and a stuck promotion names the cause.

use serde_json::json;

use super::stuck::{reads5, red5, repairs, tier5};
use super::{lines, segment};
use l7r_gate_core::ci::fixtures::repo;

#[test]
fn a_revert_too_wide_reads_as_its_own_stuck_cause() {
    let dir = repo("lane-segment-on-top");
    let root = dir.path();
    repairs(root, &[("r5", "on-top")]);
    lines(
        root,
        &red5(&[
            json!({"event": "eject", "batch": "check-5", "change": "p", "repair": "r5", "why": "revert"}),
            tier5(
                "owed",
                &json!({"why": "check-red", "change": "p", "repair": "r5"}),
            ),
        ]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - revert too wide, fix on top: r5 queued")));
}
