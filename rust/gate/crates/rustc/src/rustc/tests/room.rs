// THE ROOM SLOT (feature 472 T11): a wide build slot past the count, taken only while the containers' shared memory cap, as the
// sampler's newest fresh row reads it, leaves a wide build's peak plus the margin; never on an unread, stale or own-only reading.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::slot::{quick, quiet};
use super::{two_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::mark::FILE;
use crate::rustc::slot::room::{Room, EXTRA, NEED_GIB};
use crate::rustc::slot::{around, around_small, free_now, spare, take, Slots, SMALL};

pub(super) const GIB: u64 = 1 << 30;

// A samples file under `dir` whose newest row reads `used` of a 10 GiB shared cap.
pub(super) fn samples(dir: &Path, used: u64) -> PathBuf {
    let path = dir.join("mem-samples.jsonl");
    let row = serde_json::json!({"shared": {"used": used, "max": 10 * GIB}});
    std::fs::write(&path, format!("{{\"shared\": {{}}}}\n{row}\n")).unwrap();
    path
}

// `count` quick slots under `dir` with one room slot read from `samples`.
pub(super) fn roomy(dir: &Path, count: usize, samples: PathBuf) -> Slots {
    Slots {
        room: Some(Room {
            extra: 1,
            samples,
            jobs: crate::rustc::slot::jobs::ROOM_DEFAULT,
        }),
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

#[test]
fn a_third_wide_slot_is_taken_only_while_the_shared_cap_has_a_wide_build_s_room() {
    let dir = scratch("room-slot");
    let data = scratch("room-samples");
    // 6.0 of 10 GiB in use: 4.0 of room, over the peak 2.54 + margin 0.5 - the third is taken at once, past the two held
    let slots = at_once(roomy(&dir, 2, samples(&data, 6 * GIB)));
    let one = take(&slots, "one\n", &mut quiet);
    let two = take(&slots, "two\n", &mut quiet);
    assert!(!one.hold.as_ref().unwrap().room() && !two.hold.as_ref().unwrap().room());
    assert!(
        spare(&slots),
        "the room slot is spare while the reading has room"
    );
    // `spare`'s look locked the room slot for an instant, and a sibling test's spawn can hold that lock a moment past the look (fork
    // before exec; 470 T92, 1 of 12 runs red at "taken at once") - so the third waits that moment out under a ceiling past nothing,
    // never asked to be taken at once; `racer` stands in for the inherited copy, holding the room slot 50 ms into the take
    let patient = Slots {
        ceiling: std::time::Duration::from_secs(10),
        ..roomy(&dir, 2, samples(&data, 6 * GIB))
    };
    // the racer waits that moment out too: taken at once, it met `spare`'s own lingering lock (2 of 12 runs)
    let racer = take(&patient, "racer\n", &mut quiet).hold;
    assert!(racer.as_ref().is_some_and(super::super::slot::Hold::room));
    let three = std::thread::scope(|s| {
        s.spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            drop(racer);
        });
        take(&patient, "three\n", &mut quiet)
    });
    assert!(three.hold.is_some(), "taken once the moment passes");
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
    drop(three);
    // 7.5 in use: 2.5 of room, under 3.04 - the third waits, here to its ceiling, and holds none
    let tight = at_once(roomy(&dir, 2, samples(&data, 15 * GIB / 2)));
    assert!(!spare(&tight));
    assert!(take(&tight, "five\n", &mut quiet).hold.is_none());
    assert!(free_now(&tight, "six\n").is_none());
    // just at the need, taken; a stale file, a row with no shared figure or no file at all is no room
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the need is a few positive GiB in bytes, far inside u64"
    )]
    let need = (NEED_GIB * f64::from(1u32 << 30)).ceil() as u64;
    // a ceiling past nothing: `three`'s slot, dropped above, can stay locked a moment by a sibling test's spawn (repair r197)
    let edge = Slots {
        ceiling: std::time::Duration::from_secs(10),
        ..roomy(&dir, 2, samples(&data, 10 * GIB - need))
    };
    assert!(take(&edge, "seven\n", &mut quiet).hold.is_some());
    let stale = samples(&data, GIB);
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    std::fs::File::options()
        .write(true)
        .open(&stale)
        .unwrap()
        .set_modified(old)
        .unwrap();
    assert!(take(&at_once(roomy(&dir, 2, stale)), "eight\n", &mut quiet)
        .hold
        .is_none());
    let bare = data.join("bare.jsonl");
    std::fs::write(&bare, "{\"own\": 1}\n").unwrap();
    assert!(take(&at_once(roomy(&dir, 2, bare)), "nine\n", &mut quiet)
        .hold
        .is_none());
    let none = data.join("none.jsonl");
    assert!(take(&at_once(roomy(&dir, 2, none)), "ten\n", &mut quiet)
        .hold
        .is_none());
    // no room configured is the count alone, as before
    assert!(take(&at_once(quick(&dir, 2)), "eleven\n", &mut quiet)
        .hold
        .is_none());
    drop((one, two));
}

#[test]
fn the_room_is_read_from_the_environment_and_the_tree_s_samples() {
    let tree = scratch("room-tree");
    std::fs::create_dir_all(tree.join(".git")).unwrap();
    let want = tree.join(".git/l7r-events/samples/mem-samples.jsonl");
    let none = |_: &str| None;
    let got = Room::of(&none, &tree).unwrap();
    assert_eq!(
        (got.extra, got.samples, got.jobs),
        (1, want, crate::rustc::slot::jobs::ROOM_DEFAULT)
    );
    // its -j its own knob's (477 T628)
    let jobs = |k: &str| (k == crate::rustc::slot::jobs::ROOM).then(|| "4".to_owned());
    assert_eq!(Room::of(&jobs, &tree).unwrap().jobs, 4);
    let set = |k: &str| (k == EXTRA).then(|| "2".to_owned());
    assert_eq!(Room::of(&set, &tree).unwrap().extra, 2);
    let zero = |k: &str| (k == EXTRA).then(|| "0".to_owned());
    assert!(Room::of(&zero, &tree).is_none(), "0 is no room slot");
    let junk = |k: &str| (k == EXTRA).then(|| "x".to_owned());
    assert_eq!(
        Room::of(&junk, &tree).unwrap().extra,
        1,
        "no number is the default"
    );
    // and none under a holder's mark or with no wide slots: `with_room` leaves an off set off
    assert!(Slots::off().with_room(&none, &tree).room.is_none());
    assert!(Slots::at(tree.to_path_buf(), 2)
        .with_room(&none, &tree)
        .room
        .is_some());
}

#[test]
fn a_room_slot_s_hold_marks_itself_room() {
    let dir = scratch("room-mark");
    let data = scratch("room-mark-samples");
    let (root, a, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: roomy(&dir, 1, samples(&data, GIB)),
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
    // each at its own slot's -j (477 T628): the counted slot's, then the room slot's
    let jobs = |env: &BTreeMap<String, String>| env.get("CARGO_BUILD_JOBS").cloned();
    assert_eq!(
        (jobs(&one), jobs(&two)),
        (
            Some(crate::rustc::slot::jobs::WIDE_DEFAULT.to_string()),
            Some(crate::rustc::slot::jobs::ROOM_DEFAULT.to_string())
        )
    );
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
    let data = scratch("room-overflow-samples");
    let (root, a, _) = two_crates();
    let lane = Slots {
        stem: "small",
        knob: SMALL,
        ..quick(&dir, 1)
    };
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: roomy(&dir, 1, samples(&data, GIB)),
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
