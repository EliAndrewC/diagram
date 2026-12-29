// Whether the runner that starts the builders lives is asked of its own locks.

// Catches the session offered work the runner takes, or told that the runner takes what no runner will: the lock asked is that of the
// runner which starts the builders, or its supervisor's.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_that_starts_the_builders_is_promotion_s() {
    let dir = karo_os::tempdir::TempDir::new("lane-dispatcher");
    let common = dir.join("c/.git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let locks = [
        karo_lane_facts::runner::RUNNER_LOCK,
        crate::lane_wake::SUPERVISE_LOCK,
        crate::lane_wake::CHECK_LOCK,
        crate::lane_wake::SUPERVISE_CHECK_LOCK,
    ];
    let asked = locks.map(|name| {
        let held = karo_os::tool::flock_within(&lane.join(name), 1.0).unwrap();
        let held = held.unwrap();
        let lives = super::dispatcher_lives(&common);
        assert!(karo_os::tool::flock(&held, "-u"));
        lives
    });
    assert_eq!(asked, [false, false, true, true]);
    assert!(!super::dispatcher_lives(&common));
}
