// [`waits`]'s own reading of the lane's and the pool's logs: a snapshot batch formed since the last spent end holds nothing, and a
// repair answered holds until `develop`'s tip has its commit. And the end itself on a lane with no repository.

use super::{filed_as, read, waits, waits_by, Class, EVENT, WHY};
use crate::lines::MODE;
use crate::run::bare::{bare, hand_ins, ID};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

// A repository with no commit, held in memory, and its git common directory: the queue's reading of a repair asks git for the tips.
fn described(tag: &str) -> (karo_gate_task_tree::told::Told, PathBuf) {
    let told = karo_gate_task_tree::told::dir(tag);
    karo_gate_core::ci::fixtures::git(&told, &["init", "-q", "-b", "main"]);
    let common = told.join(".git");
    (told, common)
}

#[test]
fn a_snapshot_batch_formed_since_the_spent_end_holds_the_next_snapshot_no_longer() {
    let nowhere = Path::new("/nonexistent");
    let spent = json!({"event": EVENT, "batch": "lane-1", "repair": "r2"});
    // no spent end on the log: nothing held
    assert!(!waits(nowhere, nowhere, (&[], EVENT), "d1"));
    // a snapshot batch after it: the end is answered, its repair never read
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(nowhere, nowhere, (&[spent, formed], EVENT), "d1"));
}

// A repair answered by a commit `develop`'s tip lacks holds the next snapshot; one whose commit the tip has holds it no longer.
#[test]
fn a_repair_answered_on_staging_alone_holds_the_next_snapshot_until_develop_has_its_commit() {
    let (_told, common) = described("lane-spent-answered");
    let at = common.as_path();
    let spent = [json!({"event": EVENT, "batch": "lane-1", "repair": "r2"})];
    let done = json!({"utc": "u", "event": "done", "repair_of": "r2", "commit": "mend"});
    let log = at.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{done}\n")).unwrap();
    assert!(waits_by(at, (&spent, EVENT), &|_| false));
    assert!(!waits_by(at, (&spent, EVENT), &|c| c == "mend"));
    // a clone git cannot read holds no commit
    assert!(waits(at, at, (&spent, EVENT), "d1"));
}

// A red that named no unit ends its batch with a line of its own event, read by the same rule: its repair open holds the next
// snapshot, a spent end's event does not stand for it, and a snapshot batch formed since holds nothing.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn the_end_of_a_red_that_names_no_unit_holds_the_next_snapshot_while_its_repair_is_open() {
    let (_told, common) = described("lane-whole-open");
    let at = common.as_path();
    let entry = crate::repairs::Entry {
        feature: "499".to_owned(),
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: "whole-lane-1".to_owned(),
        why: karo_queue::builder_queue::repairs::staged::WHY_DEVELOP.to_owned(),
        units: Vec::new(),
        attempt: "/a/lane-1-3.log".to_owned(),
    };
    let repair = crate::repairs::file(at, "2026-12-20T00:00:00Z", &entry).unwrap();
    let whole = json!({"event": super::super::red::WHOLE, "batch": "lane-1", "repair": repair});
    let lines = [whole.clone()];
    assert!(waits(at, at, (&lines, super::super::red::WHOLE), "d1"));
    assert!(!waits(at, at, (&lines, EVENT), "d1"));
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(
        at,
        at,
        (&[whole, formed], super::super::red::WHOLE),
        "d1"
    ));
}

// The finding `f2` of batch lane-1 on its fix-up's own commit, on the findings log under `common`.
fn finding(common: &Path) {
    let line = json!({"event": "finding", "batch": ID, "id": "f2", "commit": "f1x", "class": "scope", "text": "its own case"});
    let at = karo_gate_reviews::reviews::tier_review::path(common);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    // another batch's finding of the same name, and a line of another event
    let mut theirs = line.clone();
    theirs["batch"] = json!("lane-0");
    theirs["text"] = json!("theirs");
    let mut answered = theirs.clone();
    answered["batch"] = json!(ID);
    answered["event"] = json!("answered");
    std::fs::write(at, format!("{theirs}\n{answered}\n{line}\n")).unwrap();
}

