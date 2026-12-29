// `DEVELOP` MOVED BY HAND OVER A RED SNAPSHOT, ITS MEND FURTHER ON `staging`, A `[blocking]` HAND-IN BETWEEN: the red's tests are run on
// the tip before anything else, and the next snapshot is the whole of `staging`, green. Cut at the hand-in it would be red in the same
// tests again and charge a change that brought nothing (check-3925, 2026-12-25).

use karo_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::promotion::{added, onto_staging};
use super::repair::{notes_red, MENDED};
use super::{World, DEVELOP, STAGING};

// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
#[test]
fn promotion_is_not_cut_short_of_the_mend_of_a_red_develop_was_moved_over_by_hand() {
    let w = World::new("flow-promotion-hand-moved");
    let d = w.tip(DEVELOP);
    let red = onto_staging(&w, &["notes/one.txt"], "a change red until the mend");
    // the snapshot's run, its search stopped before it began
    let tree = crate::snapshot::tree(&w.common, &red).unwrap();
    let log = crate::log::path(&w.common);
    let attempt = log.with_file_name("check-1.log");
    put(&w.common, "karo-lane/check-1.log", "ran rust-test\n");
    let utc = karo_gate_core::record::repo::utc_now();
    let cut = json!({"utc": utc, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": red, "develop": d, "changes": [red]});
    added(&log, &cut);
    let code = notes_red(&w, &tree, "rust-test");
    let ran = json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "run", "tier": "check", "id": "check-1", "snapshot": red,
        "code": code, "red": ["rust-test"], "attempt": attempt.to_string_lossy()});
    added(&log, &ran);
    git(&w.root, &["update-ref", DEVELOP, &red]);

    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let spec = "specs/open/features/901-b";
    karo_gate_core::ci::fixtures::tasks(&lane, spec, &["T09 a later one"]);
    karo_gate_core::ci::fixtures::tasks_done(&lane, spec, &["T01 [blocking] the lane is broken"]);
    let blocking = onto_staging(&w, &[], "901 T01: the blocking work");
    let done = json!({"utc": utc, "event": "done", "tree": "t", "detail": "901 T01", "commit": blocking, "handed_in": true,
        "base": "staged"});
    added(&w.common.join(karo_text::names::POOL_LOG), &done);
    let mend = onto_staging(&w, &[MENDED], "the red's tests mended");

    assert!(w.promote_by(&|tree, target| notes_red(&w, tree, target)));
    let log = crate::log::read(&w.common).to_vec();
    let last = log.iter().rfind(|l| l["event"] == "snapshot").unwrap();
    assert_eq!(last["snapshot"], mend.as_str(), "{last}");
    assert!(last["first"].is_null(), "{last}");
    assert_eq!(w.tip(DEVELOP), mend);
}
