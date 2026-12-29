// The lane's log: its write, its reading of a torn line and the repairs open. The computed states are tested in
// `karo_lane::lane_log`.

use karo_gate_core::ci::fixtures::{commit, git, held_repo};
use serde_json::{json, Value};

use super::{append, path, pool, pool_holding, pool_lean, read, repairs_open, written};

const A: &str = "aaaaaaaaaa1111111111111111111111111111111";
const B: &str = "bbbbbbbbbb2222222222222222222222222222222";
const C: &str = "cccccccccc3333333333333333333333333333333";

fn done(utc: &str, detail: &str, commit: &str) -> Value {
    json!({"utc": utc, "event": "done", "tree": "/t", "detail": detail, "commit": commit, "handed_in": true})
}

// Catches a writer handed another's line: it was read back as the log's last, which a second thread may have written since.
#[test]
fn a_line_written_is_returned_as_it_was_written() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-log-written");
    let common = dir.path();
    let first = written(
        common,
        "2026-12-25T01:00:00Z",
        "move",
        &json!({"move": "a"}),
    )
    .unwrap();
    append(
        common,
        "2026-12-25T01:00:01Z",
        "move",
        &json!({"move": "b"}),
    )
    .unwrap();
    assert_eq!(first, read(common)[0]);
    let bare = written(common, "2026-12-25T01:00:02Z", "start", &Value::Null).unwrap();
    assert_eq!(bare, read(common)[2]);
    // nothing written: nothing returned
    std::fs::remove_file(path(common)).unwrap();
    std::fs::create_dir(path(common)).unwrap();
    assert!(written(common, "2026-12-25T01:00:03Z", "start", &Value::Null).is_none());
}

#[test]
fn a_line_is_appended_whole_and_a_torn_or_foreign_line_is_skipped_on_reading() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-log-append");
    let common = dir.path();
    assert!(read(common).is_empty());
    append(
        common,
        "2026-11-28T03:01:44Z",
        "run",
        &json!({"batch": "461-7", "n": 2, "code": 1}),
    )
    .unwrap();
    append(common, "2026-11-28T03:02:00Z", "start", &Value::Null).unwrap();
    let text = std::fs::read_to_string(path(common)).unwrap();
    assert!(text.ends_with("}\n"));
    std::fs::write(path(common), format!("{text}[1]\n{{\"utc\": \"torn")).unwrap();
    let lines = read(common);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["utc"], "2026-11-28T03:01:44Z");
    assert_eq!(lines[0]["event"], "run");
    assert_eq!(lines[0]["n"], 2);
    assert_eq!(
        lines[1],
        json!({"utc": "2026-11-28T03:02:00Z", "event": "start"})
    );
    // an event the data model does not name is refused, nothing written
    let bad = append(common, "t", "no-such-event", &json!({})).unwrap_err();
    assert!(bad.contains("no event no-such-event") && bad.contains("start, stop, batch"));
    // a common directory that is a file cannot hold the lane's
    let file = common.join("plain");
    std::fs::write(&file, "").unwrap();
    let err = append(&file, "t", "start", &json!({})).unwrap_err();
    assert!(err.starts_with("lane: ") && err.contains("karo-lane/lane.jsonl"));
}

// The repairs open are the queue's reader's: an entry filed and ejected is open, listed once however many `eject` lines name it,
// until a done line answers it by `repair_of`; an entry no `eject` line names is not yet open.
#[test]
fn a_repair_is_open_until_a_hand_in_names_it_and_is_listed_once() {
    let dir = karo_gate_core::ci::fixtures::no_repo("lane-log-repairs");
    let common = dir.path();
    for (change, task) in [(A, "T01"), (B, "T02"), (C, "T03")] {
        let entry = crate::repairs::Entry {
            feature: "461-landing-lane".into(),
            tasks: vec![task.into()],
            kind: "fix".into(),
            ejected: vec![change.into()],
            batch: "461-1".into(),
            why: "red".into(),
            units: Vec::new(),
            attempt: "a.log".into(),
        };
        let id = crate::repairs::file(common, "t1", &entry).unwrap();
        // C's entry is filed, its `eject` line never written (a runner killed between them)
        for _ in 0..usize::from(change != C) * 2 {
            let fields = json!({"batch": "461-1", "change": change, "repair": id});
            append(common, "t1", "eject", &fields).unwrap();
        }
    }
    assert_eq!(repairs_open(common), ["r1", "r2"]);
    let mut answer = done("t0", "461 T01", A);
    answer["repair_of"] = json!("r1");
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        format!("{answer}\n"),
    )
    .unwrap();
    assert_eq!(repairs_open(common), ["r2"]);
}

