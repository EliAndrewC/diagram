//! A batch's change that needs no run (feature 461 T77, T79): one a later hand-in of its task superseded while its batch stood open,
//! dropped at the resume, the next batch taking the newer hand-in (462 T278's batch 462-2, 2026-11-28: the resume ran 0075e5fa37 again
//! after cf6a3887ee was handed in over it); and one whose every task `origin/main` already ticks, read as landed with no run and no
//! repair (attempt 4 of 462-2 refused `T278 is already ticked` and the lane ejected it as repair r2).

use super::*;

/// A first-pass refusal naming no change of the batch: the runner stops with the batch open, as 462-2's first attempt did.
const HOLD: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  another landing holds the clone's lock (pid 42)\n";

/// Batch lane-1 of `one` formed and left open by a refusal naming no change, the refusal then answered.
fn stopped_open(w: &World) {
    std::fs::write(w.common.join("refuse"), HOLD).unwrap();
    let err = step(&lane_of(w)).unwrap_err();
    assert!(err.contains("a row naming no change"), "{err}");
    std::fs::remove_file(w.common.join("refuse")).unwrap();
}

/// `task` ticked on `origin/main` by hand, its hand-in's commit not carried (a landing from another commit, as T278's closing half).
fn ticked_by_hand(w: &World, task: &str) {
    let file = w.clone.join("specs/461-x/tasks.md");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replace(&format!("- [ ] {task} "), &format!("- [x] {task} ")),
    )
    .unwrap();
    git(&w.clone, &["commit", "-qam", "461-x: ticked by hand"]);
    git(&w.clone, &["push", "-q", "origin", "HEAD:main"]);
}

/// How long a bounded step may run: a GUESS knob, several times the slowest halving test under a loaded coverage run (25.2 s, batch
/// 461-4's attempt 1, 2026-11-28).
const STEP_BOUND: std::time::Duration = std::time::Duration::from_secs(180);

/// The step run on a thread of its own, its answer awaited at most [`STEP_BOUND`] - so a step that never ends fails the test rather
/// than hangs the gate (repair r5 of 461 T77/T79: a halving's set read landed and never told the halving was asked again forever, and
/// batch 461-4's coverage run hung 4 h 32 min). The thread left behind ends with the world's directory, its next git failing.
fn bounded_step(w: &World) -> Result<bool, String> {
    let common = w.common.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        tx.send(step(&Lane {
            common: &common,
            now: &now,
            env: &no_env,
            moved: super::unmoved(),
        }))
    });
    rx.recv_timeout(STEP_BOUND).expect("the step never ended")
}

fn ended(w: &World, batch: &str) -> Value {
    w.lane()
        .into_iter()
        .rev()
        .find(|x| x["event"] == "landed" && x["batch"] == batch)
        .unwrap()
}

/// 461 T77: the resume drops the change a later hand-in of its task superseded - the batch it alone held ends with nothing landed and
/// no run of its own - and the next step forms the next batch of the newer hand-in, which lands.
#[test]
fn a_resumed_batch_drops_a_change_a_later_hand_in_superseded_and_the_next_batch_takes_the_newer() {
    let w = world("lane-run-superseded");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    stopped_open(&w);
    let two = w.hand_in("461", "T01", "a2.txt", "a2\n");
    let l = lane_of(&w);
    let b = open(&w);
    let left = crate::runner::remaining(&b, &std::collections::BTreeSet::new());
    assert_eq!(left, [one.clone()]);
    resume(&l, &b, &left).unwrap();
    let end = ended(&w, "lane-1");
    assert_eq!(end["landed"], json!([]));
    assert_eq!(end["runs"], 1);
    assert_eq!(step(&l), Ok(true));
    let next = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "batch" && x["batch"] == "lane-2")
        .unwrap();
    assert_eq!(next["changes"], json!([two]));
    assert_eq!(ended(&w, "lane-2")["landed"], json!([two]));
    assert_eq!(w.origin_holds("a2.txt"), "a2");
    let held = git(
        &w.clone,
        &["ls-tree", "--name-only", "origin/main", "a.txt"],
    );
    assert_eq!(held, "");
    assert!(repairs::read(&w.common).is_empty());
}

