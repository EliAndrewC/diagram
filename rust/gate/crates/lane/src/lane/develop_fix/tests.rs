// `make develop-fix`'s words and promotion's runner around it; the command's own rules are `lane_tier/src/develop_fix/tests.rs`, its
// whole walk the flow test's `develop_fix.rs`.

use karo_gate_core::ci::fixtures::put;
use karo_gate_lane_base::check_lock;

use super::pause;
use crate::asks::tests::repo;
use crate::lane::tests::{ask, fake};

#[test]
fn the_verb_with_no_words_says_its_usage_and_an_unreadable_knob_is_said() {
    let dir = repo("lane-develop-fix");
    let r = ask(&["develop-fix"], dir.path());
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("make develop-fix C="), "{}", r.stderr);
    karo_os::testkit::knobs::write(dir.path(), "not json\n");
    let r = ask(&["develop-fix"], dir.path());
    assert_eq!(r.code, 1, "{}", r.stderr);
    assert!(r.stderr.starts_with("develop-fix: "), "{}", r.stderr);
}

// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn a_mend_s_words_are_read_from_the_environment() {
    let dir = repo("lane-promotion-mend");
    let r = ask(&["promotion-mend"], dir.path());
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("make promotion-mend C="));
}

#[test]
fn promotion_s_runner_is_ended_at_once_and_whether_one_ran_is_told() {
    let dir = repo("lane-develop-fix-pause");
    let common = dir.path().join(".git");
    assert_eq!(pause(&common, 0.1), Ok(false));
    fake(&common, check_lock::LOCK);
    assert_eq!(pause(&common, 5.0), Ok(true));
    assert_eq!(check_lock::holder(&common), None);
}

// The lock held by a process that is no runner's group, so the stop's signals do not reach it.
#[test]
fn a_runner_that_does_not_stop_moves_nothing() {
    let dir = repo("lane-develop-fix-stuck");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(common.join(crate::log::DIR)).unwrap();
    let held = std::fs::File::create(check_lock::lock_path(&common)).unwrap();
    assert!(karo_os::tool::flock(&held, "-n"));
    let e = pause(&common, 0.1).unwrap_err();
    assert!(e.contains("did not stop"), "{e}");
}