// A hand-in is landed on a rev that holds its commit or ticks its every task, and not once ejected; one ejected whose repair the
// rev holds is read by that repair.
#[test]
fn a_hand_in_is_landed_by_its_commit_its_ticks_or_its_repair_s_commit() {
    let dir = held_repo("lane-log-landed");
    let root = dir.path();
    karo_gate_core::ci::fixtures::tasks(root, "specs/open/features/461-x", &["T02 open"]);
    karo_gate_core::ci::fixtures::tasks_done(root, "specs/open/features/461-x", &["T01 ticked"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "c"]);
    karo_gate_core::ci::fixtures::tasks(root, "specs/open/features/462-y", &["T01 open"]);
    karo_gate_core::ci::fixtures::tasks_done(root, "specs/open/features/462-y", &["T02 ticked"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "c"]);
    let held = git(root, &["rev-parse", "HEAD"]);
    // a task of another feature is read by that feature's own tick
    let pool = [
        done("t1", "461 T02", &held),
        done("t2", "461 T01", A),
        done("t3", "461 T01,T02", B),
        done("t4", "461 T02", C),
        done("t5", "461 T01,462:T02", "e"),
        // no hex digit: `held_by` takes a prefix, and "f" would be held where the scratch commit's sha began with it
        done("t6", "461 T01,462:T01", "unheld"),
    ];
    let hand_ins = super::hand_ins(&pool);
    let landed = |log: &[Value]| super::landed_on(root, "HEAD", &hand_ins, log);
    assert_eq!(
        landed(&[]),
        [held.clone(), A.to_owned(), "e".to_owned()].into()
    );
    let eject =
        |change: &str, repair: &str| json!({"event": "eject", "change": change, "repair": repair});
    let lane = [eject(A, "r1"), eject(B, "r2"), eject(C, "")];
    assert_eq!(landed(&lane), [held.clone(), "e".to_owned()].into());

    let mut answers = pool.to_vec();
    for (r, commit) in [("r1", held.as_str()), ("r2", "d"), ("r3", "e")] {
        answers.push(json!({"event": "done", "repair_of": r, "commit": commit}));
    }
    let repaired = super::Repaired::of(&hand_ins, &lane, &answers);
    assert_eq!(repaired.commits(), [held.as_str(), "d"]);
    let by: Vec<(String, String)> = repaired.on(&[held].into()).into_iter().collect();
    assert_eq!(by, [(A.to_owned(), "r1".to_owned())]);
}

#[test]
fn a_batch_s_flaky_lines_are_listed_and_its_suites_counted_once() {
    assert_eq!(super::flaky_rows(&[]), "");
    assert_eq!(super::flaky_said(&[json!({"event": "run"})]), "");
    let lines = [
        json!({"event": "flaky", "n": 1, "suites": ["a", "b"], "again": true, "logs": ["/l/a", "/l/b"]}),
        json!({"event": "flaky", "n": 2, "suites": ["a"]}),
    ];
    assert_eq!(
        super::flaky_rows(&lines),
        "  flaky at attempt 1: a, b green alone, the set run again (kept: /l/a, /l/b)\n  flaky at attempt 2: a green alone (no kept log)\n"
    );
    assert_eq!(
        super::flaky_said(&lines),
        "; 2 suite(s) flaky, green alone: a, b (make lane names the kept logs)"
    );
}

// The pool's log is read as the lane's is.
#[test]
fn the_pool_s_log_is_read_from_the_common_directory() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-log-pool");
    assert!(super::pool(dir.path()).is_empty());
    let line = done("t1", "461 T01", A);
    let file = dir.path().join(karo_text::names::POOL_LOG);
    std::fs::write(file, format!("{line}\n")).unwrap();
    assert_eq!(super::pool(dir.path()).to_vec(), [line]);
}

// The lean reading of the pool's log is the whole one less `built_on`, and no more is left out of it.
#[test]
fn the_pool_s_lean_reading_leaves_out_built_on_alone() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-pool-lean");
    let common = dir.path();
    assert!(pool_holding(common, &["\"done\""]).is_empty());
    let plain = done("2026-12-24T03:00:00Z", "461 T01", A);
    let mut long = done("2026-12-24T03:01:00Z", "461 T02", B);
    long["built_on"] = json!([A, C]);
    let log = common.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{plain}\n[1]\n{long}\n{{\"utc\": \"torn")).unwrap();
    let mut whole = pool(common).to_vec();
    assert_eq!(whole[1]["built_on"], json!([A, C]));
    whole[1].as_object_mut().unwrap().shift_remove("built_on");
    assert_eq!(pool_lean(common), whole);
    // only a line holding a token is read, the unended last one too
    assert_eq!(pool_holding(common, &["461 T02", "461 T03"]), whole[1..]);
    let file = common.join(karo_text::names::POOL_LOG);
    let full = super::holding(&file, &["461 T02", "461 T03"]);
    assert_eq!(full.len(), whole.len() - 1);
    assert!(full[0]["built_on"].is_array(), "the lists too");
    let log = common.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{long}\n{plain}")).unwrap();
    assert_eq!(pool_holding(common, &["461 T01"]), [plain]);
}
