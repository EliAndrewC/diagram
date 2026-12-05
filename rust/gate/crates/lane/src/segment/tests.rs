//! `l7r-gate lane segment` (470 T124) on a real repository: an empty clone, a clone with builders, hand-ins and an open batch,
//! each tier's and the batch's states, a standing hold, and a directory in no repository.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use serde_json::json;

use crate::lane::tests::ask;

fn segment(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

fn lines(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/l7r-lane/lane.jsonl", &text);
}

/// The registry: the reserved trees, a free one and two held.
fn pool(dir: &Path, base: &str) {
    let root = dir.display();
    let registry = json!({"trees": [
        {"tree": format!("{root}/coordinator"), "feature": "", "tasks": ["coordinator"], "since": "x"},
        {"tree": format!("{root}/land"), "feature": "", "tasks": ["lane"], "since": "x"},
        {"tree": format!("{root}/check"), "feature": "", "tasks": ["check"], "since": "x"},
        {"tree": format!("{root}/b1"), "feature": "470", "tasks": ["T1"], "since": "x", "start": "develop", "base": base},
        {"tree": format!("{root}/b2"), "feature": "468", "tasks": ["T2"], "since": "x", "start": "develop", "base": base},
        {"tree": format!("{root}/b3"), "feature": "", "tasks": [], "since": "x"},
    ]});
    put(dir, ".git/builder-pool.json", &format!("{registry:#}"));
}

#[test]
fn an_empty_clone_reads_every_part_idle() {
    let dir = repo("lane-segment-empty");
    assert_eq!(segment(dir.path()), "b 0 · tier idle · lane idle\n");
}

#[test]
fn a_directory_in_no_repository_prints_nothing() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-segment-nowhere");
    assert_eq!(segment(dir.path()), "");
}

#[test]
fn builders_hand_ins_and_an_open_batch_in_review_are_counted_each_where_it_stands() {
    let dir = repo("lane-segment-full");
    let root = dir.path();
    // an old done ref on main, landed: counted nowhere
    git(root, &["update-ref", "refs/l7r/done/461-T5", "HEAD"]);
    commit(root, "a.txt", "a\n");
    let a = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/task/463-T9", &a]);
    commit(root, "b.txt", "b\n");
    let b = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/task/463-T10", &b]);
    git(root, &["update-ref", "refs/heads/develop", &b]);
    // a builder in flight: its task branch at its base, on develop, is no hand-in
    git(root, &["update-ref", "refs/heads/task/470-T1", &b]);
    commit(root, "c.txt", "c\n");
    let c = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/task/463-T11", &c]);
    git(root, &["update-ref", "refs/heads/staging", &c]);
    pool(root, &b);
    lines(
        root,
        &[
            json!({"event": "batch", "batch": "lane-4", "changes": ["x"]}),
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"event": "batch", "batch": "lane-5", "changes": [a]}),
            json!({"event": "owed", "batch": "lane-5", "line": "waits", "review": "bundle.md"}),
            json!({"event": "snapshot", "tier": "check", "id": "check-1", "changes": [c]}),
            // another batch's line after it is not its
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"event": "move", "move": "moot", "batch": "lane-4"}),
        ],
    );
    // a torn line of either tier is skipped
    let text = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    put(
        root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{text}{{\"tier\":\"check\",\n{{\"batch\":\"lane-\n"),
    );
    assert_eq!(
        segment(root),
        "b 2 · tier promoting 1 · lane lane-5 review 1 +1\n"
    );
}

#[test]
fn the_correctness_tier_reads_idle_once_develop_moved_and_red_on_a_red_run() {
    let dir = repo("lane-segment-tier");
    let root = dir.path();
    let tier = |id: &str, event: &str, code: i32| json!({"event": event, "tier": "check", "id": id, "code": code});
    lines(
        root,
        &[
            tier("check-1", "snapshot", 0),
            tier("check-1", "run", 0),
            tier("check-1", "moved", 0),
        ],
    );
    assert!(segment(root).contains(" · tier idle · "));
    lines(
        root,
        &[tier("check-1", "snapshot", 0), tier("check-1", "run", 1)],
    );
    assert!(segment(root).contains(" · tier red · "));
    // a prefix's red run (the bisection's) is not the snapshot's own
    lines(
        root,
        &[
            tier("check-2", "snapshot", 0),
            json!({"event": "run", "tier": "check", "id": "check-2", "code": 1, "prefix": "abc"}),
        ],
    );
    assert!(segment(root).contains(" · tier promoting · "));
}

#[test]
fn a_tier_stopped_mid_snapshot_reads_stopped_until_its_runner_starts_again() {
    let dir = repo("lane-segment-tier-stop");
    let root = dir.path();
    let tier = |event: &str, extra: serde_json::Value| {
        let mut v = json!({"event": event, "tier": "check", "id": "check-3"});
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        v
    };
    let stop = json!({"event": "stop", "tier": "check", "pid": 9, "why": "make lane-stop NOW=1"});
    let start = json!({"event": "start", "tier": "check", "pid": 10, "why": "make lane-start"});
    // f257: a snapshot with no run or move of its own, then the runner's stop - nothing runs
    lines(root, &[tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).contains(" · tier stopped · "));
    // started again after the stop: it runs
    lines(
        root,
        &[tier("snapshot", json!({})), stop.clone(), start.clone()],
    );
    assert!(segment(root).contains(" · tier promoting · "));
    // a start before the snapshot is not the newest: the stop after it still reads stopped
    lines(root, &[start, tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).contains(" · tier stopped · "));
    // a red run or a move of its own stands over a later stop
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 1})),
            stop.clone(),
        ],
    );
    assert!(segment(root).contains(" · tier red · "));
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 0})),
            tier("moved", json!({})),
            stop,
        ],
    );
    assert!(segment(root).contains(" · tier idle · "));
}

#[test]
fn a_batch_reads_its_state_and_a_landed_batch_or_a_hold_its_lane_idle_or_held() {
    let dir = repo("lane-segment-batch");
    let root = dir.path();
    let formed = json!({"event": "batch", "batch": "lane-7", "changes": ["a", "b"]});
    for (then, word) in [
        (json!({"event": "carry", "batch": "lane-7"}), "gating"),
        (json!({"event": "fixup", "batch": "lane-7"}), "fix-up"),
        (json!({"event": "push", "batch": "lane-7"}), "pushing"),
        (
            json!({"event": "run", "batch": "lane-7", "code": 1}),
            "halving",
        ),
        (json!({"event": "owed", "batch": "lane-7"}), "carrying"),
    ] {
        lines(root, &[formed.clone(), then]);
        let got = segment(root);
        assert_eq!(got, format!("b 0 · tier idle · lane lane-7 {word} 2\n"));
    }
    lines(
        root,
        &[
            formed.clone(),
            json!({"event": "landed", "batch": "lane-7"}),
        ],
    );
    assert!(segment(root).ends_with(" · lane idle\n"));
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(" · lane held\n"));
    // a hold over an open batch: the batch, which still finishes
    lines(root, &[formed, json!({"event": "push", "batch": "lane-7"})]);
    assert!(segment(root).ends_with(" · lane lane-7 pushing 2\n"));
}