/// 461 T79, the resume: a change whose every task `origin/main` ticks is read as landed - no carry, no run, no repair entry, its done
/// ref deleted as a landed change's is - and the batch closes, so the Stop rule holds nothing.
#[test]
fn a_resumed_change_whose_tasks_origin_main_ticks_is_read_as_landed_with_no_run_and_no_repair() {
    let w = world("lane-run-ticked");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    stopped_open(&w);
    ticked_by_hand(&w, "T01");
    let l = lane_of(&w);
    let b = open(&w);
    let before = w.lane().len();
    resume(
        &l,
        &b,
        &crate::runner::remaining(&b, &std::collections::BTreeSet::new()),
    )
    .unwrap();
    let after: Vec<String> = w.lane()[before..]
        .iter()
        .map(|x| x["event"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(after, ["landed", "owed"]);
    assert_eq!(ended(&w, "lane-1")["landed"], json!([one]));
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(w.refs(), "");
    assert_eq!(l7r_shared::lane_wake::holds_at(&w.common, true), None);
}

/// 461 T79, the step: a waiting hand-in whose every task `origin/main` ticks forms no batch (read as landed) and `make lane-wait`
/// waits on none, its done ref deleted so the Stop rule (which asks no rev) holds nothing; one task of a bundle still
/// open on `origin/main` still forms one.
#[test]
fn a_waiting_hand_in_whose_tasks_origin_main_ticks_forms_no_batch() {
    let w = world("lane-run-ticked-step");
    w.hand_in("461", "T01", "a.txt", "a\n");
    ticked_by_hand(&w, "T01");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert!(w.lane().is_empty());
    assert!(crate::wake::waiting_on(&w.common).is_empty());
    // its done ref deleted, so the Stop rule, which asks no rev, holds no waiting hand-in
    assert_eq!(w.refs(), "");
    assert_eq!(l7r_shared::lane_wake::holds_at(&w.common, true), None);

    let w = world("lane-run-ticked-bundle");
    let tree = w.dir.path().join("bundle");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            "origin/main",
        ],
    );
    put(&tree, "b.txt", "b\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "461 T01,T02: work"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/l7r/done/461-T01", &sha]);
    let line = json!({"utc": "2026-11-28T00:00:01Z", "event": "done", "handed_in": true, "detail": "461 T01,T02", "commit": sha});
    std::fs::write(
        w.common.join(l7r_shared::builder_queue::LOG),
        format!("{line}\n"),
    )
    .unwrap();
    ticked_by_hand(&w, "T01");
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(w.lane()[0]["changes"], json!([sha]));
}

/// 461 T79, a halving: a set whose every task `origin/main` ticks by the time it is to run is dropped with no run - the halving told,
/// so it never asks that set again - and its sibling runs on its own (here red, so ejected `red` after its own run, never `inferred`).
#[test]
fn a_halving_s_set_whose_tasks_were_ticked_mid_batch_is_dropped_and_its_sibling_runs() {
    let w = world("lane-run-ticked-halving");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(w.common.join("red"), "").unwrap();
    std::fs::write(w.common.join("tick"), "T01").unwrap();
    assert_eq!(bounded_step(&w), Ok(true));
    assert_eq!(
        w.events(),
        [
            "batch",
            "carry",
            "run",
            "attribute",
            "carry",
            "run",
            "eject",
            "owed",
            "landed",
            "owed"
        ]
    );
    let lines = w.lane();
    assert_eq!(lines[5]["set"], json!([&two[..10]]));
    assert_eq!(lines[6]["why"], "red");
    assert_eq!(lines[8]["landed"], json!([one]));
    assert_eq!(lines[8]["ejected"], json!([two]));
    assert_eq!(lines[8]["runs"], 2);
}

/// Repair r11 of 461 T77/T79: a change ticked mid-batch is read landed where a halving's set first holds it, and the halving - its
/// set red for the sibling's run - asks for it again alone: dropped there, and on the `landed` line once.
#[test]
fn a_change_read_landed_beside_a_red_sibling_is_on_the_landed_line_once() {
    let w = world("lane-run-ticked-once");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let rest = [
        w.hand_in("461", "T02", "b.txt", "b\n"),
        w.hand_in("461", "T03", "c.txt", "c\n"),
        w.hand_in("461", "T04", "d.txt", "d\n"),
    ];
    std::fs::write(w.common.join("red"), "").unwrap();
    std::fs::write(w.common.join("tick"), "T01").unwrap();
    assert_eq!(bounded_step(&w), Ok(true));
    let end = ended(&w, "lane-1");
    assert_eq!(end["landed"], json!([one]));
    let mut ejected: Vec<String> = serde_json::from_value(end["ejected"].clone()).unwrap();
    ejected.sort();
    let mut all = rest.to_vec();
    all.sort();
    assert_eq!(ejected, all);
}

