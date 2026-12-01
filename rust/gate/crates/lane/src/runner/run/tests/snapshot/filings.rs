//! A DEVELOP AHEAD OF MAIN BY FILINGS ALONE (464 T159): `make file-staged` commits and take-main merges reach `develop` with no
//! hand-in beside them; the snapshot step forms no batch from them (its changes are hand-ins), so before T159 the runner idled out
//! with develop six commits ahead of main (lane runner pid 1993820, 01:57:20Z 2026-12-01). Such a develop is fast-forwarded onto
//! main as a filings batch: no gate, no tier review, no tick.

use super::*;
use crate::runner::run::snapshot::{FILINGS, MODE};

impl World {
    /// A coordinator's filing on `develop`: `file` written in one commit there, `staging` and `develop` moved to it, no hand-in.
    fn filing(&self, file: &str, text: &str) -> String {
        let tree = self
            .dir
            .path()
            .join(format!("f-{}", file.replace('/', "-")));
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        put(&tree, file, text);
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "file-staged: a filing"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }
}

#[test]
fn a_develop_ahead_of_main_by_filings_alone_is_fast_forwarded_onto_main_as_a_filings_batch() {
    let w = world("lane-snapshot-filings");
    w.staged();
    w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    let tip = w.filing("specs/464-z/plan.md", "# plan\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(w.origin_holds("specs/464-z/plan.md"), "# plan");
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), tip);
    let b = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(b.lines[0]["mode"], MODE);
    assert_eq!(b.lines[0][FILINGS], json!(2));
    assert!(b.changes.is_empty());
    assert!(!b.open(), "{:?}", b.lines);
    // no gate ran: no `run` line
    assert!(!w.events().contains(&"run".to_owned()), "{:?}", w.events());
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("2 filing commit(s)"), "{owed:?}");
    // main holds develop now: nothing more to do
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
}

#[test]
fn a_develop_ahead_by_engine_code_with_no_hand_in_is_said_once_an_hour_and_not_pushed() {
    let w = world("lane-snapshot-filings-engine");
    w.staged();
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let l = lane_of(&w);
    // held: the idle clock held too (464 T162), said once within the hour
    assert_eq!(step(&l), Ok(true));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), main);
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("rust/x/src/lib.rs"), "{owed:?}");
    assert!(log::batches(&w.lane()).is_empty());
}

#[test]
fn a_develop_of_filings_that_does_not_hold_main_waits_for_staging_to_take_it() {
    let w = world("lane-snapshot-filings-behind");
    w.staged();
    w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    // main moved by another route since staging took it
    let other = w.dir.path().join("other");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
            "origin/main",
        ],
    );
    put(&other, "o.txt", "o\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "elsewhere"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert!(w.lane().is_empty(), "{:?}", w.lane());
}

#[test]
fn a_filings_push_that_fails_ends_its_batch_said_once_and_the_mirror_is_refreshed_after_one_that_goes(
) {
    let w = world("lane-snapshot-filings-push");
    w.staged();
    let tip = w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    // origin refuses every push
    let hook = w.dir.path().join("origin.git/hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho refused by origin >&2\nexit 1\n").unwrap();
    let chmod = |p: &std::path::Path| {
        std::process::Command::new("chmod")
            .arg("+x")
            .arg(p)
            .status()
            .unwrap()
    };
    chmod(&hook);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let landed = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert!(landed["why"].is_string(), "{landed}");
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("was refused or failed"), "{owed:?}");
    // the same tip is not pushed again every poll - held, the idle clock with it (464 T162)
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.owed().len(), 1);
    // the next filing is a new tip: pushed, and the mirror refreshed by the clone's own script
    std::fs::remove_file(&hook).unwrap();
    put(&w.clone, "scripts/sync-with-main.sh", "#!/bin/sh\nexit 0\n");
    chmod(&w.clone.join("scripts/sync-with-main.sh"));
    let next = w.filing("specs/464-z/plan.md", "# plan\n");
    assert_ne!(next, tip);
    assert_eq!(step(&l), Ok(true));
    let landed = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "landed")
        .last()
        .unwrap();
    assert_eq!(landed["mirror"], true, "{landed}");
    assert_eq!(landed[FILINGS], json!(2));
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), next);
}

#[test]
fn a_develop_ahead_by_an_integrate_repair_with_no_hand_in_is_said_once_an_hour_and_not_pushed() {
    let w = world("lane-snapshot-filings-repair");
    w.staged();
    let sha = w.filing("a.txt", "a\n");
    let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "base": "staged", "repair_of": "r1", "detail": "461 T01", "commit": sha});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("integrate repair"), "{owed:?}");
    assert!(owed[0].contains("the next hand-in's batch"), "{owed:?}");
    assert!(log::batches(&w.lane()).is_empty());
}

/// 464 T162: a develop held ahead of main (an integrate repair, or engine code, with no hand-in) holds the runner's idle clock - the
/// step answers true, so the runner stays up while develop stands there - and is said again once [`HOLD_WAIT_S`] has passed since
/// its last saying, never each poll: before, it was said once and the runner idled out with develop ahead (found by 464 T159).
#[test]
fn a_develop_held_ahead_of_main_holds_the_idle_clock_and_is_said_again_each_hold_wait() {
    use crate::runner::run::snapshot::HOLD_WAIT_S;
    use std::cell::Cell;
    let w = world("lane-snapshot-filings-again");
    w.staged();
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let t = Cell::new(1000.0);
    let clock = || t.get();
    let l = lane_at(&w, &clock);
    assert_eq!(step(&l), Ok(true));
    t.set(1000.0 + HOLD_WAIT_S - 1.0);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    t.set(1000.0 + HOLD_WAIT_S);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 2, "{owed:?}");
    assert!(owed[1].contains("rust/x/src/lib.rs"), "{owed:?}");
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), main);
    assert!(log::batches(&w.lane()).is_empty());
}
