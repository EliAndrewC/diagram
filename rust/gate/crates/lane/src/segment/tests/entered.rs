// 501 T27: `promoting since` and `validating since` are the earliest entry standing of a change still in the stage, kept over a red
// run and its re-snapshot (or a batch formed again on the same hand-ins), reset by an ejection alone. At 16:57Z 2026-12-21 the line
// read `79 promoting since 11:57` (ET), check-3485's own time, though most of the 79 had promoted since check-3483 at 14:00Z.
// Its snapshots name no hand-in, so they read `filings promoting` (497 T89).

use serde_json::json;

use super::{lines, local, segment};
use l7r_gate_core::ci::fixtures::repo;

const FIRST: &str = "2026-12-21T14:00:30Z";
const AGAIN: &str = "2026-12-21T15:36:11Z";

#[test]
fn a_red_run_then_a_re_snapshot_reads_promoting_since_the_first() {
    let dir = repo("lane-segment-entered");
    let root = dir.path();
    let snapshot = |utc: &str, id: &str, changes: &[&str]| json!({"utc": utc, "event": "snapshot", "tier": "check", "id": id, "changes": changes});
    let red = |id: &str| json!({"event": "run", "tier": "check", "id": id, "code": 2});
    let owed = |id: &str| json!({"event": "owed", "tier": "check", "id": id, "why": "check-red", "repair": "r1"});
    let mut log = vec![
        snapshot(FIRST, "check-1", &["p", "q"]),
        red("check-1"),
        owed("check-1"),
        snapshot(AGAIN, "check-2", &["p", "q", "r"]),
    ];
    lines(root, &log);
    let reads = |at: &str| format!("filings promoting since {} (checking) · ", local(at));
    assert!(
        segment(root).starts_with(&reads(FIRST)),
        "{}",
        segment(root)
    );
    // `p` and `q` ejected: each enters again at the next snapshot, `r` standing since check-2
    log.push(red("check-2"));
    log.push(json!({"event": "eject", "batch": "check-2", "change": "p", "why": "red"}));
    log.push(json!({"event": "eject", "batch": "check-2", "change": "q", "why": "red"}));
    log.push(snapshot(
        "2026-12-21T16:57:06Z",
        "check-3",
        &["p", "q", "r"],
    ));
    lines(root, &log);
    let after = format!(
        "filings promoting since {} (rechecking run #2) · ",
        local(AGAIN)
    );
    assert!(segment(root).starts_with(&after), "{}", segment(root));
}

#[test]
fn a_batch_formed_again_on_its_hand_ins_reads_validating_since_the_first() {
    let dir = repo("lane-segment-entered-batch");
    let root = dir.path();
    let batch = |utc: &str, id: &str| json!({"utc": utc, "event": "batch", "batch": id, "changes": ["a", "b"]});
    let mut log = vec![
        batch(FIRST, "lane-7"),
        json!({"event": "stop", "batch": "lane-7", "why": "rebuild"}),
        batch(AGAIN, "lane-8"),
    ];
    lines(root, &log);
    let reads = |at: &str| {
        format!(
            "promotion queue empty · 2 validating since {} (gate)\n",
            local(at)
        )
    };
    assert_eq!(segment(root), reads(FIRST));
    // both ejected from lane-8 and handed in again: the next batch's own time; a revert that failed ejected nothing
    log.push(json!({"event": "eject", "batch": "lane-8", "change": "a", "why": "refusal"}));
    log.push(json!({"event": "eject", "batch": "lane-8", "change": "b", "why": "refusal"}));
    log.push(json!({"event": "stop", "batch": "lane-8", "why": "rebuild"}));
    log.push(json!({"utc": "2026-12-21T16:00:00Z", "event": "batch", "batch": "lane-9", "changes": ["a", "b"]}));
    log.push(json!({"event": "eject", "batch": "lane-9", "change": "a", "why": "revert"}));
    log.push(json!({"event": "stop", "batch": "lane-9", "why": "rebuild"}));
    log.push(batch("2026-12-21T17:00:00Z", "lane-10"));
    lines(root, &log);
    assert_eq!(segment(root), reads("2026-12-21T16:00:00Z"));
}
