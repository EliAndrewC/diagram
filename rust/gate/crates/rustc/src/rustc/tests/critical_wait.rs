// A BUILD ON THE CRITICAL PATH WAITS IN THE OPEN: a critical build that finds its own slot and every counted wide slot held holds
// `critical-wait` beside the slots while it waits; and a waiter's line names each holder's class.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::critical::{all_held, criticals, world};
use super::slot::{quick, quiet};
use crate::checks::scratch;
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
// lets go what its waiter waits on and the scope's join never sits out the waiter's 15-minute ceiling. A mark just let go can read
// held a moment: a child another test's thread forks keeps a copy of its open file until its exec.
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
        // every slot it may take held: it waits, holding the mark
        let waited = came(&dir.join(WAIT), true);
        others.remove(0);
        assert!(going.join().unwrap());
        assert!(waited, "the waiting critical build held no critical-wait");
    });
    // a slot held: the mark let go
    assert!(came(&dir.join(WAIT), false));
}

#[test]
fn a_waiters_line_names_each_holder_and_its_class() {
    let dir = scratch("critical-wait-class");
    let wide = quick(&dir, 2);
    let mut held = Vec::new();
    for who in [
        "b3 (pid 999992): cargo build --profile tool -p l7r_gate",
        "check (pid 999993, make check-tier): cargo test --no-run",
    ] {
        held.push(take(&wide, &format!("{who}\n"), &mut quiet).hold.unwrap());
    }
    let slots = Slots {
        ceiling: Duration::ZERO,
        ..quick(&dir, 2)
    };
    let mut said = Vec::new();
    let _ = take_or(&slots, None, "me\n", &mut |l| said.push(l.to_owned()));
    assert_eq!(
        said,
        ["rust-checks: waited 0 s on a build slot, the ceiling (L7R_BUILD_SLOT_CEILING seconds) - this cargo call runs without one; held by: [tool build] b3 (pid 999992): cargo build --profile tool -p l7r_gate; [check] check (pid 999993, make check-tier): cargo test --no-run\n"]
    );
}
