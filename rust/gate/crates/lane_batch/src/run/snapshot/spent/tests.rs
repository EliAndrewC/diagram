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
    assert!(!waits(nowhere, nowhere, &[], "d1"));
    // a snapshot batch after it: the end is answered, its repair never read
    let formed = json!({"event": "batch", "batch": "lane-2", "mode": MODE});
    assert!(!waits(nowhere, nowhere, &[spent, formed], "d1"));
}

#[test]
fn a_repair_answered_on_staging_alone_holds_the_next_snapshot_until_develop_has_its_commit() {
    let dir = l7r_shared::tempdir::TempDir::new("lane-spent-answered");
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
    let log = at.join(l7r_shared::names::POOL_LOG);
    std::fs::write(log, format!("{done}\n")).unwrap();
    assert!(waits(at, at, &spent, &develop));
    assert!(!waits(at, at, &spent, &mend));
}
