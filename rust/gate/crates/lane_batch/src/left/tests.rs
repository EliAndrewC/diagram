// 477 T485: the changes of a batch still to run leave out those a hold-out took off its candidate - lane-446's attempt 3 ran its 10
// changes on a fix-up ref holding 3, the 7 its attempt 1 held out with 83e1cadc4a (`built_on`) named in its `set`, so their ticks
// were refused and ejected (r492-r498).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::remaining;
use crate::log;

const C7F6: &str = "c7f6f2149eecea034a4bd54931b6bedd72c34d46";
const E906: &str = "e906fcff31b009374687c9d79d9ce0a95c32d849";
const D58DC: &str = "58dc60cd883d1e07e49f5afeaee5f6a8e236ae3c";
const E83E1: &str = "83e1cadc4a2664121421df6941da96c04f4e7626";

// The open batch lane-446 of `changes`, its lines after the `batch` line `lines`, read back from the log.
fn batch_of(common: &Path, changes: &[&str], lines: &[(&str, Value)]) -> log::Batch {
    let put = |event: &str, fields: Value| {
        log::append(common, "2026-12-13T13:00:00Z", event, &fields).unwrap();
    };
    put(
        "batch",
        json!({"batch": "lane-446", "mode": "snapshot", "changes": changes}),
    );
    for (event, fields) in lines {
        put(event, fields.clone());
    }
    log::batches(&log::read(common).to_vec()).pop().unwrap()
}

#[test]
fn a_change_held_out_as_built_on_an_ejected_one_is_not_run_again() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-left-built-on");
    let b = batch_of(
        dir.path(),
        &[C7F6, E906, D58DC, E83E1],
        &[
            (
                "run",
                json!({"batch": "lane-446", "n": 1, "set": ["c7f6f2149e", "e906fcff31", "58dc60cd88", "83e1cadc4a"], "code": 2}),
            ),
            (
                "eject",
                json!({"batch": "lane-446", "change": E83E1, "repair": "r490", "why": "revert"}),
            ),
            // a commit no change of the batch names (a merge's own) is in `built_on` too, as lane-446's 6b105b3c39 was
            (
                "held-out",
                json!({"batch": "lane-446", "held": [E83E1], "built_on": [C7F6, D58DC, "6b105b3c39b125ba6bc8bf158ae75b787ba4a9e3"], "picked": [], "candidate": "ab"}),
            ),
            (
                "run",
                json!({"batch": "lane-446", "n": 2, "set": ["e906fcff31"], "code": 2}),
            ),
            (
                "fixup",
                json!({"batch": "lane-446", "n": 2, "repair": "r491", "carried": [E906]}),
            ),
            ("taken", json!({"batch": "lane-446", "why": "fixup"})),
        ],
    );
    assert_eq!(remaining(&b, &BTreeSet::new()), [E906]);
}

#[test]
fn a_change_a_first_pass_hold_held_out_with_no_ejection_is_not_run_again() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-left-held");
    // a copy an earlier hold-out picked is read as the change it was picked from
    let b = batch_of(
        dir.path(),
        &[C7F6, E906, D58DC],
        &[
            (
                "held-out",
                json!({"batch": "lane-446", "held": [C7F6], "built_on": [], "picked": [[D58DC, "d58dc0copy"]], "candidate": "ab"}),
            ),
            (
                "held-out",
                json!({"batch": "lane-446", "held": ["d58dc0copy"], "built_on": [], "picked": [], "candidate": "cd"}),
            ),
            // another batch's hold-out names nothing of this one
            (
                "held-out",
                json!({"batch": "lane-445", "held": [E906], "built_on": [], "picked": [], "candidate": "ef"}),
            ),
        ],
    );
    assert_eq!(remaining(&b, &BTreeSet::new()), [E906]);
}

// A change `origin/main` holds, named there by its short sha, is not run again.
#[test]
fn a_change_already_on_main_is_not_run_again() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-left-on-main");
    let b = batch_of(dir.path(), &[C7F6, E906], &[]);
    let on_main = BTreeSet::from(["c7f6f2149e".to_owned()]);
    assert_eq!(remaining(&b, &on_main), [E906]);
}

// 461 T15: a runner killed after a repair entry was filed and before all its `eject` lines were written - only a change an `eject`
// line names is the entry's, so the other runs again.
#[test]
fn a_change_whose_eject_line_a_killed_runner_never_wrote_is_run_again() {
    let dir = l7r_base::tempdir::TempDir::new("lane-left-entry-kill");
    let eject = json!({"batch": "lane-446", "change": C7F6, "repair": "r1", "why": "unplaced"});
    let b = batch_of(dir.path(), &[C7F6, E906], &[("eject", eject)]);
    assert_eq!(remaining(&b, &BTreeSet::new()), [E906]);
}
