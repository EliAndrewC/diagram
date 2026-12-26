// The tier's runner over a real repository: its sweep threads ask git themselves, and an answer given to a test's thread does not
// reach them.

use super::*;

// [`world`] on a real repository, for a test whose threads beside the loop ask git themselves.
fn real_world(tag: &str) -> World {
    let dir = TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    made(Err(dir), root, true)
}

// Catches the pool left with no one to start its builders once `staging` has been quiet for an hour.
#[test]
fn the_check_runner_does_not_idle_out_while_it_dispatches() {
    use l7r_lane::{tiers::set, tiers::By, tiers::RUN_DISPATCH};
    use l7r_lane_facts::knobs::HAND_IN_BASE;
    let w = real_world("check-runner-dispatches");
    let by = By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    set(&w.root, HAND_IN_BASE, "staged", by).unwrap();
    set(&w.root, RUN_DISPATCH, "runner", by).unwrap();
    let env = |k: &str| match k {
        "LANE_IDLE_S" => Some("10".to_owned()),
        "LANE_POLL_S" => Some("5".to_owned()),
        _ => None,
    };
    let slept = Cell::new(0.0);
    let said = work_on(&w, &env, &|gone| {
        slept.set(gone);
        if (gone - 20.0).abs() < 1e-9 {
            // the knob turned: no builder is its to start, so it idles out
            set(&w.root, RUN_DISPATCH, "session", by).unwrap();
        }
    });
    assert!(slept.get() >= 20.0, "{}", slept.get());
    assert!(said.stdout.contains("stopped (idle)"), "{}", said.stdout);
}
