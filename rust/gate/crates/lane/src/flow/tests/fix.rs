//! A FIX'S HAND-IN CARRIES ITS DONE ROW (486 T11, plan D8; spec US2 scenario 5, FR-011): a builder's hand-in given the round
//! arbiter's tooling fix (`make builder-done ... ARBITER_FIX=<trigger> NOTE= TEST=`) puts ONE commit on `staging` holding its work
//! and the fix's done row, naming its task, in the fix's home `arbiter.jsonl`. Red on de4dc4503e's code: the fix was kept pending
//! in the clone's git directory (`arbiter-fix-landing.json`) and the commit held no row - the fix open on `staging` until a
//! landing settled it in its own tick commit.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::{handed, World, FEATURE, SPEC, STAGING, WORK};

/// The ruling's open fix, its trigger, and the test the fix's builder names.
const TRIGGER: &str = "ask:flow-fix";
const TEST: &str = "tests/flow-fix.sh";

/// `staging` given the ruling's open fix row in feature 900's `arbiter.jsonl`, committed in the pool tree at its tip and `staging`
/// moved to it, as a filing of the ruling leaves it.
fn ruled(w: &World) {
    let open =
        serde_json::json!({"trigger": TRIGGER, "fix": "open", "tooling_fix": "the flow's fix"});
    put(
        &w.tree,
        &format!("{SPEC}/arbiter.jsonl"),
        &format!("{open}\n"),
    );
    git(&w.tree, &["add", "-A"]);
    git(
        &w.tree,
        &["commit", "-qm", "900: the round arbiter's ruling filed"],
    );
    let at = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &at]);
}

/// T01's builder writes its work and the fix's test and hands in with `ARBITER_FIX=`, `NOTE=` and `TEST=`.
fn hand_in_fix(w: &World) -> Reply {
    put(&w.tree, WORK, "the flow's work\n");
    put(&w.tree, TEST, "#!/bin/sh\nexit 0\n");
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => super::MSG.to_owned(),
        "ARBITER_FIX" => TRIGGER.to_owned(),
        "NOTE" => "the flow's fix, built".to_owned(),
        "TEST" => TEST.to_owned(),
        _ => String::new(),
    };
    l7r_gate_land::land::hand_in_with(&args, &w.tree, &var)
}

#[test]
fn a_fix_s_hand_in_puts_its_work_and_its_done_row_on_staging_in_one_commit() {
    let w = World::new("flow-fix");
    ruled(&w);
    let was = w.tip(STAGING);
    handed(&hand_in_fix(&w));
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    let log = format!("{SPEC}/arbiter.jsonl");
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    assert!(changed.contains(&log), "{changed:?}");
    let rows = git(&w.root, &["show", &format!("{tip}:{log}")]);
    let done = rows
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|r| r["fix_of"] == TRIGGER && r["status"] == "done");
    let done = done.unwrap_or_else(|| panic!("no done row at staging's tip:\n{rows}"));
    assert_eq!(done["task"], "900 T01", "{rows}");
    assert_eq!(done["test"], TEST, "{rows}");
    // the fix closed where its hand-in is: no open fix on staging, and nothing kept pending in the git directory
    let open = l7r_gate_reviews::reviews::closing::open_fixes_in(&rows);
    assert!(open.is_empty(), "{open:?}");
    let pending = l7r_gate_reviews::reviews::closing::landing::pending(&w.root);
    assert!(pending.is_empty(), "{pending:?}");
}
