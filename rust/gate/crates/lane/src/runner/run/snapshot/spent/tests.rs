//! [`waits`]'s own reading of the lane's log: a snapshot batch formed since the last spent end holds nothing (468 T157, step 4).

use super::{waits, EVENT};
use crate::runner::run::snapshot::MODE;
use serde_json::json;
use std::path::Path;

#[test]
fn a_snapshot_batch_formed_since_the_spent_end_holds_the_next_snapshot_no_longer() {
    let nowhere = Path::new("/nonexistent");
    let spent = json!({"event": EVENT, "batch": "lane-1", "repair": "r2"});
    // no spent end on the log: nothing held
    assert!(!waits(nowhere, nowhere, &[], "d1"));
    // a snapshot batch after it: the end is answered, its repair never read
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(nowhere, nowhere, &[spent, formed], "d1"));
}

/// 477 T29: a kept carry the end filed as a repair of its own is named as that repair's, never picked a second time; one not filed
/// is taken first, as before.
#[test]
fn a_filed_carry_is_named_never_taken_twice() {
    let kept = "refs/l7r/fixup-ended/lane-1";
    assert_eq!(
        super::carry_unit(kept, "abc", Some("r2")),
        "carry refs/l7r/fixup-ended/lane-1: filed apart as repair r2, whose hand-in carries it"
    );
    assert_eq!(
        super::carry_unit(kept, "abc", None),
        "carry refs/l7r/fixup-ended/lane-1: take it first, git cherry-pick -n abc"
    );
}
