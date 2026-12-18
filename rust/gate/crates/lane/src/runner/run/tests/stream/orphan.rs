// AN ATTEMPT ITS RUNNER LEFT, ADOPTED (477 T646, `orphan.rs`): the runner killed mid-gate - memguard's kill of lane-551's runner at
// 2026-12-16 14:24Z - is the lane's log cut where that runner died, after its early `fixup` and `owed` lines and before the
// attempt's `run` line, with a `start` line naming a pid no process holds, while the gate's own output ran to its end. The next
// runner's resume, or its poll, writes the attempt's end itself: its `run` line and the fix-up's ended line, the batch then
// awaiting its fix-up's commit as before.

use super::super::super::orphan;
use super::super::gate_wait::fake_gate;
use super::*;

// A pid no process holds: a `true` run and waited for.
fn dead_pid() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    child.wait().unwrap();
    child.id()
}

// A world whose batch's attempt 1 went red in `lib lint`, owed its fix-up early, and whose runner (`runner`) was then killed:
// the log cut before the attempt's `run` line, a `start` line of `runner` first. The world, its lane and the attempt's file.
fn killed_mid_gate(tag: &str, runner: u32) -> (World, String) {
    let w = streaming(tag, &phase("lint"));
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "run", "fixup"]
    );
    let lines = w.lane();
    let attempt = lines[4]["attempt"].as_str().unwrap().to_owned();
    let start = json!({"utc": "2026-12-16T14:16:00Z", "event": "start", "pid": runner, "why": "make lane-start"});
    let kept: String = std::iter::once(&start)
        .chain(&lines[..4])
        .map(|x| x.to_string() + "\n")
        .collect();
    std::fs::write(log::path(&w.common), kept).unwrap();
    (w, attempt)
}

// The lines the adoption wrote: the `run` line of `attempt` and the fix-up's ended line, the batch awaiting that fix-up's commit.
fn adopted(w: &World, attempt: &str, by: u32, code: i64) {
    let lines = w.lane();
    assert_eq!(
        w.events(),
        ["start", "batch", "carry", "fixup", "owed", "run", "fixup"]
    );
    let run = &lines[5];
    assert_eq!(run["attempt"], attempt);
    assert_eq!(run["n"], 1);
    assert_eq!(run["code"], code);
    assert_eq!(run["red"], json!(["lib lint"]));
    assert_eq!(run["adopted"], by);
    assert_eq!(lines[6]["repair"], "r1");
    assert_eq!(lines[6]["ended"], true);
    assert_eq!(lines[6]["units"], json!(["lib lint"]));
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert_eq!(open(w).state.to_string(), "awaiting its fix-up");
}

#[test]
fn a_runner_killed_mid_gate_leaves_an_attempt_the_next_runner_s_resume_ends_from_its_log() {
    let by = dead_pid();
    let (w, attempt) = killed_mid_gate("lane-orphan-resume", by);
    let l = lane_of(&w);
    let b = open(&w);
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    adopted(&w, &attempt, by, 2);
    // once adopted, nothing is left to adopt: the step waits for the fix-up's commit
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), 7);
}

#[test]
fn a_runner_killed_mid_gate_leaves_an_attempt_the_next_runner_s_poll_ends_from_its_log() {
    let by = dead_pid();
    let (w, attempt) = killed_mid_gate("lane-orphan-poll", by);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    adopted(&w, &attempt, by, 2);
}

#[test]
fn an_attempt_whose_gate_died_with_its_runner_is_adopted_with_no_exit_code() {
    let by = dead_pid();
    let (w, attempt) = killed_mid_gate("lane-orphan-no-end", by);
    std::fs::write(&attempt, "the gate's first lines\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    adopted(&w, &attempt, by, -1);
}

#[test]
fn an_attempt_whose_gate_still_runs_is_adopted_only_once_that_gate_ends() {
    let by = dead_pid();
    let (w, attempt) = killed_mid_gate("lane-orphan-running", by);
    std::fs::write(&attempt, "the gate's first lines\n").unwrap();
    let dir = git(&w.land(), &["rev-parse", "--absolute-git-dir"]);
    let gate = fake_gate(&w, &std::path::Path::new(&dir).join("gate.lock"));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), 5);
    drop(gate);
    assert_eq!(step(&l), Ok(true));
    adopted(&w, &attempt, by, -1);
}

