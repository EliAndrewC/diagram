// The counts a batch's lines give: its gate runs, the gate no run has read yet, its minutes and its landed line.

use super::*;

const OLD: &str = "2026-12-05T00:00:00Z";
const NEW: &str = "2026-12-06T00:00:00Z";

fn beside(n: u64) -> Value {
    json!({"event": "beside", "n": n, "done": 0, "minutes": 9.9})
}

fn run(utc: &str) -> Value {
    json!({"event": "run", "utc": utc, "minutes": 1.44})
}

#[test]
fn a_gate_beside_a_review_stands_unread_until_a_run_or_a_moved_head() {
    assert_eq!(gate_runs(&[]), (0, None));
    assert_eq!(gate_runs(&[beside(1)]), (1, Some(0)));
    let no_exit = json!({"event": "beside", "n": 1});
    assert_eq!(gate_runs(&[no_exit]), (1, Some(-1)));
    // another attempt's, and one dropped
    assert_eq!(gate_runs(&[beside(2)]), (1, None));
    let dropped = json!({"event": "beside", "n": 1, "dropped": true});
    assert_eq!(gate_runs(&[dropped]), (1, None));
    for e in ["carry", "again", "fixed"] {
        let runs = gate_runs(&[beside(1), json!({"event": e})]);
        assert_eq!(runs, (1, None), "{e}");
    }
    let flaky = |again: bool| json!({"event": "flaky", "again": again});
    assert_eq!(gate_runs(&[beside(1), flaky(true)]), (1, None));
    assert_eq!(gate_runs(&[beside(1), flaky(false)]), (1, Some(0)));
}

#[test]
fn a_run_that_took_the_gate_beside_it_is_no_run_of_its_own() {
    // before 468 T215 read off the gate beside it, but for a prefix's
    assert_eq!(gate_runs(&[beside(1), run(OLD)]), (1, None));
    let mut prefix = run(OLD);
    prefix["prefix"] = json!("a");
    assert_eq!(gate_runs(&[beside(1), prefix]), (2, None));
    // since, only by its own word
    assert_eq!(gate_runs(&[beside(1), run(NEW)]), (2, None));
    let mut took = run(NEW);
    took[TOOK] = json!(1);
    assert_eq!(gate_runs(&[beside(1), took]), (1, None));
}

#[test]
fn the_landed_line_names_the_ejected_and_sums_every_gate() {
    let lines = [
        json!({"event": "batch"}),
        beside(1),
        json!({"event": "eject", "change": "aaa"}),
        run(NEW),
    ];
    assert_eq!(batch_minutes(&[]).to_string(), "0");
    // two gates on the log, and one of the runner's three attempts not on it
    assert_eq!(counted(&lines, 3), 4);
    let (line, ejected, minutes, runs) = landed_line(&lines, "lane-1", &["bbb".into()], 1);
    assert_eq!((ejected, runs), (1, 2));
    assert!((minutes - 11.3).abs() < 1e-9, "{minutes}");
    let want = json!({"batch": "lane-1", "landed": ["bbb"], "ejected": ["aaa"], "runs": 2, "minutes": 11.3});
    assert_eq!(line, want);
}
