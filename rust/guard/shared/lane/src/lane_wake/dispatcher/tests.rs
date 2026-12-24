// Which runner starts the builders is asked of the hand-in base alone, and whether it lives of that runner's own locks.

// Catches the session offered work the runner takes, or told that the runner takes what no runner will: the lock asked is that of the
// runner which starts the builders at the clone's hand-in base, or its supervisor's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_that_starts_the_builders_is_promotion_s_at_staged_and_validation_s_elsewhere() {
    let dir = l7r_base::tempdir::TempDir::new("lane-dispatcher");
    let common = dir.join("c/.git");
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let by = crate::tiers::By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T00:00:00Z",
    };
    let locks = [
        l7r_lane_facts::runner::RUNNER_LOCK,
        crate::lane_wake::SUPERVISE_LOCK,
        crate::lane_wake::CHECK_LOCK,
        crate::lane_wake::SUPERVISE_CHECK_LOCK,
    ];
    let asked = |base: &str| {
        let clone = l7r_lane_facts::knobs::clone_of(&common);
        crate::tiers::set(&clone, l7r_lane_facts::knobs::HAND_IN_BASE, base, by).unwrap();
        locks.map(|name| {
            let held = l7r_base::tool::flock_within(&lane.join(name), 1.0).unwrap();
            let held = held.unwrap();
            let lives = super::dispatcher_lives(&common);
            assert!(l7r_base::tool::flock(&held, "-u"));
            lives
        })
    };
    assert_eq!(asked("staged"), [false, false, true, true]);
    assert_eq!(asked("origin"), [true, true, false, false]);
    assert!(!super::dispatcher_lives(&common));
}
