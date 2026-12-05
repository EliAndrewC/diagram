//! A DEVELOP AHEAD OF MAIN BY FILINGS ALONE (464 T159): `make file-staged` commits and take-main merges reach `develop` with no
//! hand-in beside them; the snapshot step forms no batch from them (its changes are hand-ins), so before T159 the runner idled out
//! with develop six commits ahead of main (lane runner pid 1993820, 01:57:20Z 2026-12-01). Such a develop is fast-forwarded onto
//! main as a filings batch: no gate, no tier review, no tick.

use super::*;
use crate::runner::run::snapshot::{FILINGS, MODE};

impl World {
    /// A coordinator's filing on `develop`: `file` written in one commit there, `staging` and `develop` moved to it, no hand-in.
    pub(super) fn filing(&self, file: &str, text: &str) -> String {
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
    w.tier_moved(&tip, &tip, false);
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
    // 468 T129: a fast-forward of filings owes the session nothing
    let said = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert_eq!(said["info"], true, "{said}");
    // main holds develop now: nothing more to do
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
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
    w.tier_moved(&tip, &tip, false);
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
    w.tier_moved(&next, &next, false);
    assert_ne!(next, tip);
    assert_eq!(step(&l), Ok(true));
    let landed = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "landed")
        .next_back()
        .unwrap();
    assert_eq!(landed["mirror"], true, "{landed}");
    assert_eq!(landed[FILINGS], json!(2));
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), next);
}

/// 464 T166 (lane-45's f81): a runner whose tree's tool moved forms no filings batch either - it names the move and leaves develop
/// ahead for the tree's own build, as it forms no batch of hand-ins (461 T153).
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_filings_batch() {
    let w = super::super::outrun::stamped(
        "lane-snapshot-filings-outrun",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.staged();
    let tip = w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    w.tier_moved(&tip, &tip, false);
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &super::super::outrun::old,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(false), "{:?}", w.lane());
    assert!(log::batches(&w.lane()).is_empty(), "{:?}", w.lane());
    assert!(moved.take().is_some());
}

/// 463 T052, the develop branch layout (`super::super::layout`): a develop ahead of main by filings alone is fetched, read and
/// pushed from the coordinator's tree, a linked worktree, and the mirror refreshed by the script there - not in the main checkout.
#[test]
fn in_the_new_layout_a_filings_batch_is_pushed_and_its_mirror_refreshed_from_the_coordinator_s_tree(
) {
    let w = world("lane-snapshot-filings-layout");
    super::super::layout::mirror_recorded(&w);
    w.staged();
    let coordinator = super::super::layout::coordinated_staged(&w);
    let tip = w.filing("specs/464-z/plan.md", "# plan\n");
    w.tier_moved(&tip, &tip, false);
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    assert_eq!(git(&coordinator, &["rev-parse", "origin/main"]), tip);
    let landed = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["mirror"], true, "{landed}");
    assert_eq!(
        super::super::layout::mirrored_in(&w),
        coordinator.canonicalize().unwrap()
    );
}

impl World {
    /// The correctness tier's `moved` line (`crate::snapshot`'s step 4): `develop` moved to `to` after a green run of `ran`, `prefix`
    /// where the move was a bisection's prefix (`red.rs`).
    fn tier_moved(&self, ran: &str, to: &str, prefix: bool) {
        let mut v =
            json!({"tier": crate::snapshot::TIER, "id": "check-1", "snapshot": ran, "from": "x"});
        if prefix {
            v["prefix"] = json!(1);
            v["ran"] = json!(ran);
            v["to"] = json!(to);
        } else if to != ran {
            v["to"] = json!(to);
        }
        log::append(&self.common, "2026-12-05T00:00:00Z", "moved", &v).unwrap();
    }
}

/// 468 T194: since 468 T192 a spec-only filing goes onto `develop` at once, with no tier run, so a `develop` of filings whose tip no
/// tier `moved` line names holds files no check ran on - the filings batch waits for the tier, `main` unmoved, the idle clock held.
#[test]
fn a_develop_of_filings_no_tier_run_moved_to_is_not_fast_forwarded_onto_main() {
    let w = world("lane-snapshot-filings-unchecked");
    w.staged();
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let tip = w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), main);
    assert!(log::batches(&w.lane()).is_empty(), "{:?}", w.lane());
    assert!(w.owed().is_empty(), "{:?}", w.owed());
    // a green move of a snapshot merged with a filing made during its run (fast_track::promote): the merge ran no check
    w.tier_moved("0123456789", &tip, false);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), main);
    // a bisection's prefix move likewise: what it ran is not the tip
    w.tier_moved("0123456789", &tip, true);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), main);
    // the tier ran the tip itself green: fast-forwarded
    w.tier_moved(&tip, &tip, false);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), tip);
}

/// 468 T194: a bisection's prefix run green and moved to as it ran (no filing merged in) is a tip the tier ran.
#[test]
fn a_develop_of_filings_a_green_prefix_moved_to_is_fast_forwarded_onto_main() {
    let w = world("lane-snapshot-filings-prefix");
    w.staged();
    let tip = w.filing("specs/464-z/tasks.md", "- [ ] T01 one\n");
    w.tier_moved(&tip, &tip, true);
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    assert_eq!(git(&w.clone, &["rev-parse", "origin/main"]), tip);
}
