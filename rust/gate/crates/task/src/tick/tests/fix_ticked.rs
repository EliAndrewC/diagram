//! 477 T204: a round-arbiter fix pending on a task ticked in the tree is settled by the hand tick, and one pending on an open task
//! by that task's own tick.

use l7r_gate_core::ci::fixtures::put;

use super::super::tick;
use crate::tests::{ask, repo, root_of};

/// RED FIRST (477 T204; ask:ticks-blocked-pending-fix, 2026-12-08): a round-arbiter fix made and pending on another feature's task
/// whose box is ticked in THIS tree - 477 T187's, ticked by hand at develop and [x] in the clone's tasks-done.md alone - is settled
/// by the next hand tick: its done row written into its home's log, its entry forgotten, and the tick no longer held for it. One
/// pending on a task still open (477 T175, `ask:t13-chain-split`) holds the tick until that task ticks, then settles the same way -
/// at that task's own tick.
#[test]
fn a_fix_pending_on_a_task_ticked_here_is_settled_by_the_hand_tick() {
    let dir = repo("fix-ticked");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    let open =
        |t: &str| serde_json::json!({"trigger": t, "fix": "open", "tooling_fix": "build it"});
    put(
        &d,
        "arbiter.jsonl",
        &format!("{}\n{}\n", open("ask:r376"), open("ask:t13")),
    );
    // the carrier feature: T187 ticked in this tree's archive only, T175 open
    let y = root.join("specs/9002-y");
    put(&y, "spec.md", crate::tests::SPEC);
    put(&y, "plan.md", &crate::tests::plan(&["T175"]));
    put(
        &y,
        "tasks.md",
        "# Tasks\n\n- [ ] T175 the chain\n- [ ] T176 another\n",
    );
    put(&y, "tasks-done.md", "- [x] T187 the snapshot box\n");
    let entry = |t: &str, task: &str| serde_json::json!({"trigger": t, "feature": "9002-y", "task": task, "home": "9001-x", "note": format!("{t} built"), "test": "tests/t.rs", "commit": "0123456789012345678901234567890123456789"});
    put(
        &root,
        ".git/arbiter-fix-landing.json",
        &serde_json::json!([entry("ask:r376", "T187"), entry("ask:t13", "T175")]).to_string(),
    );
    let pending =
        || std::fs::read_to_string(root.join(".git/arbiter-fix-landing.json")).unwrap_or_default();
    let log = || std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap();
    let first = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(first.code, 2, "{}", first.stdout);
    let held = first.stderr.contains("ask:t13") && !first.stderr.contains("ask:r376");
    assert!(held, "{}", first.stderr);
    assert!(
        first
            .stdout
            .contains("arbiter-fix: ask:r376 settled - 9002-y T187 is ticked here"),
        "{}",
        first.stdout
    );
    let last: serde_json::Value = serde_json::from_str(log().lines().last().unwrap()).unwrap();
    assert_eq!(
        (&last["fix_of"], &last["status"], &last["note"]),
        (
            &serde_json::json!("ask:r376"),
            &serde_json::json!("done"),
            &serde_json::json!("ask:r376 built (ticked with 9002-y T187)")
        )
    );
    assert!(
        !pending().contains("ask:r376") && pending().contains("ask:t13"),
        "{}",
        pending()
    );
    // T175's own tick settles the fix pending on it, in its home's log
    let t175 = tick(&ask(&root, &y, "T175", "n"), false, false);
    assert_eq!(t175.code, 0, "{}", t175.stderr);
    assert!(
        t175.stdout
            .contains("arbiter-fix: ask:t13 settled - 9002-y T175 is ticked here"),
        "{}",
        t175.stdout
    );
    assert_eq!(pending(), "");
    let t02 = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(t02.code, 0, "{}", t02.stderr);
}

/// A fix pending on a task ticked here whose home's log cannot be written (here read-only) stays pending, said on stderr, and the
/// hand tick goes on (477 T204's `settled_here`).
#[test]
fn a_fix_whose_home_cannot_be_written_stays_pending_and_the_tick_goes_on() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = repo("fix-ticked-unwritable");
    let root = root_of(&dir);
    let home = root.join("specs/9003-z");
    put(
        &home,
        "arbiter.jsonl",
        &format!(
            "{}\n",
            serde_json::json!({"trigger": "ask:r376", "fix": "open", "tooling_fix": "build it"})
        ),
    );
    std::fs::set_permissions(
        home.join("arbiter.jsonl"),
        std::fs::Permissions::from_mode(0o444),
    )
    .unwrap();
    let y = root.join("specs/9002-y");
    put(&y, "tasks-done.md", "- [x] T187 the snapshot box\n");
    put(
        &root,
        ".git/arbiter-fix-landing.json",
        &serde_json::json!([{"trigger": "ask:r376", "feature": "9002-y", "task": "T187", "home": "9003-z", "note": "built", "test": "tests/t.rs", "commit": "0123456789012345678901234567890123456789"}]).to_string(),
    );
    let d = root.join("specs/9001-x");
    let got = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(
        got.stderr
            .contains("tick: a fix pending on a ticked task stays pending - "),
        "{}",
        got.stderr
    );
    let pending = std::fs::read_to_string(root.join(".git/arbiter-fix-landing.json")).unwrap();
    assert!(pending.contains("ask:r376"), "{pending}");
}
