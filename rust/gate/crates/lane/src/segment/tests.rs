//! `l7r-gate lane segment` (470 T124, the GM's words by T127) on a real repository: an empty clone, a clone with builders, hand-ins
//! and an open batch, each promotion's and the batch's states, a standing hold, and a directory in no repository.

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

/// `utc`'s local HH:MM as `date` reads it, the machine's zone: the line's own reading, asked here of `date` alone.
fn local(utc: &str) -> String {
    let done = std::process::Command::new("date")
        .args(["-d", utc, "+%H:%M"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

const AT: &str = "2026-12-05T16:55:00Z";
const BATCH_AT: &str = "2026-12-05T16:50:00Z";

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
fn an_empty_clone_reads_both_queues_empty() {
    let dir = repo("lane-segment-empty");
    assert_eq!(
        segment(dir.path()),
        "promotion queue empty · validation queue empty\n"
    );
}

#[test]
fn a_directory_in_no_repository_prints_nothing() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-segment-nowhere");
    assert_eq!(segment(dir.path()), "");
}

#[test]
fn a_promotion_and_an_open_batch_in_review_read_their_counts_and_starts_and_no_builder_count() {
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
    // after the freeze: a hand-in and a filing, no task branch, each one of staging's changes waiting
    commit(root, "d.txt", "d\n");
    commit(root, "specs.txt", "filed\n");
    let e = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &e]);
    pool(root, &b);
    lines(
        root,
        &[
            json!({"event": "batch", "batch": "lane-4", "changes": ["x"]}),
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-5", "changes": [a]}),
            json!({"event": "owed", "batch": "lane-5", "line": "waits", "review": "bundle.md"}),
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": c, "develop": b, "changes": [c]}),
            // another batch's line after it is not its
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"event": "move", "move": "moot", "batch": "lane-4"}),
        ],
    );
    // a torn line of either stage is skipped
    let text = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    put(
        root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{text}{{\"tier\":\"check\",\n{{\"batch\":\"lane-\n"),
    );
    // 470 T129: no batch id, the state in parentheses - the gate beside the owed review runs with it
    let want = format!(
        "1 promoting since {} (checking), 2 waiting · 1 validating since {} (gate + review), 1 waiting\n",
        local(AT),
        local(BATCH_AT)
    );
    assert_eq!(segment(root), want);
    // no running clock: read again, the line is the same
    assert_eq!(segment(root), want);
}

