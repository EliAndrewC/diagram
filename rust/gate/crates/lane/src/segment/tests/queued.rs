// Validation's queued count is `make lane`'s own reading of the hand-ins, in every state: those that `develop` holds, a hand-in
// on `staging` alone being promotion's. It is read from the pool's log and the lane's log and not from the hand-ins' refs alone,
// because a promotion that moves `develop` leaves the hand-ins it carried with no ref, and the line would show an empty queue.

use std::path::Path;

use serde_json::json;

use super::{hand_in, lines, local, pool_log, segment, BATCH_AT};
use l7r_gate_core::ci::fixtures::{git, put, repo};

// The clone's hand-ins taken onto `staging`: the hand-in base of the two stages, where the record is read in either layout (a
// registry naming a coordinator's tree reads it there).
pub(super) fn staged(root: &Path) {
    let record = r#"{"hand-in-base": {"state": "staged"}}"#;
    put(root, "docs/settings/switches.json", record);
    put(root, "coordinator/docs/settings/switches.json", record);
}

// What `make lane` says of the hand-ins waiting, the tail of its first line about the hand-ins.
fn waiting(root: &Path) -> String {
    let said = crate::lane::tests::ask(&["status"], root);
    let line = said
        .stdout
        .lines()
        .find(|l| l.contains("hand-in(s) on the lane"))
        .unwrap()
        .to_owned();
    let (_, tail) = line.split_once(", ").unwrap();
    tail.to_owned()
}

// `n` hand-ins handed in (the pool's log) and promoted onto develop, their refs gone, a correctness snapshot naming them that
// moved develop; and one more, `batched`, which the open batch takes. The commits: the waiting ones, then the batched one.
fn promoted(root: &Path, n: usize) -> (Vec<String>, String) {
    let mut done = Vec::new();
    let mut commits = Vec::new();
    for k in 1..=n + 1 {
        // a subject of its own: `make lane` reads a commit whose subject main holds as carried there
        put(root, &format!("h{k}.txt"), "h\n");
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", &format!("468 T{k}: a hand-in")]);
        let c = git(root, &["rev-parse", "HEAD"]);
        done.push(json!({"utc": "2026-12-06T02:50:00Z", "event": "done", "detail": format!("468 T{k}"), "commit": c, "handed_in": true}));
        commits.push(c);
    }
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &tip]);
    git(root, &["update-ref", "refs/heads/staging", &tip]);
    pool_log(root, &done);
    staged(root);
    let batched = commits.pop().unwrap();
    (commits, batched)
}

// The correctness tier's snapshot of `changes` and its move of develop: promotion's queue empty, each change named on the lane's log.
fn snapshot(changes: &[String]) -> Vec<serde_json::Value> {
    vec![
        json!({"utc": "2026-12-06T03:10:00Z", "event": "snapshot", "tier": "check", "id": "check-9", "snapshot": "s", "changes": changes}),
        json!({"utc": "2026-12-06T03:17:00Z", "event": "moved", "tier": "check", "id": "check-9"}),
    ]
}

#[test]
fn an_open_batch_reads_make_lanes_waiting_hand_ins_as_queued_though_no_ref_names_them() {
    let dir = repo("lane-segment-queued-batch");
    let root = dir.path();
    let (waits, batched) = promoted(root, 3);
    let mut all = waits.clone();
    all.push(batched.clone());
    let mut log = snapshot(&all);
    log.push(json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-223", "changes": [batched]}));
    lines(root, &log);
    let validating = format!("1 validating since {} (gate), 3 queued\n", local(BATCH_AT));
    assert_eq!(
        segment(root),
        format!("promotion queue empty · {validating}")
    );
    assert_eq!(waiting(root), "3 waiting (3 for validation)");
    // one more handed in, on `staging` alone, is promotion's and adds nothing to validation's
    let more = hand_in(root, "468 T9");
    git(root, &["update-ref", "refs/heads/staging", &more]);
    assert_eq!(segment(root), format!("promotion: 1 queued · {validating}"));
    assert_eq!(
        waiting(root),
        "4 waiting (1 for promotion, 3 for validation)"
    );
}

// A hand-in on `staging` alone is queued for promotion and not for validation; once promoted, the reverse.
#[test]
fn a_hand_in_is_queued_for_one_stage_at_a_time() {
    let dir = repo("lane-segment-queued-once");
    let root = dir.path();
    staged(root);
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    let c = hand_in(root, "494 T1");
    git(root, &["update-ref", "refs/heads/staging", &c]);
    assert_eq!(
        segment(root),
        "promotion: 1 queued · validation queue empty\n"
    );
    assert_eq!(waiting(root), "1 waiting (1 for promotion)");
    git(root, &["update-ref", "refs/heads/develop", &c]);
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 1 queued\n"
    );
    assert_eq!(waiting(root), "1 waiting (1 for validation)");
}

// Hand-ins that pass no `staging` (the hand-in base `origin`) have one queue, validation's, whatever a `develop` left behind holds.
#[test]
fn with_no_staging_every_waiting_hand_in_is_queued_for_validation() {
    let dir = repo("lane-segment-queued-origin");
    let root = dir.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    hand_in(root, "494 T1");
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 1 queued\n"
    );
    assert_eq!(waiting(root), "1 waiting");
}

#[test]
fn no_batch_open_reads_make_lanes_waiting_as_queued_held_or_not() {
    let dir = repo("lane-segment-queued-none");
    let root = dir.path();
    let (waits, batched) = promoted(root, 13);
    let mut all = waits;
    all.push(batched);
    lines(root, &snapshot(&all));
    assert_eq!(waiting(root), "14 waiting (14 for validation)");
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 14 queued\n"
    );
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert_eq!(
        segment(root),
        format!("promotion queue empty · {}, 14 queued\n", super::held_off())
    );
}
