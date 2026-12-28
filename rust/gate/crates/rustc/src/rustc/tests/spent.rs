// The processor seconds on a step's line (`spent.rs`): its own programs' and no neighbor's, and none said where none ran.

use std::collections::BTreeMap;
use std::time::SystemTime;

use super::phases::phases;
use super::{kept_crates, own, scratch, world_with};
use crate::rustc::phase::{wrote_compiled, Compiled};
use crate::rustc::run::run;
use crate::rustc::spent::{of, since};

// A shell whose own child works until it has used some hundredths of a second, and one that only waits.
const WORKS: &str = "sh -c 'i=0; while [ $i -lt 60000 ]; do i=$((i+1)); done'; exit 3";
const WAITS: &str = "sleep 0.05";

fn sh(script: &str) -> i32 {
    run("sh", &own(&["-c", script]), &BTreeMap::new()).code
}

// Catches a field read one off, a name holding a space or `)` shifting them, and a file that is no such line given a figure.
#[test]
fn the_four_times_are_summed_whatever_the_name() {
    let dir = scratch("spent-stat");
    let at = dir.join("stat");
    let line = "7 (a b) c) S 1 2 3 4 5 6 7 8 9 10 150 50 200 100 20 0 1\n";
    std::fs::write(&at, line).unwrap();
    assert_eq!(of(&at), Some(5.0));
    std::fs::write(&at, "7 (a) S 1 2 3\n").unwrap();
    assert_eq!((of(&at), of(&dir.join("none"))), (None, None));
}

// Catches a program's children left out, a wait counted as work, an exit code lost to the reading, a step given what a neighbor on
// another thread used, one given what ran before it, and 0 said where nothing ran.
#[test]
fn a_step_has_its_own_programs_seconds_alone() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 0");
    let line = |began| {
        let crates = [root.join("rust/a/Cargo.toml")];
        wrote_compiled(&world, "build", &crates, (began, 0), &Compiled::default());
        phases(&root).pop().unwrap()["cpu"].as_f64()
    };
    let began = SystemTime::now();
    assert_eq!(line(began), None);
    let beside = std::thread::scope(|s| s.spawn(|| (sh(WORKS), since(began))).join().unwrap());
    assert_eq!((beside.0, beside.1.unwrap() > 0.0), (3, true));
    assert_eq!(line(began), None);
    assert_eq!(sh(WAITS), 0);
    let waited = line(began).unwrap();
    assert_eq!(sh(WORKS), 3);
    let worked = line(began).unwrap();
    assert!(waited < 0.05 && worked > waited, "{waited} {worked}");
    assert_eq!(line(SystemTime::now()), None);
}
