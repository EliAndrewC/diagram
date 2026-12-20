// [`waits`]'s own reading of the lane's and the pool's logs (468 T157, step 4): a snapshot batch formed since the last spent end
// holds nothing, and a repair answered holds until `develop`'s tip has its commit.

use super::{git, waits, EVENT};
use crate::lines::MODE;
use serde_json::json;
use std::path::Path;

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

#[test]
fn a_repair_answered_on_staging_alone_holds_the_next_snapshot_until_develop_has_its_commit() {
    let dir = l7r_base::tempdir::TempDir::new("lane-spent-answered");
    let at = dir.path();
    let spent = [json!({"event": EVENT, "batch": "lane-1", "repair": "r2"})];
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = |subject: &str| {
        let args = ["commit", "-q", "--allow-empty", "-m", subject];
        assert_eq!(git(at, &[&who[..], &args].concat()).0, Some(0));
        git(at, &["rev-parse", "HEAD"]).1.trim().to_owned()
    };
    assert_eq!(git(at, &["init", "-q"]).0, Some(0));
    let develop = commit("develop's tip");
    let mend = commit("main r2: the finding mended");
    let done = json!({"utc": "u", "event": "done", "repair_of": "r2", "commit": mend});
    let log = at.join(l7r_base::names::POOL_LOG);
    std::fs::write(log, format!("{done}\n")).unwrap();
    assert!(waits(at, at, (&spent, EVENT), &develop));
    assert!(!waits(at, at, (&spent, EVENT), &mend));
}

// 499 T34: a red that named no unit ends its batch with a line of its own event, read by the same rule: its repair open holds the next
// snapshot, a spent end's event does not stand for it, and a snapshot batch formed since holds nothing.
#[test]
fn the_end_of_a_red_that_names_no_unit_holds_the_next_snapshot_while_its_repair_is_open() {
    let dir = l7r_base::tempdir::TempDir::new("lane-whole-open");
    let at = dir.path();
    let entry = crate::repairs::Entry {
        feature: "499".to_owned(),
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: "whole-lane-1".to_owned(),
        why: l7r_queue::builder_queue::repairs::staged::WHY_DEVELOP.to_owned(),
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
