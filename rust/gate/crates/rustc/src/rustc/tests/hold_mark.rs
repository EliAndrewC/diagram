// THE HOLD'S START MARK (feature 470 T49): each slot taken writes one line to `holds.jsonl` beside the slot files, at its take - so a
// holder the memguard kills, which writes no `Phase` line, is still there for a reader to join - and a call that holds none writes none.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use super::pool::pooled;
use super::slot::{quick, quiet};
use super::{two_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::mark::{step_of, token_name, FILE, OLD, ROTATE_BYTES};
use crate::rustc::slot::pool::QUICK;
use crate::rustc::slot::{around, around_as, around_every, around_small, take, Slots, SMALL};

fn marks(dir: &Path) -> Vec<Value> {
    std::fs::read_to_string(dir.join(FILE))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn each_slot_taken_writes_its_start_mark_and_a_call_that_holds_none_writes_none() {
    let dir = scratch("hold-mark");
    let (root, a, b) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&dir, 1),
        ..w
    });
    let manifest = a.display().to_string();
    let build = words(&["test", "--no-run", "--quiet", "--manifest-path", &manifest]);
    let held = around(&world, &build, &mut BTreeMap::new());
    assert!(held.is_some());
    let got = marks(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    let m = &got[0];
    assert_eq!(m["ev"], "Hold");
    assert_eq!(m["src"], "rust");
    assert_eq!(m["step"], "build");
    assert_eq!(m["make"], "static");
    assert_eq!(m["clone"], root.display().to_string());
    assert_eq!(m["crates"], json!(["rust/a"]));
    assert_eq!(m["slot"], "wide");
    assert_eq!(m["pid"], std::process::id());
    assert!(m["t0"].as_str().unwrap().ends_with('Z'), "{m}");
    // the slot held, a call past its ceiling runs without one: no hold, no mark
    let waiter = world_with(&root, "exit 0").map(|w| World {
        slots: Slots {
            ceiling: Duration::ZERO,
            ..quick(&dir, 1)
        },
        ..w
    });
    assert!(around(&waiter, &build, &mut BTreeMap::new()).is_none());
    assert_eq!(marks(&dir).len(), 1, "no hold, no mark");
    drop(held);
    // a lint pass and a test run name their steps; a coverage build names its own and every crate of its group
    let mut steps = Vec::new();
    for (args, step) in [
        (words(&["clippy", "--manifest-path", &manifest]), "lint"),
        (words(&["test", "--manifest-path", &manifest]), "test"),
    ] {
        let again = take(&quick(&dir, 1), "x\n", &mut quiet).hold;
        drop(again);
        assert!(around(&world, &args, &mut BTreeMap::new()).is_some());
        steps.push(step);
    }
    assert!(around_as(
        &world,
        "cover-build",
        &[&a, &b],
        &build,
        &mut BTreeMap::new()
    )
    .is_some());
    assert!(around_every(
        &world,
        "cover-build",
        &[&a, &b],
        &build,
        &mut BTreeMap::new()
    )
    .is_some());
    let got = marks(&dir);
    let seen: Vec<(&str, &str)> = got[1..]
        .iter()
        .map(|m| (m["step"].as_str().unwrap(), m["slot"].as_str().unwrap()))
        .collect();
    assert_eq!(
        seen,
        [
            ("lint", "wide"),
            ("test", "wide"),
            ("cover-build", "wide"),
            ("cover-build", "every")
        ]
    );
    assert_eq!(got[4]["crates"], json!(["rust/a", "rust/b"]));
}

#[test]
fn a_build_in_the_small_lane_marks_the_lane_and_one_that_overflowed_marks_its_wide_slot() {
    let dir = scratch("hold-mark-small");
    let (root, a, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&dir, 1),
        small: Slots {
            stem: "small",
            knob: SMALL,
            ..quick(&dir, 1)
        },
        ..w
    });
    let args = words(&["clippy", "--manifest-path", &a.display().to_string()]);
    let lane = around_small(&world, &a, &args, &mut BTreeMap::new());
    assert!(lane.is_some());
    let wide = around_small(&world, &a, &args, &mut BTreeMap::new());
    assert!(wide.is_some());
    let got: Vec<(String, String, Value)> = marks(&dir)
        .into_iter()
        .map(|m| {
            (
                m["step"].as_str().unwrap().to_owned(),
                m["slot"].as_str().unwrap().to_owned(),
                m["crates"].clone(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("lint".to_owned(), "small".to_owned(), json!(["rust/a"])),
            ("lint".to_owned(), "overflow".to_owned(), json!(["rust/a"]))
        ]
    );
}

#[test]
fn the_marks_file_past_its_size_is_moved_aside_once_and_a_fresh_one_begun() {
    let dir = scratch("hold-mark-rotate");
    let (root, a, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&dir, 1),
        ..w
    });
    let full = "x".repeat(usize::try_from(ROTATE_BYTES).unwrap());
    std::fs::write(dir.join(FILE), &full).unwrap();
    std::fs::write(dir.join(OLD), "older\n").unwrap();
    let args = words(&[
        "test",
        "--no-run",
        "--manifest-path",
        &a.display().to_string(),
    ]);
    drop(around(&world, &args, &mut BTreeMap::new()));
    assert_eq!(
        std::fs::read_to_string(dir.join(OLD)).unwrap(),
        full,
        "the full file moved aside, the older one gone"
    );
    assert_eq!(marks(&dir).len(), 1, "and the mark begins a fresh file");
}

#[test]
fn a_call_of_no_words_names_no_step() {
    // the words a slot's call names its step by: clippy's pass `lint`, a `--no-run` build `build`, none at all no step
    assert_eq!(step_of(&words(&["clippy"])), "lint");
    assert_eq!(step_of(&words(&["test", "--no-run"])), "build");
    assert_eq!(step_of(&[]), "");
}

// THE TOKEN A HOLD STARTED ON (499 T30): a call joined to the pool names its first token by a `Token` line after its start mark.
// Catches: a hold whose first token no line names, so a take of the ninth (`token-quick`) cannot be read from the marks.
#[test]
fn a_call_joined_to_the_pool_names_its_first_token_after_its_start_mark() {
    let dir = scratch("hold-mark-token");
    let (root, a, _) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: pooled(&dir, 1),
        ..w
    });
    let build = words(&[
        "test",
        "--no-run",
        "--manifest-path",
        &a.display().to_string(),
    ]);
    let held = around(&world, &build, &mut BTreeMap::new());
    assert!(held.is_some());
    let got = marks(&dir);
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!(got[0]["ev"], "Hold");
    let t = &got[1];
    assert_eq!(t["ev"], "Token");
    assert_eq!(t["src"], "rust");
    assert_eq!(t["pid"], got[0]["pid"]);
    assert_eq!(t["make"], "static");
    assert_eq!(t["clone"], root.display().to_string());
    assert!(
        t["t0"].as_str().unwrap() >= got[0]["t0"].as_str().unwrap(),
        "{got:?}"
    );
    // the pool's first common token is past the reserve of two
    let name = t["token"].as_str().unwrap();
    let i: usize = name.strip_prefix("token-").unwrap().parse().unwrap();
    assert!((2..8).contains(&i), "{name}");
    drop(held);
}

// Catches: the ninth token named as anything but its own file, so its takes are miscounted
#[test]
fn a_token_is_named_by_its_file_the_ninth_too() {
    let dir = scratch("hold-mark-token-name");
    for name in [QUICK, "token-0"] {
        let file = std::fs::File::create(dir.join(name)).unwrap();
        assert_eq!(token_name(&file).as_deref(), Some(name));
    }
}
