//! THE FREEZE (feature 461 T101, plan D14; the GM 2026-11-28: "that's more about not in more things mid-landing", as dictated): a
//! batch is its `batch` line's changes, read once when it forms. A hand-in that arrives while the batch is open - while it gates
//! and runs again after a red, while it halves, while it stands stopped - joins the NEXT batch, never the open one, however large
//! either is. The freeze, not a size cap, is what bounds a landing.

use super::*;

/// The changes of every `run` line of batch `id`, by their short shas.
fn ran(w: &World, id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for l in w.lane() {
        if l["event"] == "run" && l["batch"] == id {
            for s in l["set"].as_array().unwrap() {
                out.push(s.as_str().unwrap().to_owned());
            }
        }
    }
    out
}

/// A hand-in of the other feature, made after the batch formed.
fn late(w: &World, task: &str) -> String {
    w.hand_in("462", task, &format!("late-{task}.txt"), "late\n")
}

/// STOPPED WITH THE BATCH OPEN (a refusal naming no change): the late hand-in forms no batch while it stands, the resume runs the
/// batch's own changes alone, and the next step's batch is the late one's.
#[test]
fn a_hand_in_that_arrives_while_a_batch_stands_stopped_joins_the_next_batch() {
    let w = world("lane-freeze-stopped");
    let first: Vec<String> = (1..=7)
        .map(|i| w.hand_in("461", &format!("T0{i}"), &format!("f{i}.txt"), "x\n"))
        .collect();
    std::fs::write(w.common.join("refuse"), "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  the claims round is owed\n").unwrap();
    let l = lane_of(&w);
    assert!(step(&l).is_err());
    let arrived = late(&w, "T01");
    // the batch is open: a step forms nothing, the late hand-in waits
    assert_eq!(step(&l), Ok(false));
    assert_eq!(log::batches(&w.lane()).len(), 1);
    std::fs::remove_file(w.common.join("refuse")).unwrap();
    let b = open(&w);
    assert_eq!(b.id, "lane-1");
    let remaining: Vec<String> = b.changes.clone();
    assert_eq!(remaining, first);
    resume(&l, &b, &remaining).unwrap();
    let short: Vec<String> = first.iter().map(|s| s[..10].to_owned()).collect();
    assert_eq!(ran(&w, "lane-1"), [short.clone(), short].concat());
    // the next batch is the late hand-in's, alone
    assert_eq!(step(&l), Ok(true));
    let batches = log::batches(&w.lane());
    assert_eq!(batches[1].id, "lane-2");
    assert_eq!(batches[1].changes, [arrived.clone()]);
    assert_eq!(ran(&w, "lane-2"), [&arrived[..10]]);
}

/// GATING AND HALVING: a batch red at every run is run again and halved to its end by its own changes alone, though a hand-in
/// waited beside it from its first run on - the stand-in's landing writes that hand-in's line itself, mid-run.
#[test]
fn a_hand_in_that_arrives_while_a_batch_gates_and_halves_is_in_none_of_its_runs() {
    let w = world("lane-freeze-halving");
    let first: Vec<String> = (1..=3)
        .map(|i| w.hand_in("461", &format!("T0{i}"), &format!("f{i}.txt"), "x\n"))
        .collect();
    // the late hand-in, made ready and kept off the pool's log until the batch's first landing runs
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let before = std::fs::read_to_string(&log).unwrap();
    let arrived = late(&w, "T02");
    let after = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, &before).unwrap();
    std::fs::write(w.common.join("arrives"), &after).unwrap();
    std::fs::write(w.common.join("red"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // it arrived during the first run
    assert!(std::fs::read_to_string(&log).unwrap().starts_with(&after));
    let b = &log::batches(&w.lane())[0];
    assert_eq!(b.changes, first);
    assert!(!b.open());
    let runs = ran(&w, "lane-1");
    assert!(runs.len() > 3);
    assert!(!runs.contains(&arrived[..10].to_owned()));
    // the batch ended, every change ejected: the late hand-in is the next batch
    std::fs::remove_file(w.common.join("red")).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane())[1].changes, [arrived]);
}

/// STOPPED FOR A REPAIR (the tripwire's arbiter hold, 461 T18): the batch ended with its twice-pinned change held for the round
/// arbiter. A hand-in that arrives then is the next batch's, alone - the held change is in no batch until its ruling's repair.
#[test]
fn a_hand_in_that_arrives_while_a_change_is_held_for_the_arbiter_joins_the_next_batch_without_it() {
    let w = world("lane-freeze-arbiter");
    w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), format!("{PHASE}\n")).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let again = w.hand_in("461", "T02", "lib/two/y.rs", "y\n");
    assert!(step(&l).unwrap_err().contains("the round arbiter is owed"));
    assert_eq!(ran(&w, "lane-2"), [&again[..10]]);
    let arrived = late(&w, "T01");
    assert_eq!(step(&l), Ok(true));
    let batches = log::batches(&w.lane());
    assert_eq!(batches[2].id, "lane-3");
    assert_eq!(batches[2].changes, [arrived.clone()]);
    assert_eq!(ran(&w, "lane-3"), [&arrived[..10]]);
    // ...and no later step forms the held change into a batch while its ruling is owed
    assert_eq!(step(&l), Ok(false));
    assert_eq!(ran(&w, "lane-2"), [&again[..10]]);
}
