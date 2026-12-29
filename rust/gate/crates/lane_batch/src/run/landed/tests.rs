// The landed line's run count, every gate run of the batch as the status segment counts them
// (`rust/gate/crates/lane/src/segment.rs`), and its minutes, those of every gate.

use serde_json::{json, Value};

use super::super::bare::{bare, hand_ins, sha};
use super::{ended, ended_batch, landed_line};

// The lines of a batch that bear on its runs: a gate beside its review, the fix-up, a second gate beside the fix-up's check, then
// the review taken and the landing's `run` on that second gate's stamp.
fn lane_214() -> Vec<Value> {
    vec![
        json!({"event": "batch", "batch": "lane-214"}),
        json!({"event": "owed", "batch": "lane-214", "review": "lane-214"}),
        json!({"event": "fixup", "batch": "lane-214", "n": 1}),
        json!({"event": "beside", "batch": "lane-214", "n": 1, "done": 2, "minutes": 9.9}),
        json!({"event": "taken", "batch": "lane-214", "why": "fixup"}),
        json!({"event": "fixed", "batch": "lane-214", "code": 0}),
        json!({"event": "beside", "batch": "lane-214", "n": 1, "done": 0, "minutes": 3.4}),
        json!({"event": "taken", "batch": "lane-214", "why": "review"}),
        json!({"event": "run", "batch": "lane-214", "n": 1, "code": 0, "minutes": 1.4}),
        json!({"event": "push", "batch": "lane-214", "code": 0}),
    ]
}

#[test]
fn a_re_run_after_a_fix_up_is_counted_on_the_landed_line() {
    // the runner counted its one `run` line; the batch's runs are the gates beside the review and beside the fix-up's check
    let (fields, _, _, _) = landed_line(&lane_214(), "lane-214", &[], 1);
    assert_eq!(fields["runs"], 2);
}

#[test]
fn the_landed_line_sums_the_gates_beside_with_its_run_lines() {
    // 9.9 and 3.4 minutes of gates beside, then the landing's `run` of 1.4 minutes on the second's stamp
    let (fields, _, minutes, _) = landed_line(&lane_214(), "lane-214", &[], 1);
    assert_eq!((fields["minutes"].clone(), minutes), (json!(14.7), 14.7));
}

#[test]
fn a_beside_line_with_no_minutes_adds_none() {
    let lines = [
        json!({"event": "batch"}),
        json!({"event": "beside", "n": 1, "done": 1}),
        json!({"event": "run", "n": 1, "code": 0, "minutes": 0.5}),
    ];
    assert!((crate::lines::batch_minutes(&lines) - 0.5).abs() < f64::EPSILON);
    assert_eq!(crate::lines::batch_minutes(&[]).to_string(), "0");
}

#[test]
fn a_batch_with_no_gate_beside_counts_its_run_lines() {
    let lines = [
        json!({"event": "batch"}),
        json!({"event": "run", "n": 1, "code": 1, "minutes": 2.0}),
        json!({"event": "run", "n": 2, "code": 0, "minutes": 2.0}),
    ];
    let (fields, _, minutes, _) = landed_line(&lines, "lane-1", &[], 2);
    assert_eq!((fields["runs"].clone(), minutes), (json!(2), 4.0));
}

#[test]
fn an_attempt_the_runner_counted_with_no_run_line_yet_still_counts() {
    // a gate beside, then an attempt counted by the runner whose `run` line is not on the log
    let lines = [
        json!({"event": "batch"}),
        json!({"event": "beside", "n": 1, "done": 1}),
        json!({"event": "carry"}),
    ];
    let (fields, _, _, _) = landed_line(&lines, "lane-1", &[], 1);
    assert_eq!(fields["runs"], 2);
}

// Main moved between the gate beside the review and the landing, so the landing gated its own rebuilt tree and two gates ran. The
// `run` line's `utc` is late enough for the line to be read by its own `took`, which it lacks; an older line, or one with no `utc`
// as in the lines above, is taken to have used the gate beside it (`since_t215` in `rust/gate/crates/lane_base/src/lines.rs`).
#[test]
fn a_landing_that_gated_afresh_after_main_moved_counts_both_runs() {
    let mut lines = [
        json!({"event": "batch"}),
        json!({"event": "beside", "n": 1, "done": 0}),
        json!({"utc": "2026-12-06T00:00:00Z", "event": "run", "n": 1, "code": 0}),
    ];
    assert_eq!(landed_line(&lines, "lane-1", &[], 1).0["runs"], 2);
    lines[2]["took"] = json!(1);
    assert_eq!(landed_line(&lines, "lane-1", &[], 1).0["runs"], 1);
}

// A red merge's repair whose builder the runner started wakes nobody, so its owed line is marked moved; one still to start is not.
#[test]
fn an_end_whose_repair_s_builder_runs_already_is_owed_moved() {
    for (said, moved) in [
        (super::super::snapshot_base::STARTED, json!(true)),
        ("its builder to start", Value::Null),
    ] {
        let b = bare("lane-landed-moved");
        let said = format!("lane: r1, {said}");
        ended_batch(&b.lane(), "lane-1", &[], &[], Some(said), 1, None).unwrap();
        assert_eq!(b.events(), ["landed", "owed"]);
        assert_eq!(b.lines()[1][karo_lane::lane_wake::agent::MOVED], moved);
    }
}

// A hold held again is quiet only where the batch landed nothing, ejected nothing and has nothing of its own to say.
#[test]
fn a_hold_met_again_owes_no_line_unless_its_batch_landed_or_ejected_something() {
    let hold = json!({"again": true, "held": []});
    let events = |landed: &[String], ejected: bool| {
        let b = bare("lane-landed-hold");
        b.append("batch", &json!({"batch": "lane-1", "changes": []}));
        if ejected {
            b.append("eject", &json!({"batch": "lane-1", "change": sha("b")}));
        }
        ended_batch(
            &b.lane(),
            "lane-1",
            &hand_ins("a"),
            landed,
            None,
            1,
            Some(&hold),
        )
        .unwrap();
        let events = b.events();
        events[events.len() - 1].clone()
    };
    assert_eq!(events(&[], false), "landed");
    assert_eq!(events(&[sha("a")], false), "owed");
    assert_eq!(events(&[], true), "owed");
}

#[test]
fn the_end_line_names_what_landed_and_counts_what_was_ejected() {
    let set = hand_ins("a");
    let on = [&set[0]];
    let said = ended("lane-1", &on, 2, 3, 1.5);
    assert!(said.starts_with("lane: batch lane-1 landed - "), "{said}");
    let tail = "(1 change(s), 2 ejected, 3 run(s), 1.5 minutes beside the builders)";
    assert!(said.ends_with(tail), "{said}");
    let none = "lane: batch lane-1 ended - nothing landed, 2 ejected (3 run(s), 1.5 minutes beside the builders)";
    assert_eq!(ended("lane-1", &[], 2, 3, 1.5), none);
    assert!(!ended("lane-1", &on, 0, 3, 1.5).contains("ejected"));
}
