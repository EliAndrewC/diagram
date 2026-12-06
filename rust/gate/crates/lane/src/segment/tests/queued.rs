//! 470 T162: validation's queued count is `make lane`'s `N waiting`, in every state. At ~03:45Z 2026-12-06 the segment read `4
//! validating since 10:01 (rechecking run #2)` with no queued count while `make lane` said `30 hand-in(s) on the lane, 12 waiting`, and
//! at 03:54Z, no batch open, `validation queue empty (rebuilding tools since 10:53)` while it said `14 waiting`: the segment counted
//! the hand-in REFS develop held, and a promotion that moved develop leaves the hand-ins it carried with no ref - `make lane` reads
//! them from the pool's log and the lane's log.

use std::path::Path;

use serde_json::json;

use super::{lines, local, pool_log, segment, BATCH_AT};
use l7r_gate_core::ci::fixtures::{git, put, repo};

/// `make lane`'s `N waiting`, read from its first line about the hand-ins.
fn waiting(root: &Path) -> usize {
    let said = crate::lane::tests::ask(&["status"], root);
    let line = said
        .stdout
        .lines()
        .find(|l| l.contains("hand-in(s) on the lane"))
        .unwrap()
        .to_owned();
    let (_, tail) = line.split_once(", ").unwrap();
    tail.trim_end_matches(" waiting").parse().unwrap()
}

/// `n` hand-ins handed in (the pool's log) and promoted onto develop, their refs gone, a correctness snapshot naming them that
/// moved develop; and one more, `batched`, which the open batch takes. The commits: the waiting ones, then the batched one.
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
    let batched = commits.pop().unwrap();
    (commits, batched)
}

/// The correctness tier's snapshot of `changes` and its move of develop: promotion's queue empty, each change named on the lane's log.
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
    assert_eq!(waiting(root), 3);
    assert_eq!(
        segment(root),
        format!(
            "promotion queue empty · 1 validating since {} (gate), 3 queued\n",
            local(BATCH_AT)
        )
    );
}

#[test]
fn no_batch_open_reads_make_lanes_waiting_as_queued_held_or_not() {
    let dir = repo("lane-segment-queued-none");
    let root = dir.path();
    let (waits, batched) = promoted(root, 13);
    let mut all = waits;
    all.push(batched);
    lines(root, &snapshot(&all));
    assert_eq!(waiting(root), 14);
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
        "promotion queue empty · validation held, 14 queued\n"
    );
}