#[test]
fn a_resume_leaves_an_attempt_whose_gate_still_runs_until_that_gate_ends() {
    let by = dead_pid();
    let (w, attempt) = killed_mid_gate("lane-orphan-resume-running", by);
    std::fs::write(&attempt, "the gate's first lines\n").unwrap();
    let dir = git(&w.land(), &["rev-parse", "--absolute-git-dir"]);
    let gate = fake_gate(&w, &std::path::Path::new(&dir).join("gate.lock"));
    let l = lane_of(&w);
    let b = open(&w);
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    assert_eq!(w.lane().len(), 5);
    drop(gate);
    assert_eq!(resume(&l, &b, &b.changes), Ok(()));
    adopted(&w, &attempt, by, -1);
}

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
        orphan::orphan(&lines, &b(&lines), me).map(|x| (x.1, x.2)),
        Some((1, false))
    );
    // a gate beside the review, an orphan till its `beside` line
    let beside = "/x/l7r-lane/attempts/lane-1.beside-1.fixup-abc.log";
    let lines = [start(1), batch.clone(), early(beside)];
    assert_eq!(
        orphan::orphan(&lines, &b(&lines), me).map(|x| (x.1, x.2)),
        Some((1, true))
    );
    let end = json!({"event": "beside", "batch": "lane-1", "attempt": beside});
    let lines = [start(1), batch.clone(), early(beside), end.clone()];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    // ... nor once a late red reply owes its fix-up again after that line (`fixup/late.rs`), its early line written anew
    let lines = [start(1), batch.clone(), early(beside), end, early(beside)];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    let run = json!({"event": "run", "batch": "lane-1", "attempt": own});
    let lines = [start(1), batch.clone(), early(own), run];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    let ended = json!({"event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "ended": true, "attempt": own});
    let lines = [start(1), batch.clone(), early(own), ended];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    // this runner's own attempt, another attempt's file, a line not early, or no start line read as pid 0
    let lines = [start(me), batch.clone(), early(own)];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    let lines = [
        start(1),
        batch.clone(),
        early("/x/l7r-lane/attempts/lane-1-2.log"),
    ];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    let late = json!({"event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "attempt": own});
    let lines = [start(1), batch.clone(), late];
    assert!(orphan::orphan(&lines, &b(&lines), me).is_none());
    let lines = [batch, early(own)];
    assert_eq!(orphan::orphan(&lines, &b(&lines), me).map(|x| x.1), Some(0));
}

#[test]
fn an_orphan_with_no_lane_tree_in_the_pool_is_left_for_a_later_poll() {
    let dir = l7r_shared::tempdir::TempDir::new("lane-orphan-no-tree");
    let common = dir.path().to_path_buf();
    for (event, fields) in [
        ("start", json!({"pid": dead_pid()})),
        ("batch", json!({"batch": "lane-1", "changes": []})),
        (
            "fixup",
            json!({"batch": "lane-1", "n": 1, "repair": "r1", "early": true, "attempt": "/x/lane-1-1.log"}),
        ),
    ] {
        log::append(&common, "t", event, &fields).unwrap();
    }
    let l = Lane {
        common: &common,
        now: &now,
        env: &quiet_env,
        moved: unmoved(),
    };
    let b = log::batches(&log::read(&common).to_vec()).pop().unwrap();
    assert_eq!(orphan::adopt(&l, &b, std::process::id()), Ok(false));
}

// A GATE BESIDE THE REVIEW (`orphan.rs`'s doc): its runner killed mid-gate, the log cut before the `beside` line - the next
// runner's poll writes that line, and the batch goes on by the review's road with no hand: the fix-up's commit, the reply, landed.
#[test]
fn a_runner_killed_mid_gate_beside_the_review_leaves_a_gate_the_next_poll_ends_and_the_batch_lands()
{
    let w = reviewed_streaming("lane-orphan-beside");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "fixup", "owed", "beside"]);
    let lines = w.lane();
    let by = dead_pid();
    let start = json!({"utc": "2026-12-16T14:16:00Z", "event": "start", "pid": by, "why": "make lane-start"});
    let kept: String = std::iter::once(&start)
        .chain(&lines[..4])
        .map(|x| x.to_string() + "\n")
        .collect();
    std::fs::write(log::path(&w.common), kept).unwrap();
    assert_eq!(step(&l), Ok(true));
    let after = w.lane();
    assert_eq!(after.len(), 6);
    let beside = &after[5];
    assert_eq!(beside["event"], "beside");
    assert_eq!(beside["adopted"], by);
    assert_eq!(beside["done"], 2);
    for k in ["batch", "n", "attempt", "t0", "head"] {
        assert_eq!(beside[k], lines[4][k], "{k}");
    }
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    assert_eq!(step(&l), Ok(false));
    fix_up(&w, "lane-1");
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert!(w
        .lane()
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"] == json!([one])));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
}
