// The room slot: a wide build slot past the count, taken while the counted ones are held. No reading of the memory in use gates it,
// because the token pool bounds the compilers; only a lowered memory limit closes it.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::slot::{quick, quiet, spare, telling};
use super::{two_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::mark::FILE;
use crate::rustc::slot::policy::KNOB as POLICY;
use crate::rustc::slot::room::{Room, EXTRA};
use crate::rustc::slot::{around, around_small, first_free, pool, take, Slots, COUNT, SMALL};

// `count` quick slots under `dir` with one room slot.
pub(super) fn roomy(dir: &Path, count: usize) -> Slots {
    Slots {
        room: Some(Room { extra: 1 }),
        ..quick(dir, count)
    }
}

// The room slot's place past the count, a `Slots` whose ceiling ends a wait at once.
fn at_once(slots: Slots) -> Slots {
    Slots {
        ceiling: std::time::Duration::ZERO,
        ..slots
    }
}

// A third wide build takes the room slot with no memory reading asked, and a fourth never does.
// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn a_third_wide_slot_is_taken_whatever_the_memory_reads() {
    let dir = scratch("room-slot");
    let slots = at_once(roomy(&dir, 2));
    let one = take(&slots, "one\n", &mut quiet);
    let two = take(&slots, "two\n", &mut quiet);
    assert!(!one.hold.as_ref().unwrap().room() && !two.hold.as_ref().unwrap().room());
    assert!(spare(&slots), "the room slot is spare while it is free");
    // the look locked the room slot for an instant, and a sibling test's spawn can hold that lock a moment past the look (fork
    // before exec), so the third is given a ceiling of 10 s to wait that moment out, where the others have none
    let patient = Slots {
        ceiling: std::time::Duration::from_secs(10),
        ..roomy(&dir, 2)
    };
    let three = take(&patient, "three\n", &mut quiet);
    assert!(three
        .hold
        .as_ref()
        .is_some_and(super::super::slot::Hold::room));
    assert_eq!(
        std::fs::read_to_string(dir.join("slot-2")).unwrap(),
        "three\n"
    );
    // never a fourth: the room is one slot wide
    assert!(take(&slots, "four\n", &mut quiet).hold.is_none());
    assert!(first_free(&slots, "five\n").unwrap().is_none());
    // no room configured is the count alone
    assert!(take(&at_once(quick(&dir, 2)), "six\n", &mut quiet)
        .hold
        .is_none());
    drop((one, two, three));
}

// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn the_room_is_read_from_the_environment() {
    let tree = scratch("room-tree");
    let none = |_: &str| None;
    let got = Room::of(&none, &tree).unwrap();
    assert_eq!((got.extra, got.open()), (14, 14));
    let set = |k: &str| (k == EXTRA).then(|| "1".to_owned());
    assert_eq!(Room::of(&set, &tree).unwrap().extra, 1);
    let zero = |k: &str| (k == EXTRA).then(|| "0".to_owned());
    assert!(Room::of(&zero, &tree).is_none(), "0 is no room slot");
    let junk = |k: &str| (k == EXTRA).then(|| "x".to_owned());
    assert_eq!(
        Room::of(&junk, &tree).unwrap().extra,
        14,
        "no number is the default"
    );
    // and none under a holder's mark or with no wide slots: `with_room` leaves an off set off
    assert!(Slots::off().with_room(&none).room.is_none());
    assert!(Slots::at(tree.to_path_buf(), 2)
        .with_room(&none)
        .room
        .is_some());
}

// Two counted slots and the room of the `places` policy take four builds at once, each room slot's hold marked by its place so that the
// fourth's can be counted apart; a fifth waits.
// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn a_fourth_wide_build_runs_at_places_and_marks_its_place() {
    let dir = scratch("room-fourth");
    // a ceiling: where a place is missing its take ends with no hold, and never waits on this test's own holds
    let slots = Slots {
        ceiling: std::time::Duration::from_secs(10),
        ..quick(&dir, 2).with_room(&|k| (k == POLICY).then(|| "places".to_owned()))
    };
    let held: Vec<_> = (0..4)
        .map(|i| take(&slots, &format!("build {i}\n"), &mut quiet).hold)
        .collect();
    let marks: Vec<Option<&str>> = held
        .iter()
        .map(|h| h.as_ref().map(|h| h.mark_as("wide")))
        .collect();
    assert_eq!(
        marks,
        [Some("wide"), Some("wide"), Some("room"), Some("room-2")]
    );
    assert!(first_free(&slots, "a fifth\n").unwrap().is_none());
}

