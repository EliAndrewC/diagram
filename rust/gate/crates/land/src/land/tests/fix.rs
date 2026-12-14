//! A round-arbiter tooling fix pending on the task being landed (feature 451 T182; read from its tracked row since 486 T16, plan D8):
//! `make arbiter-fix-done ... LANDING=<task>` writes a `pending` row naming the task, which holds no first pass of that task, and
//! the landing settles nothing - no row of its own, no commit of its own (until 486 T16 it wrote the fix's done row in a commit before
//! the push): the fix is done where the task's hand-in carries its tick, and that commit reaches main with its work.

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::{fx, land, tasks, Fx, NOTE};

/// An open fix in `home`'s log and its pending row naming 449-x's `task` (`449 <task>`), committed.
fn pending_fix(fx: &Fx, home: &str, task: &str) {
    put(
        &fx.root,
        &format!("specs/{home}/arbiter.jsonl"),
        &format!(
            "{}\n{}\n",
            json!({"trigger": "ask:449-fix", "fix": "open", "tooling_fix": "build the thing"}),
            json!({"fix_of": "ask:449-fix", "status": "pending", "note": "the thing built", "test": "rust/x/src/tests.rs",
                   "task": format!("449 {task}"), "utc": "2026-11-23T00:00:00Z"})
        ),
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the fix and its test"]);
}

/// `home`'s log as HEAD holds it.
fn log_at_head(fx: &Fx, home: &str) -> String {
    git(
        &fx.root,
        &["show", &format!("HEAD:specs/{home}/arbiter.jsonl")],
    )
}

#[test]
fn a_fix_pending_on_the_landed_task_holds_it_not_and_the_landing_settles_nothing() {
    let fx = fx("land-fix");
    pending_fix(&fx, "449-x", "T1");
    let before = log_at_head(&fx, "449-x");
    let head = git(&fx.root, &["rev-parse", "HEAD"]);
    assert_eq!(land(&fx), Ok(0), "{:?}", fx.said());
    let (out, _) = fx.said();
    assert!(!out.contains("settled"), "{out}");
    assert_eq!(log_at_head(&fx, "449-x"), before);
    assert_eq!(git(&fx.root, &["rev-parse", "HEAD"]), head);
    assert!(git(&fx.root, &["status", "--porcelain", "--", "specs"]).is_empty());
}

#[test]
fn a_fix_whose_home_is_another_feature_is_carried_and_one_the_landing_does_not_tick_holds() {
    let one = fx("land-fix-home");
    pending_fix(&one, "448-y", "T1");
    let before = log_at_head(&one, "448-y");
    assert_eq!(land(&one), Ok(0), "{:?}", one.said());
    assert_eq!(log_at_head(&one, "448-y"), before);
    // pending on T2, which this landing does not tick: held at the first pass, named with its task
    let other = fx("land-fix-other");
    pending_fix(&other, "449-x", "T2");
    assert_eq!(land(&other), Ok(2));
    let said = other.said().1;
    assert!(said.contains("tooling fix is open"), "{said}");
    assert!(said.contains("made, pending on 449 T2"), "{said}");
}

/// The closing check at the feature's last tick reads the open fixes too: a landing of the feature's last tasks is not refused by
/// the fix one of them carries.
#[test]
fn a_landing_that_closes_its_feature_carries_its_fix() {
    let fx = fx("land-fix-close");
    let d = fx.root.join("specs/449-x");
    put(&d, "report.md", "# r\n");
    pending_fix(&fx, "449-x", "T2");
    assert_eq!(
        fx.land.land(&d, &tasks(&["T1", "T2"]), NOTE),
        Ok(0),
        "{:?}",
        fx.said()
    );
}

/// A failed push lands nothing and has nothing of its own to put back (486 T16: no fix rows' commit).
#[test]
fn a_landing_that_does_not_push_says_nothing_landed() {
    let push = fx("land-fix-push");
    pending_fix(&push, "449-x", "T1");
    let head = git(&push.root, &["rev-parse", "HEAD"]);
    push.answer(
        &format!("{} done", super::tool("sync-with-main.sh")),
        "rc",
        "1",
    );
    assert_eq!(land(&push), Ok(1));
    assert!(
        push.said().1.contains(
            "land: the push failed (exit 1) - nothing landed; fix it and run make land again"
        ),
        "{:?}",
        push.said()
    );
    assert_eq!(git(&push.root, &["rev-parse", "HEAD"]), head);
}
