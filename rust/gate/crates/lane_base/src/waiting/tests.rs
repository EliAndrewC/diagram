// What waits: the hand-ins no batch took and `origin/main` lacks, and the changes `staging` holds ahead of `develop`.

use karo_gate_core::ci::fixtures::{commit, git as run, held_repo};
use serde_json::json;

use super::*;

#[test]
fn a_hand_in_waits_until_a_batch_takes_it_or_main_holds_it() {
    let dir = held_repo("lane-waiting");
    let common = dir.path().join(".git");
    assert_eq!(waiting_on(&common), []);
    run(&dir, &["commit", "--allow-empty", "-qm", "one"]);
    let one = run(&dir, &["rev-parse", "HEAD"]);
    let done = json!({"utc": "2026-11-28T03:00:00Z", "event": "done", "tree": "/t", "detail": "461 T01", "commit": one, "handed_in": true});
    let pool = common.join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    // handed in, its done ref gone: no longer the lane's
    assert_eq!(waiting_on(&common), []);
    run(&dir, &["update-ref", "refs/karo/done/461-T01", &one]);
    let waits: Vec<String> = waiting_on(&common).into_iter().map(|h| h.commit).collect();
    assert_eq!(waits, [one.clone()]);
    // a later look starts from the fold this one kept, and so does not parse the pool's log again
    let kept = std::fs::read_dir(common.join(karo_base::kept_file::CACHE)).unwrap();
    let fold = |n: &str| n.starts_with(&format!("fold-{}-", karo_text::names::POOL_LOG));
    let names = kept.flatten().map(|e| e.file_name().into_string().unwrap());
    assert_eq!(names.filter(|n| fold(n)).count(), 1);
    run(&dir, &["update-ref", "refs/remotes/origin/main", &one]);
    assert_eq!(waiting_on(&common), []);
}

#[test]
fn staging_s_changes_ahead_of_develop_are_read_oldest_first() {
    let dir = held_repo("lane-ahead");
    let common = dir.path().join(".git");
    assert_eq!(ahead(&common), None);
    let base = run(&dir, &["rev-parse", "HEAD"]);
    run(&dir, &["update-ref", "refs/heads/develop", &base]);
    assert_eq!(ahead(&common), None);
    commit(&dir, "a", "1");
    let first = run(&dir, &["rev-parse", "HEAD"]);
    run(&dir, &["commit", "--allow-empty", "-qm", "two\twords"]);
    run(&dir, &["update-ref", "refs/heads/staging", "HEAD"]);
    let (develop, changes) = ahead(&common).unwrap();
    assert_eq!(develop, base);
    assert_eq!(changes.len(), 2);
    assert_eq!(
        (changes[0].sha.as_str(), changes[0].subject.as_str()),
        (first.as_str(), "c")
    );
    assert_eq!(changes[1].subject, "two\twords");
    assert!(changes[0].at > 0.0);
}