#[test]
fn promotion_waiting_counts_staging_first_parent_chain_a_merge_that_took_main_one() {
    let dir = repo("lane-segment-waiting");
    let root = dir.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    git(root, &["checkout", "-qb", "side"]);
    commit(root, "m1.txt", "1\n");
    commit(root, "m2.txt", "2\n");
    git(root, &["checkout", "-q", "main"]);
    commit(root, "s.txt", "s\n");
    git(root, &["merge", "-q", "--no-ff", "-m", "take main", "side"]);
    let s = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &s]);
    // no snapshot yet: staging's two changes wait (the merge is one, its side's commits none)
    assert_eq!(
        segment(root),
        "promotion: 2 waiting · validation queue empty\n"
    );
    // a green move: develop at the snapshot, nothing waits
    git(root, &["update-ref", "refs/heads/develop", &s]);
    lines(
        root,
        &[
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-2", "snapshot": s, "changes": ["p", "q"]}),
            json!({"event": "run", "tier": "check", "id": "check-2", "code": 0}),
            json!({"event": "moved", "tier": "check", "id": "check-2"}),
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
}

#[test]
fn promotion_reads_its_state_checking_finding_stuck_or_rechecking_and_empty_once_develop_moved() {
    let dir = repo("lane-segment-tier");
    let root = dir.path();
    let tier = |id: &str, event: &str, code: i32| json!({"utc": AT, "event": event, "tier": "check", "id": id, "code": code, "changes": ["p", "q", "r"]});
    let reads = |state: &str| format!("3 promoting since {} ({state}) · ", local(AT));
    lines(
        root,
        &[
            tier("check-1", "snapshot", 0),
            tier("check-1", "run", 0),
            tier("check-1", "moved", 0),
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
    // its checks under way; none waiting is said by no count (the GM: no '0 waiting')
    lines(root, &[tier("check-1", "snapshot", 0)]);
    assert!(segment(root).starts_with(&reads("checking")));
    // red: placing and bisecting, until its ejection or its owed line
    lines(
        root,
        &[tier("check-1", "snapshot", 0), tier("check-1", "run", 1)],
    );
    assert!(segment(root).starts_with(&reads("finding the bad commit")));
    lines(
        root,
        &[
            tier("check-1", "snapshot", 0),
            tier("check-1", "run", 1),
            tier("check-1", "attribute", 0),
            json!({"event": "run", "tier": "check", "id": "check-1", "code": 0, "prefix": "abc"}),
        ],
    );
    assert!(segment(root).starts_with(&reads("finding the bad commit")));
    // a prefix's red run (the bisection's) alone is the bisection's too, never a red of the snapshot's own run
    lines(
        root,
        &[
            tier("check-2", "snapshot", 0),
            json!({"event": "run", "tier": "check", "id": "check-2", "code": 1, "prefix": "abc"}),
        ],
    );
    assert!(segment(root).starts_with(&reads("finding the bad commit")));
    // red, owed with nothing ejected: stuck until staging moves, a runner's later stop or start no matter
    let owed = json!({"event": "owed", "tier": "check", "id": "check-1", "why": "check-red"});
    let stuck = [
        tier("check-1", "snapshot", 0),
        tier("check-1", "run", 1),
        owed.clone(),
    ];
    lines(root, &stuck);
    assert!(segment(root).starts_with(&reads("stuck")));
    let mut stopped = stuck.to_vec();
    stopped.push(json!({"event": "stop", "tier": "check", "pid": 9}));
    lines(root, &stopped);
    assert!(segment(root).starts_with(&reads("stuck")));
    // an ejection: rechecking, both before the next snapshot and through it
    let ejected = [
        tier("check-1", "snapshot", 0),
        tier("check-1", "run", 1),
        json!({"event": "revert", "branch": "refs/heads/staging"}),
        json!({"event": "eject", "batch": "check-1", "change": "p", "why": "red"}),
        owed,
    ];
    lines(root, &ejected);
    assert!(segment(root).starts_with(&reads("rechecking")));
    let mut again = ejected.to_vec();
    again.push(tier("check-2", "snapshot", 0));
    lines(root, &again);
    assert!(segment(root).starts_with(&reads("rechecking")));
    // the snapshot after that one checks as any other: the ejection was two snapshots back
    again.push(tier("check-2", "run", 0));
    again.push(tier("check-2", "moved", 0));
    again.push(tier("check-3", "snapshot", 0));
    lines(root, &again);
    assert!(segment(root).starts_with(&reads("checking")));
    // a batch's ejection is the validation's, not a recheck of the promotion's
    lines(
        root,
        &[
            json!({"event": "eject", "batch": "lane-3", "change": "p", "why": "red"}),
            tier("check-4", "snapshot", 0),
        ],
    );
    assert!(segment(root).starts_with(&reads("checking")));
    // a snapshot line with no time: no start to show
    lines(
        root,
        &[json!({"event": "snapshot", "tier": "check", "id": "check-3", "changes": ["p"]})],
    );
    assert!(segment(root).starts_with("1 promoting (checking) · "));
}

#[test]
fn a_promotion_stopped_mid_snapshot_reads_stopped_until_its_runner_starts_again() {
    let dir = repo("lane-segment-tier-stop");
    let root = dir.path();
    let tier = |event: &str, extra: serde_json::Value| {
        let mut v =
            json!({"utc": AT, "event": event, "tier": "check", "id": "check-3", "changes": ["p"]});
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        v
    };
    let stop = json!({"event": "stop", "tier": "check", "pid": 9, "why": "make lane-stop NOW=1"});
    let start = json!({"event": "start", "tier": "check", "pid": 10, "why": "make lane-start"});
    let reads = |state: &str| format!("1 promoting since {} ({state}) · ", local(AT));
    // f257: a snapshot with no run or move of its own, then the runner's stop - nothing runs
    lines(root, &[tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).starts_with(&reads("stopped")));
    // started again after the stop: it runs
    lines(
        root,
        &[tier("snapshot", json!({})), stop.clone(), start.clone()],
    );
    assert!(segment(root).starts_with(&reads("checking")));
    // a start before the snapshot is not the newest: the stop after it still reads stopped
    lines(root, &[start, tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).starts_with(&reads("stopped")));
    // the round arbiter's stop of the snapshot itself (`id`, `why` arbiter) is no runner's stop
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 1})),
            tier("stop", json!({"batch": "check-3", "why": "arbiter"})),
        ],
    );
    assert!(segment(root).starts_with(&reads("finding the bad commit")));
    // a bisection stopped by the runner's stop reads stopped
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 1})),
            stop.clone(),
        ],
    );
    assert!(segment(root).starts_with(&reads("stopped")));
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 0})),
            tier("moved", json!({})),
            stop,
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
}

