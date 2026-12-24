// A FIX'S HAND-IN CARRIES ITS DONE ROW: a builder's hand-in given the round arbiter's tooling fix (`make builder-done ...
// ARBITER_FIX=<trigger> NOTE= TEST=`) puts ONE commit on `staging` holding its work and the fix's done row, naming its task, in the fix's
// home `arbiter.jsonl`. So the fix is done wherever its work is, and nothing is kept pending in the clone for a landing to settle.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::closing::{landing, open_fixes_in};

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
    l7r_gate_land::hand_in_with(&args, &w.tree, &var)
}

// The one walk of a fix. Handed in, its work and its done row are one commit on `staging`; promoted, it is done in `develop`'s
// `arbiter.jsonl` with no landing, and a tick of the feature judged at `develop` is not held by it, while on main, which lacks the hand-in,
// its row is open still. Ejecting the promoted hand-in from `develop` reverts it whole in one commit, which leaves the fix open again.
#[test]
fn a_fix_is_done_where_its_hand_in_is_and_ejecting_it_from_develop_reverts_it_whole_and_reopens_it()
{
    let w = World::new("flow-fix");
    ruled(&w);
    let main = format!("{STAGING}:refs/heads/main");
    git(&w.root, &["push", "-q", "origin", &main]);
    git(&w.root, &["fetch", "-q", "origin"]);
    w.review_t01();
    let was = w.tip(STAGING);
    handed(&hand_in_fix(&w));
    let change = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{change}^")), was);
    done_in_its_one_commit(&w, &change);
    // the hand-in carried T01's plan review row
    let carried = w.ledger_at(&change);
    assert!(carried.contains("task T01"), "{carried}");
    assert!(w.promote());
    assert!(w.ticked_at(DEVELOP, "T01"));
    done_on_develop_and_open_on_main(&w);
    // on develop alone: staging is never reverted of what develop holds
    let tip = ejected_from_develop(&w, change);
    reverted_whole(&w, &tip);
    let reverted = rows_at(&w, &tip);
    let open = open_fixes_in(&reverted);
    assert_eq!(open.len(), 1, "{reverted}");
    assert_eq!(open[0].0, TRIGGER, "{reverted}");
}

// The feature's `arbiter.jsonl` as `rev` holds it.
fn rows_at(w: &World, rev: &str) -> String {
    git(&w.root, &["show", &format!("{rev}:{SPEC}/arbiter.jsonl")])
}

// The hand-in's commit holds the work and the fix's done row, naming its task and its test.
fn done_in_its_one_commit(w: &World, tip: &str) {
    let changed = w.changed(tip);
    let log = format!("{SPEC}/arbiter.jsonl");
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    assert!(changed.contains(&log), "{changed:?}");
    let rows = rows_at(w, tip);
    let done = rows
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|r| r["fix_of"] == TRIGGER && r["status"] == "done");
    let done = done.unwrap_or_else(|| panic!("no done row at staging's tip:\n{rows}"));
    assert_eq!(done["task"], "900 T01", "{rows}");
    assert_eq!(done["test"], TEST, "{rows}");
    // the fix closed where its hand-in is: no open fix on staging, and nothing kept pending in the git directory
    let open = open_fixes_in(&rows);
    assert!(open.is_empty(), "{open:?}");
    assert!(!w.common.join("arbiter-fix-landing.json").exists());
}

// The fix done on `develop` with no landing: a tick of T02 judged there is not held by it, and one judged at main, which lacks the hand-in, is.
fn done_on_develop_and_open_on_main(w: &World) {
    let on_develop = rows_at(w, DEVELOP);
    assert!(open_fixes_in(&on_develop).is_empty(), "{on_develop}");
    let lane = w.lane();
    let tasks = landing::of(&lane.join(SPEC), &["T02".to_owned()]);
    let hold_at = |rev: &str| {
        git(&lane, &["checkout", "-q", "--detach", rev]);
        landing::fix_hold_landing(&lane.join(SPEC), &lane, &tasks, &["T02".to_owned()])
    };
    assert_eq!(hold_at(DEVELOP), "");
    let on_main = hold_at("origin/main");
    assert!(on_main.contains(TRIGGER), "{on_main}");
    assert_eq!(open_fixes_in(&rows_at(w, "origin/main")).len(), 1);
}

// T01's promoted `change` ejected from `develop`, as a snapshot's candidate holds its line: the revert, one commit on the tip it found.
fn ejected_from_develop(w: &World, change: String) -> String {
    use l7r_gate_land_carry::eject_revert::{eject, Ejected, Ejection};
    let (lane, was) = (w.lane(), w.tip(DEVELOP));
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
        ..Ejection::default()
    };
    let ejected = eject(&lane, "2026-12-14T00:00:00Z", &e).unwrap();
    assert!(matches!(ejected, Ejected::Reverted { .. }), "{ejected:?}");
    let tip = w.tip(DEVELOP);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    tip
}

// The revert `tip` takes back T01's work, its tick and its archive move - its box open again and no archive part naming it - and the rest
// of the record stands: T02's line, T01's plan review record, and its ledger row.
fn reverted_whole(w: &World, tip: &str) {
    let changed = w.changed(tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    let tasks = w.tasks_at(tip);
    assert!(tasks.contains("- [ ] T01 "), "{tasks}");
    assert!(!w.ticked_at(tip, "T01"), "{tasks}");
    assert!(tasks.contains("- [ ] T02 "), "{tasks}");
    let record = git(
        &w.root,
        &["show", &format!("{tip}:{SPEC}/plan-review.json")],
    );
    assert!(record.contains("CLEAR"), "{record}");
    let rows = w.ledger_at(tip);
    assert!(rows.contains("task T01"), "{rows}");
}
