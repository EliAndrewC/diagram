// The critical slot (`slot/critical.rs`): a build the lane's runners mark takes a slot of its own beside the counted wide
// ones, which no other build takes.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use super::alone::{fixture, since};
use super::slot::{quick, quiet};
use super::{world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::critical;
use crate::rustc::slot::{around, around_small, take, Hold, Slots, SMALL};
use karo_os::tempdir::Held;

fn args() -> Vec<String> {
    ["test", "--no-run"].map(str::to_owned).to_vec()
}

// The critical slots under `dir`, `count` of them, looked at every 10 ms.
pub(super) fn criticals(dir: &Path, count: usize) -> Slots {
    Slots {
        stem: "critical",
        knob: critical::COUNT,
        ..quick(dir, count)
    }
}

// A world of two wide slots, both held a run without one at once, a lane one wide and `critical` critical slots under `dir`.
pub(super) fn world(root: &Path, dir: &Path, critical: usize) -> Held<World> {
    world_with(root, "exit 0").map(|w| World {
        slots: Slots {
            ceiling: Duration::ZERO,
            ..quick(dir, 2)
        },
        small: Slots {
            stem: "small",
            knob: SMALL,
            ..quick(dir, 1)
        },
        critical: criticals(dir, critical),
        ..w
    })
}

// Both counted wide slots and the lane, held by others.
pub(super) fn all_held(dir: &Path) -> Vec<Option<Hold>> {
    let wide = quick(dir, 2);
    let lane = Slots {
        stem: "small",
        ..quick(dir, 1)
    };
    let held = vec![
        take(&wide, "one\n", &mut quiet).hold,
        take(&wide, "two\n", &mut quiet).hold,
        take(&lane, "lane\n", &mut quiet).hold,
    ];
    assert!(held.iter().all(Option::is_some));
    held
}

fn signed(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_default()
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_takes_its_own_slot_at_once_with_every_wide_slot_held() {
    let (root, a) = fixture();
    let dir = scratch("critical-free");
    let world = world(&root, &dir, 1);
    let _others = all_held(&dir);
    // it takes the critical slot at once: a build with no slot of its own would run without one
    let mut env = BTreeMap::new();
    let held = around(&world, &args(), &mut env);
    assert!(held.is_some());
    assert!(since(&root, 0).is_empty(), "{:?}", since(&root, 0));
    assert!(signed(&dir, "critical-0").ends_with("cargo test --no-run\n"));
    let marks = signed(&dir, "holds.jsonl");
    assert!(marks.contains("\"slot\":\"critical\""), "{marks}");
    // a build of one crate alone takes it too, ahead of the held lane
    drop(held);
    let mut env = BTreeMap::new();
    assert!(around_small(&world, &a, &args(), &mut env).is_some());
    assert!(signed(&dir, "critical-0").ends_with("cargo test --no-run\n"));
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_takes_a_free_wide_slot_where_its_own_is_held() {
    let (root, _) = fixture();
    let dir = scratch("critical-wide");
    let world = world(&root, &dir, 1);
    let other = take(&criticals(&dir, 1), "tier\n", &mut quiet).hold;
    assert!(other.is_some());
    let mut env = BTreeMap::new();
    let held = around(&world, &args(), &mut env);
    assert!(held.is_some());
    assert_eq!(signed(&dir, "critical-0"), "tier\n");
    assert!(signed(&dir, "slot-0").ends_with("cargo test --no-run\n"));
    // its mark says `wide`, the slot it took
    assert!(signed(&dir, "holds.jsonl").contains("\"slot\":\"wide\""));
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_build_not_marked_critical_never_takes_the_critical_slot() {
    let (root, _) = fixture();
    let dir = scratch("critical-unmarked");
    let world = world(&root, &dir, 0);
    let _others = all_held(&dir);
    let mut env = BTreeMap::new();
    // with every wide slot held it runs without one at the wide set's ceiling, the critical slot left free
    assert!(around(&world, &args(), &mut env).is_none());
    assert_eq!(signed(&dir, "critical-0"), "");
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn the_critical_slots_come_from_the_mark_and_their_knobs() {
    let home = scratch("critical-knobs");
    let marked = |k: &str| match k {
        critical::MARK => Some("1".to_owned()),
        _ => None,
    };
    let slots = Slots::critical(&marked, &home);
    assert_eq!((slots.count, slots.stem), (critical::DEFAULT, "critical"));
    // a run marked critical takes the reserved tokens too
    assert_eq!(slots.pool.as_ref().map(|p| p.from), Some(0));
    assert!(slots.room.is_none());
    // the knob's count; a blank mark, no mark or no wide slots is none
    let two = |k: &str| match k {
        critical::MARK => Some("1".to_owned()),
        critical::COUNT => Some("2".to_owned()),
        _ => None,
    };
    assert_eq!(Slots::critical(&two, &home).count, 2);
    let blank = |k: &str| (k == critical::MARK).then(|| " ".to_owned());
    assert_eq!(Slots::critical(&blank, &home).count, 0);
    assert_eq!(Slots::critical(&|_| None, &home).count, 0);
    let no_wide = |k: &str| match k {
        critical::MARK => Some("1".to_owned()),
        "KARO_BUILD_SLOTS" => Some("0".to_owned()),
        _ => None,
    };
    assert_eq!(Slots::critical(&no_wide, &home).count, 0);
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_wait_mark_another_holds_is_not_taken() {
    let dir = scratch("critical-mark-held");
    let slots = quick(&dir, 1);
    let first = critical::wait_mark(&slots, "first");
    assert!(first.is_some());
    assert!(critical::wait_mark(&slots, "second").is_none());
    // let go, it is free at once, though a copy of its open file stands, as in a child forked meanwhile
    let copy = first.as_ref().unwrap().0.try_clone().unwrap();
    drop(first);
    assert!(critical::wait_mark(&slots, "third").is_some());
    drop(copy);
}
