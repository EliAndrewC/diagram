// THE ROOM SLOT (feature 472 T11): a wide build slot past the count, taken while the counted ones are held - since 477 T631 with no
// memory reading asked (it opened only while the sampler's fresh row left a wide build's peak plus the margin), its cargo at -j 1.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::slot::{quick, quiet};
use super::{two_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::mark::FILE;
use crate::rustc::slot::policy::KNOB as POLICY;
use crate::rustc::slot::room::{Room, EXTRA};
use crate::rustc::slot::{around, around_small, free_now, pool, spare, take, Slots, COUNT, SMALL};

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

// RED FIRST (477 T631): with no fresh sample, or one past 6.96 of 10 GiB in use, the old slot stayed shut, the third take
// waiting to its ceiling and holding none; no reading is asked now, so it is taken - and never a fourth.
#[test]
fn a_third_wide_slot_is_taken_whatever_the_memory_reads() {
    let dir = scratch("room-slot");
    let slots = at_once(roomy(&dir, 2));
    let one = take(&slots, "one\n", &mut quiet);
    let two = take(&slots, "two\n", &mut quiet);
    assert!(!one.hold.as_ref().unwrap().room() && !two.hold.as_ref().unwrap().room());
    assert!(spare(&slots), "the room slot is spare while it is free");
    // `spare`'s look locked the room slot for an instant, and a sibling test's spawn can hold that lock a moment past the look (fork
    // before exec; 470 T92) - so the third waits that moment out under a ceiling past nothing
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
    assert!(free_now(&slots, "five\n").is_none());
    // no room configured is the count alone, as before
    assert!(take(&at_once(quick(&dir, 2)), "six\n", &mut quiet)
        .hold
        .is_none());
    drop((one, two, three));
}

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

// RED FIRST (489 T74): the room was one slot by default, so a fourth wide build waited. Two counted slots and the room of `places`
// take four at once, each room slot's hold marked by its place so the trial counts the fourth's; a fifth waits.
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
    assert!(free_now(&slots, "a fifth\n").is_none());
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
    // no -j of either slot's own since the token pool (477 T700)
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
    // lane-147's review f203: the lane held and the one counted wide slot held, a build told alone overflows into the room slot -
    // its start mark says `room`, not `overflow`, so the trial counts it
    let dir = scratch("room-overflow");
    let (root, a, _) = two_crates();
    let lane = Slots {
        stem: "small",
        knob: SMALL,
        ..quick(&dir, 1)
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
    assert!(hold.as_ref().is_some_and(super::super::slot::Hold::room));
    assert_eq!(marked(&dir), [("room".to_owned(), "build".to_owned())]);
    // with the counted slot free the same overflow is an ordinary one, marked `overflow`. The room slot stays held meanwhile: a
    // slot's lock outlives its hold's drop while a sibling test's spawn still holds an inherited copy (fork before exec), and with the
    // room slot free the take went past the counted slot into it (check-958, repair r197) - `racer` stands in for that copy
    drop(held_wide);
    let racer = take(&quick(&dir, 1), "racer\n", &mut quiet).hold;
    assert!(racer.is_some());
    let plain = std::thread::scope(|s| {
        s.spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            drop(racer);
        });
        around_small(&world, &a, &args, &mut BTreeMap::new())
    });
    assert!(plain.as_ref().is_some_and(|h| !h.room()));
    assert_eq!(marked(&dir)[1].0, "overflow");
    drop(hold);
}

// RED FIRST (489 T76): under a memory limit lowered to 8 GiB the old slots still gave two wide builds and the room slots' more, and
// the pool eight tokens. Read at each look, so a raised limit gives them back to a run already started.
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
        // both trials' places (489 T74)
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
    // two of the four are the critical path's, one the lane's own still (489 T47) and one common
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
