// A REPAIR'S LANDING TICKS NOTHING (486 T06, plan D3; was feature 468 T127's tick): 468 T93's hand-in 1160ebd1a2 was ejected by
// lane-125 (repair r179), answered FORWARD on `staging` by an integrate hand-in, and lane-129 landed both on main - T93 stayed
// unticked, and the step then ticked it on main by its repair's id. Since 486 T05 a repair's hand-in carries its task's tick in its
// own commit, so the step makes no tick of it whatever route the repair took, and writes nothing.

use super::*;

// 461 T01's hand-in, ejected by batch lane-1 as repair r1 (its `eject` line and its batch's `landed` line), its done ref gone.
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

// Repair r1's integrate answer: a commit on `base` and its `done` line (`repair_of`, `base` `staged`, no `handed_in`, no done ref).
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

// 468 T93's shape, the repair made FORWARD over the ejected change, both on main: the step ticks nothing - the task's box stands as
// the repair's own commit holds it - and writes no line.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_forward_repair_on_main_is_ticked_by_no_step() {
    let w = world("lane-repaired-forward");
    let one = ejected(&w);
    let fix = answered(&w, &one);
    git(&w.clone, &["push", "-q", "origin", &format!("{fix}:main")]);
    let lines = w.lane().len();
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
    assert_eq!(w.lane().len(), lines);
}