#[test]
fn a_batch_reads_its_state_from_its_lines_and_a_landed_batch_or_a_hold_its_queue() {
    let dir = repo("lane-segment-batch");
    let root = dir.path();
    let formed =
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-7", "changes": ["a", "b"]});
    let since = local(BATCH_AT);
    let at = |event: &str, extra: serde_json::Value| {
        let mut v = json!({"event": event, "batch": "lane-7"});
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        v
    };
    let review = at("owed", json!({"review": "lane-7.md"}));
    let check = at("owed", json!({"review": "lane-7-fixup.md", "fixup": "f"}));
    let beside = at("beside", json!({"n": 1, "done": 0}));
    let fixup = at("fixup", json!({"n": 1}));
    let fixed = at("fixed", json!({"commit": "f", "code": 0}));
    let taken = |why: &str| at("taken", json!({ "why": why }));
    let run = |code: i32| at("run", json!({ "n": 1, "code": code }));
    // lane-211's own lines (2026-12-05), each prefix of them read in turn, and the other stages' ends
    for (then, state) in [
        (vec![], "gate"),
        (vec![at("carry", json!({}))], "gate"),
        (vec![review.clone()], "gate + review"),
        (vec![review.clone(), beside.clone()], "review"),
        (
            vec![review.clone(), fixup.clone()],
            "gate + review + fix-up",
        ),
        (
            vec![review.clone(), beside.clone(), taken("review")],
            "gate",
        ),
        (
            vec![
                review.clone(),
                beside.clone(),
                taken("review"),
                run(0),
                fixup.clone(),
            ],
            "fix-up",
        ),
        (
            vec![fixup.clone(), taken("fixup"), fixed.clone()],
            "rechecking",
        ),
        (
            vec![fixup.clone(), taken("fixup"), fixed.clone(), check.clone()],
            "rechecking + fix-up check",
        ),
        (
            vec![fixup.clone(), fixed.clone(), check.clone(), beside.clone()],
            "fix-up check",
        ),
        (
            vec![
                fixed.clone(),
                check.clone(),
                beside.clone(),
                taken("review"),
            ],
            "gate",
        ),
        (vec![run(0)], "pushing"),
        (vec![at("push", json!({}))], "pushing"),
        (vec![fixup.clone(), fixed.clone(), run(1)], "splitting"),
        (vec![run(1), at("attribute", json!({}))], "splitting"),
        (
            vec![run(1), at("run", json!({"n": 2, "code": 0, "prefix": "a"}))],
            "splitting",
        ),
        (
            vec![run(1), at("eject", json!({"change": "a"}))],
            "ejecting",
        ),
        (
            vec![
                run(1),
                at("eject", json!({"change": "a"})),
                at("again", json!({})),
            ],
            "gate",
        ),
        (vec![run(1), at("flaky", json!({"again": true}))], "gate"),
        (vec![run(1), at("flaky", json!({}))], "splitting"),
        (vec![at("owed", json!({"line": "info"}))], "gate"),
    ] {
        let mut all = vec![formed.clone()];
        all.extend(then.clone());
        lines(root, &all);
        assert_eq!(
            segment(root),
            format!("promotion queue empty · 2 validating since {since} ({state})\n")
        );
    }
    lines(
        root,
        &[
            formed.clone(),
            json!({"event": "landed", "batch": "lane-7"}),
        ],
    );
    assert!(segment(root).ends_with(" · validation queue empty\n"));
    lines(
        root,
        &[formed.clone(), at("stop", json!({"why": "arbiter"}))],
    );
    assert!(segment(root).ends_with(" · validation queue empty\n"));
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(" · validation held\n"));
    // a hold over an open batch: the batch, which still finishes
    lines(root, &[formed, json!({"event": "push", "batch": "lane-7"})]);
    assert!(segment(root).ends_with(&format!(" · 2 validating since {since} (pushing)\n")));
}

#[test]
fn hand_ins_on_develop_with_no_batch_read_waiting_or_held_waiting() {
    let dir = repo("lane-segment-develop");
    let root = dir.path();
    commit(root, "a.txt", "a\n");
    let a = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/task/463-T9", &a]);
    git(root, &["update-ref", "refs/heads/develop", &a]);
    git(root, &["update-ref", "refs/heads/staging", &a]);
    assert!(segment(root).ends_with(" · validation: 1 waiting\n"));
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(" · validation held, 1 waiting\n"));
}

#[test]
fn a_start_reads_in_the_zone_given_with_no_date_or_am_pm_and_none_where_date_cannot_read_it() {
    assert_eq!(
        super::clock(AT, Some("America/New_York")).as_deref(),
        Some("11:55")
    );
    assert_eq!(
        super::clock("2026-12-05T23:05:00Z", Some("America/New_York")).as_deref(),
        Some("18:05")
    );
    assert_eq!(super::clock(AT, Some("UTC")).as_deref(), Some("16:55"));
    assert_eq!(super::clock("not a time", None), None);
}
