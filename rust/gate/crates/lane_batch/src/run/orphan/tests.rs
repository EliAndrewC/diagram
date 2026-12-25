// An attempt its runner left, adopted from the log and the attempt's file alone: no repository and no gate. How the tree is found
// and its lock read is tested end to end in `rust/gate/crates/lane_snapshot/src/run/tests/stream/e2e.rs`.

use l7r_base::tempdir::TempDir;

use super::super::fixup::tests::{entry, lane, of};
use super::*;

const RED: &str = "lib/a.txt - lines no test reaches: 3\nGATE FAILED: rust\n";

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn an_attempt_s_code_is_its_own_end_s_and_none_while_a_gate_still_holds_the_tree() {
    for held in [true, false] {
        assert_eq!(code(RED, held), Some(2));
        assert_eq!(
            code("\x1b[1mmake: *** [land] Error 1\x1b[0m\n", held),
            Some(2)
        );
        assert_eq!(code("gate green in 4 minutes\n", held), Some(0));
    }
    let running = "the gate's first lines\n";
    assert_eq!(code(running, true), None);
    assert_eq!(code(running, false), Some(-1));
}

// Batch `lane-9`'s attempt, left by a dead runner, its file at `name` holding `text`: the batch and its early line.
fn left(l: &Lane, name: &str, text: &str) -> (Batch, Value) {
    let at = l.common.join(name);
    std::fs::write(&at, text).unwrap();
    let r = entry(l.common, &["lib lint"]);
    l.append("start", &json!({"pid": 1})).unwrap();
    l.append(
        "batch",
        &json!({"batch": "lane-9", "changes": ["1111111111aa"]}),
    )
    .unwrap();
    let early = json!({"batch": "lane-9", "n": 1, "repair": r, "base": "b0", "ref": "refs/l7r/batch/lane-9", "units": ["lib lint"],
        "carried": ["1111111111aa"], "early": true, "attempt": at, "t0": "2026-12-16T14:16:00.000Z"});
    l.append(fixup::KIND, &early).unwrap();
    let lines = log::read(l.common).to_vec();
    let b = log::batches(&lines).pop().unwrap();
    let (line, by, _) = orphan(&lines, &b, std::process::id()).unwrap();
    assert_eq!(by, 1);
    (b, line)
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn a_dead_runner_s_attempt_is_ended_from_its_file_its_fix_up_s_ended_line_after_its_run_line() {
    for (text, held, code) in [(RED, true, 2), ("first lines\n", false, -1)] {
        let t = TempDir::new("lane-orphan-run");
        let l = lane(t.path());
        let (b, line) = left(&l, "lane-9-1.log", text);
        assert_eq!(take(&l, &b, (t.path(), held), (&line, 1, false)), Ok(true));
        let runs = of(t.path(), "run");
        assert_eq!(runs.len(), 1);
        assert_eq!(
            (&runs[0]["code"], &runs[0]["adopted"], &runs[0]["n"]),
            (&json!(code), &json!(1), &json!(1))
        );
        assert_eq!(runs[0]["attempt"], line["attempt"]);
        assert_eq!(runs[0]["set"], json!(["1111111111"]));
        let red = if code == 2 {
            json!(["lib/a.txt cover-run"])
        } else {
            json!([])
        };
        assert_eq!(runs[0]["red"], red);
        let asked = of(t.path(), fixup::KIND);
        assert_eq!(asked.len(), 2);
        assert_eq!(
            (&asked[1]["ended"], &asked[1]["repair"]),
            (&json!(true), &json!("r1"))
        );
        let b = log::batches(&log::read(t.path())).pop().unwrap();
        assert_eq!(b.state.to_string(), "awaiting its fix-up");
        // once adopted, nothing is left to adopt
        assert_eq!(adopt(&l, &b, std::process::id()), Ok(false));
    }
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn an_attempt_whose_gate_still_holds_the_tree_is_left_for_a_later_poll() {
    let t = TempDir::new("lane-orphan-held");
    let l = lane(t.path());
    let (b, line) = left(&l, "lane-9-1.log", "first lines\n");
    let before = log::read(t.path()).len();
    assert_eq!(take(&l, &b, (t.path(), true), (&line, 1, false)), Ok(false));
    assert_eq!(log::read(t.path()).len(), before);
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn a_gate_beside_the_review_is_ended_by_its_beside_line_alone() {
    let t = TempDir::new("lane-orphan-beside-line");
    let l = lane(t.path());
    let (b, line) = left(&l, "lane-9.beside-1.log", "first lines\ngate green\n");
    let before = log::read(t.path()).len();
    assert_eq!(take(&l, &b, (t.path(), false), (&line, 1, true)), Ok(true));
    let after = log::read(t.path());
    assert_eq!(after.len(), before + 1);
    let end = after.last().unwrap();
    assert_eq!(
        (&end["event"], &end["done"], &end["adopted"]),
        (&json!(BESIDE), &json!(0), &json!(1))
    );
    for k in ["batch", "n", "attempt", "t0"] {
        assert_eq!(end[k], line[k], "{k}");
    }
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn an_attempt_of_this_runner_or_none_early_or_of_another_file_is_no_orphan() {
    let me = std::process::id();
    let b = |lines: &[Value]| log::batches(lines).pop().unwrap();
    let start = |pid: u32| json!({"event": "start", "pid": pid});
    let early = |attempt: &str| json!({"event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "early": true, "attempt": attempt});
    let batch = json!({"event": "batch", "batch": "lane-1", "changes": []});
    let own = "/x/l7r-lane/attempts/lane-1-1.log";
    // a dead runner's early line: an orphan, and none once the attempt's `run` line or the repair's ended line follows
    let lines = [start(1), batch.clone(), early(own)];
    assert_eq!(
        orphan(&lines, &b(&lines), me).map(|x| (x.1, x.2)),
        Some((1, false))
    );
    // a gate beside the review, an orphan till its `beside` line
    let beside = "/x/l7r-lane/attempts/lane-1.beside-1.fixup-abc.log";
    let lines = [start(1), batch.clone(), early(beside)];
    assert_eq!(
        orphan(&lines, &b(&lines), me).map(|x| (x.1, x.2)),
        Some((1, true))
    );
    let end = json!({"event": "beside", "batch": "lane-1", "attempt": beside});
    let lines = [start(1), batch.clone(), early(beside), end.clone()];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    // ... nor once a late red reply owes its fix-up again after that line (`fixup/late.rs`), its early line written anew
    let lines = [start(1), batch.clone(), early(beside), end, early(beside)];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    let run = json!({"event": "run", "batch": "lane-1", "attempt": own});
    let lines = [start(1), batch.clone(), early(own), run];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    let ended = json!({"event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "ended": true, "attempt": own});
    let lines = [start(1), batch.clone(), early(own), ended];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    // this runner's own attempt, another attempt's file, a line not early, or no start line read as pid 0
    let lines = [start(me), batch.clone(), early(own)];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    let lines = [
        start(1),
        batch.clone(),
        early("/x/l7r-lane/attempts/lane-1-2.log"),
    ];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    let late = json!({"event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "attempt": own});
    let lines = [start(1), batch.clone(), late];
    assert!(orphan(&lines, &b(&lines), me).is_none());
    let lines = [batch, early(own)];
    assert_eq!(orphan(&lines, &b(&lines), me).map(|x| x.1), Some(0));
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.left_attempt_ended_from_its_log.
#[test]
fn an_orphan_with_no_lane_tree_in_the_pool_is_left_for_a_later_poll() {
    let t = TempDir::new("lane-orphan-no-tree");
    let l = lane(t.path());
    let (b, _) = left(&l, "lane-9-1.log", RED);
    assert_eq!(adopt(&l, &b, std::process::id()), Ok(false));
}