/// Feature 461-x's boxes as `origin/main` holds them: `tasks.md` and the tick's archive, `tasks-done.md`.
pub(super) fn main_boxes(w: &World) -> String {
    let tasks = w.origin_holds("specs/461-x/tasks.md");
    let done = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.clone)
            .args(["show", "origin/main:specs/461-x/tasks-done.md"]),
    )
    .unwrap();
    format!("{tasks}\n{}", String::from_utf8_lossy(&done.stdout))
}

/// 461 T235, the step: a waiting hand-in whose COMMIT `origin/main` holds by another route (a hand push), its task still open there,
/// is ticked on main by the landing's tick - no batch, no gate - and its done ref deleted; read landed before, it was never ticked.
#[test]
fn a_waiting_hand_in_main_holds_by_a_hand_push_is_ticked_on_main_with_no_batch() {
    let w = world("lane-run-hand-pushed");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
    assert!(boxes.contains("- [ ] T02 two"), "{boxes}");
    assert!(
        !w.events().contains(&"batch".to_owned()),
        "{:?}",
        w.events()
    );
    assert_eq!(w.refs(), "");
}

/// 461 T247: a measurement's hand-in main holds by another route ticks only what its `Completes:` line names and no `Leaves open:`
/// line keeps open - 22a0b96ac6's shape: T198 left open, T202 named on both lines (its trace done, its rerun open) - so neither
/// ticked, where the done ref's task list ticked both (336b688000); a later step then brings no tree for them.
#[test]
fn a_measurement_main_holds_by_another_route_ticks_only_what_it_completes() {
    let w = world("lane-run-hand-pushed-completes");
    let message = "461 T01,T02,T03: read\n\nCompletes: T03; T02's trace is done.\nLeaves open: T01 and T02's reruns - filed as 461 T04.\n\nDecisions: none";
    let one = w.hand_in_saying("461", "T01,T02,T03", ("a.txt", "a\n"), message);
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = main_boxes(&w);
    assert!(boxes.contains("- [x] T03 three"), "{boxes}");
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
    assert!(boxes.contains("- [ ] T02 two"), "{boxes}");
    assert_eq!(w.refs(), "");
    let lines = w.lane().len();
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(w.lane().len(), lines);
}

/// 461 T235: a tick the lane cannot make (a hand-in naming a task with no box) is ONE `owed` line naming `make tick`, its done ref
/// deleted all the same (main holds the work), and a later step says nothing again.
#[test]
fn a_hand_pushed_hand_in_whose_tick_is_refused_is_one_owed_line() {
    let w = world("lane-run-hand-pushed-refused");
    let one = w.hand_in("461", "T09", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    let owed: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains("461 T09") && said.contains("make tick"),
        "{said}"
    );
    assert_eq!(w.refs(), "");
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), 1);
}

/// 461 T235, the resume: an open batch's change whose commit reached `origin/main` by a hand push while it stood is landed with no
/// run, as before - and now ticked on main.
#[test]
fn a_resumed_change_main_holds_by_a_hand_push_is_ticked_on_main_with_no_run() {
    let w = world("lane-run-hand-pushed-resume");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    stopped_open(&w);
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let l = lane_of(&w);
    let b = open(&w);
    resume(
        &l,
        &b,
        &crate::runner::remaining(&b, &std::collections::BTreeSet::new()),
    )
    .unwrap();
    assert_eq!(ended(&w, "lane-1")["landed"], json!([one]));
    assert_eq!(ended(&w, "lane-1")["runs"], 1);
    let boxes = main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
    assert_eq!(w.refs(), "");
}

/// RED FIRST (463 T155, step 9's unit B2h): a two-task hand-in kept on its handout's task branch (D5), no done ref beside it, is
/// batched and landed as one under its done refs is, and the batch's end deletes the branch.
#[test]
fn a_hand_in_kept_on_a_task_branch_is_batched_landed_and_its_branch_deleted() {
    let w = world("lane-run-branch");
    let sha = w.hand_in("461", "T01,T02", "a.txt", "a\n");
    for t in ["T01", "T02"] {
        git(
            &w.clone,
            &["update-ref", "-d", &format!("refs/l7r/done/461-{t}")],
        );
    }
    git(
        &w.clone,
        &["update-ref", "refs/heads/task/461-T01+T02", &sha],
    );
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(lines[0]["changes"], json!([sha]));
    assert!(
        w.events().contains(&"landed".to_owned()),
        "{:?}",
        w.events()
    );
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/heads/task/"]), "");
}
