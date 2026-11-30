//! A BISECTION'S PREFIX THE GATE LOCK REFUSED IS NO RED PREFIX (feature 464 T88; `runner/run/gate_lock.rs`): a snapshot batch red
//! in a red placed on no change is bisected by prefix, and a prefix's landing - or its gate alone - refused by the lane's tree's
//! gate lock while another live gate holds it waits that gate out and gates the prefix again, so only the bad change is ejected.
//! WHY: batch lane-26 (2026-11-30, 01:29Z) halved on such a refusal, read as a red placed on no change.

use super::*;
use crate::runner::run::tests::busy_gate::lock_lines;

/// [`bad_world`] whose landing reads the `lock-at` counter and whose gate the `lock-done-at` one ([`lock_lines`]).
fn lock_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{BAD}{GAP}"));
    let makefile = makefile.replacen("else\n", &format!("else\n{}", lock_lines("lock-at")), 1);
    let done = lock_lines("lock-done-at");
    put(
        &w.clone,
        "Makefile",
        &format!("{makefile}done:\n{done}{BAD}"),
    );
    git(
        &w.clone,
        &[
            "commit",
            "-qam",
            "the bad paths' and the gate lock's stand-in",
        ],
    );
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

#[test]
fn a_prefix_whose_landing_and_gate_the_gate_lock_refused_waits_its_holder_out_and_only_the_bad_change_is_ejected(
) {
    let w = lock_world("lane-snapshot-gate-lock");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    // the whole snapshot's landing is red before its lock step (the bad path), then the first prefix's landing is refused, then the
    // gate run in its place is refused too
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    std::fs::write(w.common.join("lock-done-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let again = of(&w, "again");
    assert_eq!(again.len(), 2, "{:?}", w.events());
    assert!(again.iter().all(|x| x["why"] == "gate"));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([t03]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([one, two, four]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
}
