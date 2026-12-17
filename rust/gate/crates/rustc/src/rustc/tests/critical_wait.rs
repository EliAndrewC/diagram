// A BUILD ON THE CRITICAL PATH NEVER WAITS ON A PRE-WARM (477 T706; the GM 2026-12-17 ~06:0xZ: "more than half an hour to promote
// one single commit"): a critical build that finds its own slot and every counted wide slot held holds `critical-wait` beside the
// slots while it waits; a pre-warm starts nothing while it is held and yields the build it has in flight, killed, asked again once
// no critical build waits; and a waiter's line names each holder's class.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::critical::{all_held, criticals, world};
use super::phases::phases;
use super::prewarm::{builds, knobs, moved_tree, since, until_calls};
use super::prewarm_slow::{Slow, SLOW};
use super::slot::{quick, quiet};
use super::world_with;
use crate::checks::scratch;
use crate::rustc::prewarm::{run, STEP};
use crate::rustc::slot::{around, take, take_or, Slots};

// The file a waiting critical build holds (`slot/critical.rs`'s `WAIT`, named here as the shell's `build-slot.sh` names it).
const WAIT: &str = "critical-wait";

// Is `file` held by a waiter's exclusive lock at this instant? A shared look, as `ahead.rs` looks.
fn held(file: &Path) -> bool {
    file.exists()
        && !Command::new("flock")
            .args(["-s", "-n"])
            .arg(file)
            .arg("true")
            .status()
            .is_ok_and(|s| s.success())
}

// Whether `held(file)` came to read `want` within 20 s (a bound no load reaches) - said, never asserted here, so a red test first
// lets go what its waiter waits on and the scope's join never sits out the waiter's ceiling (the old code's red held 15 minutes).
// A mark just let go can read held a moment: a child another test's thread forks keeps a copy of its open file until its exec.
fn came(file: &Path, want: bool) -> bool {
    let began = Instant::now();
    while held(file) != want {
        if began.elapsed().as_secs() >= 20 {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

#[test]
fn a_critical_build_that_waits_holds_the_wait_mark_until_it_holds_a_slot() {
    let (root, _) = super::alone::fixture();
    let dir = scratch("critical-wait-take");
    let world = world(&root, &dir, 1);
    let mut others = all_held(&dir);
    let tier = take(&criticals(&dir, 1), "tier\n", &mut quiet).hold;
    assert!(tier.is_some());
    // not waiting yet: no mark
    assert!(!held(&dir.join(WAIT)));
    std::thread::scope(|s| {
        let going = s.spawn(|| {
            let mut env = BTreeMap::new();
            around(
                &world,
                &["test".to_owned(), "--no-run".to_owned()],
                &mut env,
            )
            .is_some()
        });
        // every slot it may take held: it waits, holding the mark (the old code held none)
        let waited = came(&dir.join(WAIT), true);
        others.remove(0);
        assert!(going.join().unwrap());
        assert!(waited, "the waiting critical build held no critical-wait");
    });
    // a slot held: the mark let go
    assert!(came(&dir.join(WAIT), false));
}

#[test]
fn a_pre_warm_starts_nothing_while_a_critical_build_waits() {
    let (root, from) = moved_tree("b");
    let mut world = world_with(&root, "exit 0");
    let dir = scratch("critical-wait-prewarm");
    world.slots = Slots::at(dir.to_path_buf(), 2);
    let waiter = l7r_shared::tool::flock_within(&dir.join(WAIT), 5.0).unwrap();
    assert!(waiter.is_some());
    let done = run(&world, &since(&from), &knobs(300));
    // both wide slots free, yet nothing built (the old code built `b`)
    assert!(builds(&world).is_empty(), "{:?}", builds(&world));
    assert!(
        done.stdout.contains("stopped at its ceiling"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_pre_warm_yields_its_build_in_flight_to_a_critical_build_that_waits_and_asks_it_again_after() {
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, SLOW);
    let dir = scratch("critical-wait-yield");
    world.slots = Slots::at(dir.to_path_buf(), 2);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        until_calls(&world, 1);
        // a critical build starts waiting while `a`'s build is in flight: the build is killed at once (the old code ran it on)
        let waiter = l7r_shared::tool::flock_within(&dir.join(WAIT), 5.0).unwrap();
        let began = Instant::now();
        while !phases(&root).iter().any(|l| l["step"] == STEP) {
            assert!(
                began.elapsed().as_secs() < 20,
                "the build in flight was never yielded"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(slow);
        drop(waiter);
        going.join().unwrap()
    });
    let said = done.stdout;
    assert!(
        said.contains("prewarm: rust/a - its test build yielded to a build on the critical path waiting for a slot (477 T706): killed after "),
        "{said}"
    );
    // the waiter gone, the yielded build asked again, then `b`'s
    let all = builds(&world);
    assert!(all.len() >= 3, "{all:?}");
    assert!(
        all[0].contains("rust/a/") && all[1].contains("rust/a/"),
        "{all:?}"
    );
    let codes: Vec<i64> = phases(&root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(|l| l["code"].as_i64().unwrap())
        .collect();
    assert_eq!(codes[..2], [137, 0], "{codes:?}");
}

#[test]
fn a_waiters_line_names_each_holder_and_its_class() {
    let dir = scratch("critical-wait-class");
    let wide = quick(&dir, 3);
    let mut held = Vec::new();
    for who in [
        "b3 (pid 999991, pre-warm): cargo test --no-run",
        "b3 (pid 999992): cargo build --profile tool -p l7r_gate",
        "check (pid 999993, make check-tier): cargo test --no-run",
    ] {
        held.push(take(&wide, &format!("{who}\n"), &mut quiet).hold.unwrap());
    }
    let slots = Slots {
        ceiling: Duration::ZERO,
        ..quick(&dir, 3)
    };
    let mut said = Vec::new();
    let _ = take_or(&slots, None, "me\n", &mut |l| said.push(l.to_owned()));
    assert_eq!(
        said,
        ["rust-checks: waited 0 s on a build slot, the ceiling (L7R_BUILD_SLOT_CEILING seconds) - this cargo call runs without one; held by: [pre-warm] b3 (pid 999991, pre-warm): cargo test --no-run; [tool build] b3 (pid 999992): cargo build --profile tool -p l7r_gate; [check] check (pid 999993, make check-tier): cargo test --no-run\n"]
    );
}
