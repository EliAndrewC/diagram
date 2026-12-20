// CASE: ONE RUNNER STOPPED, THE OTHER'S WORK GOES ON (497 T86): validation's runner is stopped while a promotion checks its snapshot,
// and `develop` still moves to the hand-in. On 2026-12-20 the one command ended both, and check-3369 was thrown away 23 minutes in.

use super::{handed, World, DEVELOP, STAGING};
use crate::lane::tests::{ask, fake};

#[test]
fn validation_s_runner_is_stopped_while_a_promotion_runs_and_the_promotion_moves_develop() {
    let w = World::new("flow-stop-one");
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    // a stand-in for each runner's process; the promotion itself runs here
    fake(&w.common, crate::locks::LOCK);
    fake(&w.common, l7r_gate_lane_base::check_lock::LOCK);
    let moved = w.promote_during(&|| {
        // with none named, nothing stops and the check in flight is named
        let asked = ask(&["stop", "--now"], &w.root);
        assert_eq!(asked.code, 2);
        let words = &asked.stderr;
        assert!(words.contains("TIER=check, promotion: check-"), "{words}");
        assert!(
            words.contains(" (checking), 0 min in: thrown away"),
            "{words}"
        );
        assert!(crate::locks::held(&w.common));
        let said = ask(&["stop", "--now", "--tier", "lane"], &w.root);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(!crate::locks::held(&w.common));
        assert!(l7r_gate_lane_base::check_lock::holder(&w.common).is_some());
    });
    let _ = ask(&["stop", "--now", "--tier", "check"], &w.root);
    assert!(moved);
    let develop = w.tip(DEVELOP);
    l7r_gate_core::ci::fixtures::git(
        &w.root,
        &["merge-base", "--is-ancestor", &hand_in, &develop],
    );
}
