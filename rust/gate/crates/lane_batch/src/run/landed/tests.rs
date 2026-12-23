// The landed line's run count (470 T132) and minutes (470 T137): every gate run of the batch, as the status segment counts them
// (`crate::segment`), and every gate's minutes.

use serde_json::{json, Value};

use super::super::bare::bare;
use super::{ended_batch, landed_line};

// Lane-214's lines (2026-12-05) that bear on its runs: a gate beside its review (18:57-19:07Z), the fix-up, the re-run beside the
// fix-up check (19:24-19:27Z), the review taken and the landing's `run` on that gate's stamp (19:27-19:29Z).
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
    // the runner counted its one `run` line; the two gates beside the review and the fix-up check are the batch's runs
    let (fields, _, _, _) = landed_line(&lane_214(), "lane-214", &[], 1);
    assert_eq!(fields["runs"], 2);
}

#[test]
fn the_landed_line_sums_the_gates_beside_with_its_run_lines() {
    // 470 T137: 9.9 and 3.4 minutes of gates beside, then the landing's 1.4-minute `run` on the second's stamp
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

// The tier review's finding f266 on lane-217 (470 T138): main moved between the gate beside the review and the landing, so the landing
// gated its own rebuilt tree and its `run` line, written since 468 T215, names no `took` - two gates ran.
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

// 468 T144: a red merge's repair whose builder the runner started wakes nobody - its owed line is moved; one still to start is not.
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
        assert_eq!(b.lines()[1][l7r_lane::lane_wake::agent::MOVED], moved);
    }
}