// A spent end whose fix-up's carry stopped, where the runner dispatches: that carry was filed as a repair of its own, which the
// findings' one repair names and does not take again; its builder is owed once, and the end says it was not started. The repair
// holds the next snapshot, and mooted with no done line it holds nothing.
#[test]
fn a_spent_end_whose_carry_stopped_names_the_carry_s_repair_and_a_mooted_repair_holds_nothing() {
    use karo_lane::tiers::{set, By, LANE_DISPATCH};
    let _told = karo_gate_task_tree::told::dir("lane-spent-kept-git");
    let b = bare("lane-spent-kept");
    karo_gate_core::ci::fixtures::git(&b.clone, &["init", "-q", "-b", "main"]);
    let by = By {
        why: "the trial of 468 T157",
        who: "test",
        utc: "2026-12-05T00:00:00Z",
    };
    set(&b.clone, LANE_DISPATCH, "runner", by).unwrap();
    finding(&b.common);
    let carry = crate::repairs::Entry {
        feature: "461-x".to_owned(),
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: vec!["f1x".to_owned()],
        batch: "ended-lane-1".to_owned(),
        why: "ended".to_owned(),
        units: Vec::new(),
        attempt: String::new(),
    };
    let apart = crate::repairs::file(&b.common, "2026-12-05T00:00:00Z", &carry).unwrap();
    let l = b.lane();
    let kept = "refs/karo/fixup-ended/lane-1";
    let found = [("f2".to_owned(), Class::of("scope").unwrap())];
    let desc = read(&l, (ID, "d1"), &found, (kept.to_owned(), "f1x"));
    let owed = std::cell::RefCell::new(Vec::new());
    let owe = |fields: &Value| {
        owed.borrow_mut().push(fields.clone());
        Ok(false)
    };
    let said = filed_as(&l, &desc, (&b.tree, &hand_ins("ab")), &owe).unwrap();
    let unit = format!("carry {kept}: filed apart as repair {apart}, whose hand-in carries it");
    let entry = b.entries().pop().unwrap();
    assert_eq!(entry["units"], json!(["review f2 scope", unit]));
    assert_eq!(
        (&entry["batch"], &entry["why"], &entry["ejected"]),
        (&json!("spent-lane-1"), &json!(WHY), &json!([]))
    );
    let repair = entry["repair"].as_str().unwrap();
    for named in ["its own case", &unit, super::super::red::APART] {
        assert!(said.contains(named), "{said}");
    }
    let owed = owed.into_inner();
    assert_eq!(owed.len(), 1);
    assert_eq!(
        (&owed[0]["id"], &owed[0]["snapshot"], &owed[0]["repair"]),
        (&json!(ID), &json!("d1"), &json!(repair))
    );
    let lane = b.lines();
    let own = lane.last().unwrap();
    assert_eq!(
        (&own["event"], &own["repair"]),
        (&json!(EVENT), &json!(repair))
    );
    let holds = || waits_by(&b.common, (&lane, EVENT), &|_| false);
    assert!(holds());
    let moot = json!({"utc": "u", "event": "moot", "repair_of": repair});
    let log = b.common.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{moot}\n")).unwrap();
    assert!(!holds());
}

// An end with no carry stopped names none, and with the runner not dispatching owes no builder.
#[test]
fn a_spent_end_with_no_stopped_carry_files_its_findings_alone() {
    let b = bare("lane-spent-plain");
    finding(&b.common);
    let l = b.lane();
    let found = [("f2".to_owned(), Class::of("scope").unwrap())];
    let desc = read(
        &l,
        (ID, "d1"),
        &found,
        ("refs/karo/fixup-ended/lane-1".to_owned(), ""),
    );
    assert_eq!((&desc.kept, &desc.apart), (&None, &None));
    let owe = |_: &Value| unreachable!("the session starts it");
    filed_as(&l, &desc, (&b.tree, &hand_ins("a")), &owe).unwrap();
    assert_eq!(b.entries()[0]["units"], json!(["review f2 scope"]));
}
