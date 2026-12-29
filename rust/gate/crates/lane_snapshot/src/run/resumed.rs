// A resume that runs no attempt: the runner's build is behind the tree's tool, or its batch waits on develop or stopped on a stale snapshot.

use serde_json::json;

use crate::run::bare::{bare, sha, ID};
use crate::run::Lane;

// It writes no line and runs no attempt, so the batch stays open for the runner of the tree's build.
#[test]
fn a_resume_whose_runner_s_tool_moved_runs_nothing_and_leaves_the_batch_open() {
    let b = bare("lane-bring-resume");
    let one = sha("a");
    b.append("batch", &json!({"batch": ID, "changes": [one]}));
    let batch = crate::log::batches(&b.lines()).pop().unwrap();
    let asked = std::cell::Cell::new(0);
    let outran = |_: &Lane, id: &str| {
        assert_eq!(id, ID);
        asked.set(asked.get() + 1);
        Ok(true)
    };
    super::resumed(&b.lane(), &batch, &[one], &outran).unwrap();
    assert_eq!(asked.get(), 1);
    assert_eq!(b.events(), ["batch"]);
    assert!(crate::log::batches(&b.lines())[0].open());
}

// A repository held in memory, `develop` a commit past the snapshot `d` it gives, and its git common directory.
fn past_snapshot(tag: &str) -> (karo_gate_task_tree::told::Told, std::path::PathBuf, String) {
    use karo_gate_core::ci::fixtures::{commit, git};
    let told = karo_gate_task_tree::told::repo(tag);
    let d = git(&told, &["rev-parse", "HEAD"]);
    commit(&told, "a.txt", "a\n");
    git(&told, &["update-ref", "refs/heads/develop", "HEAD"]);
    let common = told.join(".git");
    (told, common, d)
}

// The lane's log with snapshot batch lane-1 frozen at `d`, one attempt run and its stop `event`, taken up again by a runner that is
// its tree's build: the batch as the resume left it.
fn taken_up(common: &std::path::Path, d: &str, event: &str, tip: &str) -> crate::log::Batch {
    let l = crate::run::bare::lane(common);
    let one = sha("a");
    let mode = crate::lines::MODE;
    let formed = json!({"batch": ID, "mode": mode, "snapshot": d, "changes": [one]});
    l.append("batch", &formed).unwrap();
    l.append(
        "run",
        &json!({"batch": ID, "n": 1, "set": [one], "code": 2}),
    )
    .unwrap();
    let stop = json!({"batch": ID, "n": 1, "frozen": d, "develop": tip, "rows": ["a row"], "state": "refused", "attempt": "at"});
    l.append(event, &stop).unwrap();
    let last = || crate::log::batches(&crate::log::read(common)).pop();
    super::resumed(&l, &last().unwrap(), &[one], &|_, _| Ok(false)).unwrap();
    last().unwrap()
}

// Catches a resume that runs the refused attempt again while its row waits on develop: at a tip already asked it writes nothing.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_resume_of_a_batch_that_waits_on_develop_runs_no_attempt() {
    let (told, common, d) = past_snapshot("lane-resume-waits");
    let tip = karo_gate_core::ci::fixtures::git(&told, &["rev-parse", "develop"]);
    let wait = crate::run::unowned::develop::WAIT;
    let b = taken_up(&common, &d, wait, &tip);
    assert!(b.open());
    assert_eq!(b.lines.len(), 3);
}

// Catches a snapshot run again that develop has moved past: the batch ends at the resume.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_resume_of_a_batch_stopped_on_a_stale_snapshot_ends_it() {
    let (_told, common, d) = past_snapshot("lane-resume-stale");
    let b = taken_up(&common, &d, "stale-stop", "");
    assert!(!b.open());
    let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
    assert_eq!(runs, 1);
}
