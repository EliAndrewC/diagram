//! A REPAIR'S LANDING TICKS THE TASK IT REPAIRS (feature 468 T127): 468 T93's hand-in 1160ebd1a2 was ejected by lane-125 (repair
//! r179), r179 was answered FORWARD on `staging` by an integrate hand-in (9da3564294: a `done` line with `repair_of`, no
//! `handed_in`, no done ref), and lane-129 landed both on main - yet T93 stayed `ejected -> repair r179` and unticked, the session
//! ticking it by hand. The step reads such an ejected hand-in landed by its repair's id and ticks its task on main, whichever route
//! the repair took: forward over the change, or in place of a change main never held.

use super::*;

/// 461 T01's hand-in, ejected by batch lane-1 as repair r1 (its `eject` line and its batch's `landed` line), its done ref gone.
fn ejected(w: &World) -> String {
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    git(&w.clone, &["update-ref", "-d", "refs/l7r/done/461-T01"]);
    for (event, fields) in [
        ("batch", json!({"batch": "lane-1", "changes": [one]})),
        (
            "eject",
            json!({"batch": "lane-1", "change": one, "repair": "r1", "why": "revert"}),
        ),
        (
            "landed",
            json!({"batch": "lane-1", "landed": [], "ejected": [one]}),
        ),
    ] {
        log::append(&w.common, "t", event, &fields).unwrap();
    }
    one
}

/// Repair r1's integrate answer: a commit on `base` and its `done` line (`repair_of`, `base` `staged`, no `handed_in`, no done ref).
fn answered(w: &World, base: &str) -> String {
    let tree = w.dir.path().join(format!("r1-{}", &base[..7]));
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            base,
        ],
    );
    put(&tree, "fix.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "461 T01 repair r1 forward"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    let line = json!({"utc": "2026-11-28T00:00:02Z", "event": "done", "detail": "461 T01", "commit": sha, "repair_of": "r1", "base": "staged"});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
    sha
}

/// 468 T93's shape: the repair made FORWARD over the ejected change, both landed on main by a batch that names neither - the task
/// ticked on main at the next step (it was left open, read `ejected -> repair r1` for good).
#[test]
fn a_forward_repair_on_main_ticks_the_task_it_repairs() {
    let w = world("lane-repaired-forward");
    let one = ejected(&w);
    let fix = answered(&w, &one);
    git(&w.clone, &["push", "-q", "origin", &format!("{fix}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
    assert!(boxes.contains("- [ ] T02 two"), "{boxes}");
    // said once: a later step asks nothing again
    let lines = w.lane().len();
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(w.lane().len(), lines);
}

/// The other route: the ejected change never reached main (reverted, or never carried) and the repair's commit, made beside it,
/// did - the task is the repair's to tick all the same, by its id.
#[test]
fn a_repair_in_place_of_a_change_main_never_held_ticks_its_task() {
    let w = world("lane-repaired-revert");
    ejected(&w);
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let fix = answered(&w, &main);
    git(&w.clone, &["push", "-q", "origin", &format!("{fix}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
}

/// A repair answered on `staging` alone, its commit not on main yet, ticks nothing: the task waits for its landing.
#[test]
fn a_repair_not_yet_on_main_ticks_nothing() {
    let w = world("lane-repaired-not-yet");
    let one = ejected(&w);
    answered(&w, &one);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
}
