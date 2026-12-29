// `make lane-stop` met by a runner of promotion that has just taken its lock.

use super::{ask, World};

// STOPPED WHILE IT STARTS: promotion's lock is held and no pid written yet. `make lane-stop` leaves that runner alive, and both its own
// line and the closing line say that the lock is held, neither that there is no runner.
// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
#[test]
fn a_stop_of_a_promotion_runner_with_no_pid_yet_says_its_lock_is_held() {
    let w = World::new("flow-promotion-unnamed");
    let lock = karo_gate_lane_base::check_lock::lock_path(&w.common);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let runner = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let said = ask(&["stop", "--now", "--tier", "check"], &w.root).stdout;
    drop(runner);
    assert!(
        said.starts_with("lane: the correctness tier's lock is held, but"),
        "{said}"
    );
    assert!(
        said.contains(
            "\nlane-stop: the correctness tier's runner holds its lock with no pid written yet"
        ),
        "{said}"
    );
}