#[test]
fn a_room_slot_s_hold_marks_itself_room() {
    let dir = scratch("room-mark");
    let (root, a, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: roomy(&dir, 1),
        ..w
    });
    let manifest = a.display().to_string();
    let build: Vec<String> = ["test", "--no-run", "--manifest-path", &manifest]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let (mut one, mut two) = (BTreeMap::new(), BTreeMap::new());
    let first = around(&world, &build, &mut one);
    let second = around(&world, &build, &mut two);
    assert!(first.is_some() && second.is_some());
    // no -j of either slot's own, since the token pool bounds the compilers
    assert!(!one.contains_key("CARGO_BUILD_JOBS") && !two.contains_key("CARGO_BUILD_JOBS"));
    let marks: Vec<Value> = std::fs::read_to_string(dir.join(FILE))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let slots: Vec<&str> = marks.iter().map(|m| m["slot"].as_str().unwrap()).collect();
    assert_eq!(slots, ["wide", "room"]);
}

// The marks' `slot` and `step` fields under `dir`, in order.
pub(super) fn marked(dir: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(dir.join(FILE))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .map(|m| {
            (
                m["slot"].as_str().unwrap().to_owned(),
                m["step"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_lane_s_overflow_into_a_room_slot_marks_itself_room() {
    // the lane held and the one counted wide slot held, a build told alone overflows into the room slot: its start mark says `room`, not
    // `overflow`, so that the room slot's builds can be counted
    let dir = scratch("room-overflow");
    let (root, a, _) = two_crates();
    let (lane, waits) = telling(&dir, 1);
    let lane = Slots {
        stem: "small",
        knob: SMALL,
        ..lane
    };
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: roomy(&dir, 1),
        small: lane,
        ..w
    });
    let held_lane = take(&world.small, "lane\n", &mut quiet).hold;
    let held_wide = take(&quick(&dir, 1), "one\n", &mut quiet).hold;
    assert!(held_lane.is_some() && held_wide.is_some());
    let args = ["test".to_owned(), "--no-run".to_owned()];
    let hold = around_small(&world, &a, &args, &mut BTreeMap::new());
    assert!(hold.as_ref().is_some_and(|h| h.room()));
    assert_eq!(marked(&dir), [("room".to_owned(), "build".to_owned())]);
    // with the counted slot free the same overflow is an ordinary one, marked `overflow`. The room slot stays held meanwhile: a slot's
    // lock outlives its hold's drop while a sibling test's spawn still holds an inherited copy (fork before exec), and with the room
    // slot free the take could go past the counted slot into it. `racer` stands in for that copy
    drop(held_wide);
    let racer = take(&quick(&dir, 1), "racer\n", &mut quiet).hold;
    assert!(racer.is_some());
    let plain = std::thread::scope(|s| {
        s.spawn(move || {
            // the take found neither free
            let _ = waits.recv_timeout(std::time::Duration::from_secs(5));
            drop(racer);
        });
        around_small(&world, &a, &args, &mut BTreeMap::new())
    });
    assert!(plain.as_ref().is_some_and(|h| !h.room()));
    assert_eq!(marked(&dir)[1].0, "overflow");
    drop(hold);
}

// A memory limit lowered to 8 GiB leaves one wide slot and four tokens. It is read at each look, so a raised limit gives the rest back
// to a run already started.
// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_lowered_memory_limit_leaves_one_wide_slot_and_four_tokens_until_it_is_raised() {
    let dir = scratch("limit-slots");
    let cg = scratch("limit-cgroup");
    let limit =
        |gib: u64| std::fs::write(cg.join("memory.max"), format!("{}\n", gib << 30)).unwrap();
    let none = |_: &str| None;
    let pool = pool::Pool::of(&none, &dir, false);
    let slots = Slots {
        pool,
        // the two room slots of the `places` policy
        room: Some(Room { extra: 2 }),
        ..at_once(roomy(&dir, 2))
    }
    .with_limit(&none, &cg);
    limit(8);
    let one = take(&slots, "one\n", &mut quiet);
    assert!(one.hold.is_some());
    assert!(!spare(&slots));
    assert!(take(&slots, "two\n", &mut quiet).hold.is_none());
    let tokens = slots.pool.clone().unwrap();
    // two of the four are the critical path's, one the lane's own still and one common
    let held = tokens.take_free();
    assert!(held.is_some());
    assert!(tokens.take_free().is_none());
    let lane = tokens.clone().lane();
    let own = lane.take_first(None).0;
    assert!(own.is_some() && lane.take_first(None).0.is_none());
    limit(10);
    let more = [tokens.take_free(), tokens.take_free()];
    assert!(more.iter().all(Option::is_some));
    let patient = Slots {
        ceiling: std::time::Duration::from_secs(10),
        ..slots
    };
    let two = take(&patient, "two\n", &mut quiet);
    assert!(two.hold.is_some());
    // a count set by hand stands whatever the limit
    let set = |k: &str| (k == COUNT || k == pool::TOKENS).then(|| "2".to_owned());
    let by_hand = patient.with_limit(&set, &cg);
    assert!(by_hand.cgroup.is_none() && by_hand.pool.unwrap().cgroup.is_none());
}
