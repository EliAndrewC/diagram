// A FIX'S HAND-IN CARRIES ITS DONE ROW (486 T11, plan D8; spec US2 scenario 5, FR-011): a builder's hand-in given the round
// arbiter's tooling fix (`make builder-done ... ARBITER_FIX=<trigger> NOTE= TEST=`) puts ONE commit on `staging` holding its work
// and the fix's done row, naming its task, in the fix's home `arbiter.jsonl`. Red on de4dc4503e's code: the fix was kept pending
// in the clone's git directory (`arbiter-fix-landing.json`) and the commit held no row - the fix open on `staging` until a
// landing settled it in its own tick commit.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::{handed, World, DEVELOP, FEATURE, SPEC, STAGING, WORK};

// The ruling's open fix, its trigger, and the test the fix's builder names.
const TRIGGER: &str = "ask:flow-fix";
const TEST: &str = "tests/flow-fix.sh";

// `staging` given the ruling's open fix row in feature 900's `arbiter.jsonl`, committed in the pool tree at its tip and `staging`
// moved to it, as a filing of the ruling leaves it.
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

// T01's builder writes its work and the fix's test and hands in with `ARBITER_FIX=`, `NOTE=` and `TEST=`.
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
    assert!(!w.common.join("arbiter-fix-landing.json").exists());
}

// SC-009 (486 T16, plan D8; spec FR-011, FR-004): the fix handed in on `staging` and promoted is done in `develop`'s
// `arbiter.jsonl` with no landing, and a tick of the feature judged at `develop` is not held by it; on main, which lacks the fix's
// hand-in, its row is open still; and ejecting the hand-in from `develop` leaves the fix open again in the revert commit. Red on
// T11's code: the revert kept the hand-in's done row, its note naming no `(<how> with <feature> <task>)` (the untick read only a
// landing's row).
#[test]
fn a_fix_s_state_is_read_where_its_hand_in_is_and_its_eject_reopens_it() {
    use l7r_gate_land::land::eject_revert::{eject, Ejected, Ejection};
    use l7r_gate_reviews::reviews::closing::{landing, open_fixes_in};

    let w = World::new("flow-fix-state");
    ruled(&w);
    git(
        &w.root,
        &[
            "push",
            "-q",
            "origin",
            &format!("{STAGING}:refs/heads/main"),
        ],
    );
    git(&w.root, &["fetch", "-q", "origin"]);
    handed(&hand_in_fix(&w));
    let change = w.tip(STAGING);
    assert!(w.promote());
    let log = format!("{SPEC}/arbiter.jsonl");
    let rows_at = |rev: &str| git(&w.root, &["show", &format!("{rev}:{log}")]);
    // done on develop with no landing
    let on_develop = rows_at(DEVELOP);
    assert!(open_fixes_in(&on_develop).is_empty(), "{on_develop}");
    // a tick of T02 judged at develop is not held by it; one judged at main, which lacks the hand-in, is
    let lane = w.lane();
    let tasks = landing::of(&lane.join(SPEC), &["T02".to_owned()]);
    let hold_at = |rev: &str| {
        git(&lane, &["checkout", "-q", "--detach", rev]);
        landing::fix_hold_landing(&lane.join(SPEC), &lane, &tasks, &["T02".to_owned()])
    };
    assert_eq!(hold_at(DEVELOP), "");
    let on_main = hold_at("origin/main");
    assert!(on_main.contains(TRIGGER), "{on_main}");
    assert_eq!(open_fixes_in(&rows_at("origin/main")).len(), 1);
    // the eject of the fix's hand-in from develop reopens it in the revert commit
    let was = w.tip(DEVELOP);
    git(&lane, &["checkout", "-q", "--detach", &was]);
    let e = Ejection {
        branch: DEVELOP.to_owned(),
        change,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: was.clone(),
        batch: "lane-1".to_owned(),
        why: "red".to_owned(),
        units: vec![WORK.to_owned()],
        attempt: String::new(),
        record_red: Vec::new(),
        owners: Vec::new(),
        hold: None,
        repair: None,
    };
    let ejected = eject(&lane, "2026-12-14T00:00:00Z", &e).unwrap();
    assert!(matches!(ejected, Ejected::Reverted { .. }), "{ejected:?}");
    let tip = w.tip(DEVELOP);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let reverted = rows_at(&tip);
    let open = open_fixes_in(&reverted);
    assert_eq!(open.len(), 1, "{reverted}");
    assert_eq!(open[0].0, TRIGGER, "{reverted}");
}
