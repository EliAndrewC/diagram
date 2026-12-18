// `l7r-gate lane segment` (470 T124, the GM's words by T127) on a real repository: an empty clone, a clone with builders, hand-ins
// and an open batch, each promotion's and the batch's states, a standing hold, and a directory in no repository.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use serde_json::json;

use crate::lane::tests::ask;

// The line after its head, `<Y> / <X> builders active` (470 T150, 477 T417; `slots`' own tests read its counts), nothing outside
// a repository.
fn segment(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let rest = said
        .stdout
        .split_once(super::SEP)
        .filter(|(head, _)| head.ends_with(" builders active"));
    assert!(said.stdout.is_empty() || rest.is_some(), "{}", said.stdout);
    rest.map(|(_, r)| r.to_owned()).unwrap_or_default()
}

// 470 T162: a hand-in as `make lane` reads it - a commit with a subject of its own (one main's commit shares reads as carried
// there), its task branch, and its `done` line appended to the pool's log - `feature_task` as `470 T1`.
pub(super) fn hand_in(root: &Path, feature_task: &str) -> String {
    let (feature, task) = feature_task.split_once(' ').unwrap();
    put(root, &format!("{feature}-{task}.txt"), "h\n");
    git(root, &["add", "-A"]);
    git(
        root,
        &["commit", "-qm", &format!("{feature_task}: a hand-in")],
    );
    let c = git(root, &["rev-parse", "HEAD"]);
    git(
        root,
        &[
            "update-ref",
            &format!("refs/heads/task/{feature}-{task}"),
            &c,
        ],
    );
    let log = root.join(".git").join(l7r_shared::names::POOL_LOG);
    let before = std::fs::read_to_string(&log).unwrap_or_default();
    let line = json!({"utc": "2026-12-05T16:00:00Z", "event": "done", "detail": feature_task, "commit": c, "handed_in": true});
    std::fs::write(&log, format!("{before}{line}\n")).unwrap();
    c
}

fn lines(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/l7r-lane/lane.jsonl", &text);
}

// `utc`'s local 12-hour H:MM as `date` reads it, the machine's zone: the line's own reading, asked here of `date` alone.
fn local(utc: &str) -> String {
    let done = std::process::Command::new("date")
        .args(["-d", utc, "+%-I:%M"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

const AT: &str = "2026-12-05T16:55:00Z";
const BATCH_AT: &str = "2026-12-05T16:50:00Z";

// The registry: the reserved trees, a free one and two held.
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
    let a = hand_in(root, "463 T9");
    let b = hand_in(root, "463 T10");
    git(root, &["update-ref", "refs/heads/develop", &b]);
    // a builder in flight: its task branch at its base, on develop, is no hand-in
    git(root, &["update-ref", "refs/heads/task/470-T1", &b]);
    let c = hand_in(root, "463 T11");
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
    // 470 T129: no batch id, the state in parentheses - the gate beside the owed review runs with it; 470 T162: validation's
    // queue `make lane`'s 2 waiting, T10 on develop and T11 still on staging
    let want = format!(
        "1 promoting since {} (checking), 2 queued · 1 validating since {} (gate + review), 2 queued\n",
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
        "promotion: 2 queued · validation queue empty\n"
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
    // 470 T130: the re-check its run 2, past the first said (`run #2`, the GM's form, 470 T131)
    lines(root, &ejected);
    assert!(segment(root).starts_with(&reads("rechecking run #2")));
    let mut again = ejected.to_vec();
    again.push(tier("check-2", "snapshot", 0));
    lines(root, &again);
    assert!(segment(root).starts_with(&reads("rechecking run #2")));
    // the re-check red and ejecting again: run 3 to come, and run 3 once cut; its bisection is no further run
    let mut third = again.clone();
    third.push(tier("check-2", "run", 1));
    third.push(
        json!({"event": "run", "tier": "check", "id": "check-2", "code": 1, "prefix": "abc"}),
    );
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("finding the bad commit run #2")));
    third.push(json!({"event": "eject", "batch": "check-2", "change": "q", "why": "red"}));
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("rechecking run #3")));
    third.push(tier("check-3", "snapshot", 0));
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("rechecking run #3")));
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
#[expect(
    clippy::too_many_lines,
    reason = "one batch walked through every state its lines read"
)]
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
        // the landing after the gate beside the review takes that gate, green, and gates nothing again (468 T214): pushing, no
        // second run
        (
            vec![review.clone(), beside.clone(), taken("review")],
            "pushing",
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
        // a re-run after a fix-up is never the first (470 T131)
        (
            vec![fixup.clone(), taken("fixup"), fixed.clone()],
            "rechecking run #2",
        ),
        (
            vec![fixup.clone(), taken("fixup"), fixed.clone(), check.clone()],
            "rechecking run #2 + fix-up check",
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
            "pushing",
        ),
        // a red gate beside a clear review: the landing reads that red, gating nothing again (468 T214)
        (
            vec![
                review.clone(),
                at("beside", json!({"n": 1, "done": 2})),
                taken("review"),
            ],
            "splitting",
        ),
        // a beside the landing cannot take - dropped, or of an attempt a run already read (`n` not the next) - and the landing gates
        // again, its run counted
        (
            vec![
                review.clone(),
                at("beside", json!({"n": 1, "done": 0, "dropped": true})),
                taken("review"),
            ],
            "gate run #2",
        ),
        (
            vec![
                run(1),
                at("beside", json!({"n": 1, "done": 0})),
                taken("review"),
            ],
            "gate run #3",
        ),
        (vec![run(0)], "pushing"),
        (vec![at("push", json!({}))], "pushing"),
        (vec![fixup.clone(), fixed.clone(), run(1)], "splitting"),
        (vec![run(1), at("attribute", json!({}))], "splitting"),
        (
            vec![run(1), at("run", json!({"n": 2, "code": 0, "prefix": "a"}))],
            "splitting run #2",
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
            "gate run #2",
        ),
        (
            vec![run(1), at("flaky", json!({"again": true}))],
            "gate run #2",
        ),
        // 470 T130: the attempt under way past the first - a re-run after a fix-up, a third gate
        (
            vec![run(1), fixup.clone(), fixed.clone()],
            "rechecking run #2",
        ),
        (
            vec![
                run(1),
                at("again", json!({})),
                run(1),
                at("again", json!({})),
            ],
            "gate run #3",
        ),
        (
            vec![run(1), run(1), at("push", json!({}))],
            "pushing run #2",
        ),
        (vec![run(1), at("flaky", json!({}))], "splitting"),
        (vec![at("owed", json!({"line": "info"}))], "gate"),
        // the gate ended beside nothing else under way: the runner between its steps, its next the landing that takes that gate
        // (468 T214)
        (vec![beside.clone()], "pushing"),
        // ... and its run that took it no second gate run
        (vec![beside.clone(), taken("review"), run(0)], "pushing"),
        (
            vec![beside.clone(), at("carry", json!({})), taken("review")],
            "gate run #2",
        ),
    ] {
        let mut all = vec![formed.clone()];
        all.extend(then.clone());
        lines(root, &all);
        assert_eq!(
            segment(root),
            format!("promotion queue empty · 2 validating since {since} ({state})\n")
        );
    }
    // 470 T131: a review whose reply is recorded runs no more - a line with no time read as replied to, a check by its commit's
    // reply, `fixed` or `voided`; another batch's reply is none of its
    put(
        root,
        ".git/l7r-lane/findings.jsonl",
        &format!(
            "{}\n{}\n",
            json!({"event": "reviewed", "batch": "lane-7", "verdict": "FINDINGS"}),
            json!({"event": "voided", "batch": "lane-7", "commit": "f"})
        ),
    );
    lines(root, &[formed.clone(), review.clone(), check.clone()]);
    assert!(segment(root).ends_with(" (gate)\n"));
    put(
        root,
        ".git/l7r-lane/findings.jsonl",
        &format!(
            "{}\n",
            json!({"event": "reviewed", "batch": "lane-70", "verdict": "CLEAR"})
        ),
    );
    assert!(segment(root).ends_with(" (gate + review + fix-up check)\n"));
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
    let a = hand_in(root, "463 T9");
    git(root, &["update-ref", "refs/heads/develop", &a]);
    git(root, &["update-ref", "refs/heads/staging", &a]);
    assert!(segment(root).ends_with(" · validation: 1 queued\n"));
    put(
        root,
        ".git/l7r-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(" · validation held, 1 queued\n"));
}

#[test]
fn a_start_reads_in_the_zone_given_in_12_hour_form_with_no_date_or_am_pm_and_none_where_date_cannot_read_it(
) {
    assert_eq!(
        super::clock(AT, Some("America/New_York")).as_deref(),
        Some("11:55")
    );
    // 470 T131 (the GM: "I would like to see 12-hour time instead of 24-hour time"): no leading zero, no am/pm
    assert_eq!(
        super::clock("2026-12-05T23:05:00Z", Some("America/New_York")).as_deref(),
        Some("6:05")
    );
    assert_eq!(
        super::clock("2026-12-05T18:57:05Z", Some("America/New_York")).as_deref(),
        Some("1:57")
    );
    assert_eq!(
        super::clock("2026-12-05T05:30:00Z", Some("America/New_York")).as_deref(),
        Some("12:30")
    );
    assert_eq!(super::clock(AT, Some("UTC")).as_deref(), Some("4:55"));
    assert_eq!(super::clock("not a time", None), None);
}

// 470 T130: the repair entries, one a line, `repair` and `why` each.
fn repairs(dir: &Path, entries: &[(&str, &str)]) {
    let text: String = entries
        .iter()
        .map(|(r, why)| json!({"repair": r, "kind": "integrate", "why": why}).to_string() + "\n")
        .collect();
    put(dir, ".git/l7r-lane/repairs.jsonl", &text);
}

// 470 T130: the pool's log, one line a value.
fn pool_log(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/builder-pool.log", &text);
}

// A line of snapshot `check-5`'s, `event` with `extra`.
fn tier5(event: &str, extra: &serde_json::Value) -> serde_json::Value {
    let mut v =
        json!({"utc": AT, "event": event, "tier": "check", "id": "check-5", "changes": ["p", "q"]});
    for (k, x) in extra.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    v
}

// Snapshot `check-5` run red, then `more`.
fn red5(more: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut v = vec![
        tier5("snapshot", &json!({})),
        tier5("run", &json!({"code": 1})),
    ];
    v.extend_from_slice(more);
    v
}

fn reads5(state: &str) -> String {
    format!("2 promoting since {} ({state}) · ", local(AT))
}

#[test]
fn a_stuck_promotion_names_its_cause_from_its_owed_lines_and_the_repair_entries() {
    let dir = repo("lane-segment-stuck-cause");
    let root = dir.path();
    let owed = |extra: serde_json::Value| tier5("owed", &extra);
    repairs(
        root,
        &[
            ("r1", "main"),
            ("r2", "develop"),
            ("r3", "revert"),
            ("r4", "hand-ins"),
        ],
    );
    // the merge that took main found red by the bisection: its integrate entry's `why` main
    lines(
        root,
        &red5(&[
            tier5("attribute", &json!({})),
            owed(json!({"why": "check-red", "repair": "r1"})),
        ]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - main merge red: r1 queued")));
    // the hand-ins' red a red merge of main left behind (477 T79): its integrate entry's `why` hand-ins
    lines(
        root,
        &red5(&[
            tier5("attribute", &json!({})),
            owed(json!({"why": "check-red", "repair": "r4"})),
        ]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - hand-ins red: r4 queued")));
    // develop red alone: its probe, its one repair's `why` develop (a line that owes nothing, the repair already open, the same)
    lines(
        root,
        &red5(&[
            tier5("probe", &json!({"code": 1})),
            owed(json!({"why": "check-red", "repair": "r2", "info": true})),
        ]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 queued")));
    // stuck on its re-check: the run ends the state
    let mut rechecked = vec![
        json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-4", "changes": ["o", "p", "q"]}),
        json!({"event": "eject", "batch": "check-4", "change": "o", "why": "red"}),
    ];
    rechecked.extend(red5(&[
        tier5("probe", &json!({"code": 1})),
        owed(json!({"why": "check-red", "repair": "r2"})),
    ]));
    lines(root, &rechecked);
    assert!(segment(root).starts_with(&reads5("stuck run #2 - develop red: r2 queued")));
    // a revert that cannot be made: its `eject` line `why` revert ejects nothing - no recheck
    let mut cannot = red5(&[
        json!({"event": "eject", "batch": "check-5", "change": "p", "repair": "r3", "why": "revert"}),
        owed(json!({"why": "check-red", "change": "p", "repair": "r3"})),
    ]);
    lines(root, &cannot);
    assert!(segment(root).starts_with(&reads5("stuck - revert failed: r3 queued")));
    // nor does it make the next snapshot a recheck
    cannot.push(
        json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-6", "changes": ["q"]}),
    );
    lines(root, &cannot);
    assert!(segment(root).starts_with(&format!("1 promoting since {} (checking) · ", local(AT))));
    // a task id taken twice (464 T131): the coordinator's to fix
    lines(root, &red5(&[owed(json!({"why": "taken-ids"}))]));
    assert!(segment(root).starts_with(&reads5("stuck - task ID clash: coordinator alerted")));
    // a bisection ending on a change it cannot eject (468 T76): `stuck`, or a later snapshot's `sources`
    lines(
        root,
        &red5(&[owed(
            json!({"why": "check-red", "stuck": "p", "sources": []}),
        )]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - can't eject: arbiter asked")));
    lines(
        root,
        &red5(&[owed(json!({"why": "check-red", "sources": ["x.rs:1"]}))]),
    );
    assert!(segment(root).starts_with(&reads5("stuck - can't eject: arbiter asked")));
    // two causes of one snapshot: each once, in the order owed
    lines(
        root,
        &red5(&[
            owed(json!({"why": "taken-ids"})),
            tier5("probe", &json!({"code": 1})),
            owed(json!({"why": "check-red", "repair": "r2"})),
            owed(json!({"why": "check-red", "repair": "r2", "info": true})),
        ]),
    );
    assert!(segment(root).starts_with(&reads5(
        "stuck - task ID clash: coordinator alerted; develop red: r2 queued"
    )));
    // a repair no entry holds, or an entry of no cause this names: stuck, no cause to name
    repairs(root, &[("r8", "red")]);
    for r in ["r9", "r8"] {
        lines(
            root,
            &red5(&[owed(json!({"why": "check-red", "repair": r}))]),
        );
        assert!(segment(root).starts_with(&reads5("stuck")));
    }
}

#[test]
fn a_stuck_cause_reads_its_repair_queued_running_ended_or_handed_in_from_the_logs_and_the_registry()
{
    let dir = repo("lane-segment-stuck-repair");
    let root = dir.path();
    pool(root, "x");
    repairs(root, &[("r2", "develop")]);
    let tier = red5(&[
        tier5("probe", &json!({"code": 1})),
        tier5("owed", &json!({"why": "check-red", "repair": "r2"})),
    ]);
    lines(root, &tier);
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 queued")));
    let b1 = root.join("b1").display().to_string();
    let b3 = root.join("b3").display().to_string();
    let brief = |tree: &str, at: &str| json!({"utc": at, "event": "brief", "tree": tree, "repair": "r2", "kind": "fix"});
    // briefed into b1, which the registry holds
    pool_log(root, &[brief(&b1, "2026-12-05T17:00:00Z")]);
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 running")));
    // a brief whose tree is free again, nothing handed in: queued
    pool_log(root, &[brief(&b3, "2026-12-05T17:00:00Z")]);
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 queued")));
    // its builder ended with nothing handed in: the runner's `woke` move
    pool_log(root, &[brief(&b1, "2026-12-05T17:00:00Z")]);
    let mut woke = tier.clone();
    woke.push(
        json!({"utc": "2026-12-05T17:10:00Z", "event": "move", "move": "woke", "repair": "r2"}),
    );
    woke.push(
        json!({"utc": "2026-12-05T17:11:00Z", "event": "move", "move": "woke", "repair": "r7"}),
    );
    lines(root, &woke);
    assert!(segment(root).starts_with(&reads5(
        "stuck - develop red: r2 ended, coordinator alerted"
    )));
    // briefed again after the alert: running
    pool_log(
        root,
        &[
            brief(&b1, "2026-12-05T17:00:00Z"),
            brief(&b1, "2026-12-05T17:20:00Z"),
        ],
    );
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 running")));
    // handed in: on staging, the next snapshot to come
    pool_log(
        root,
        &[
            brief(&b1, "2026-12-05T17:20:00Z"),
            json!({"utc": "2026-12-05T17:30:00Z", "event": "done", "repair_of": "r2", "handed_in": true}),
            json!({"utc": "2026-12-05T17:40:00Z", "event": "done", "repair_of": "r5"}),
        ],
    );
    assert!(segment(root).starts_with(&reads5("stuck - develop red: r2 handed in")));
}

#[test]
fn a_taking_of_main_in_conflict_reads_stuck_main_conflict_until_staging_holds_that_main_or_main_is_taken(
) {
    let dir = repo("lane-segment-conflict");
    let root = dir.path();
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    git(root, &["update-ref", "refs/heads/staging", &base]);
    git(root, &["checkout", "-qb", "side"]);
    commit(root, "m.txt", "m\n");
    let main = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    let conflict =
        json!({"event": "take-main", "main": main, "conflict": ["a.rs"], "repair": "r4"});
    lines(root, std::slice::from_ref(&conflict));
    assert_eq!(
        segment(root),
        "promotion queue empty (stuck - main conflict: r4 queued) · validation queue empty\n"
    );
    // a conflict line naming no repair: the cause alone
    let unnamed = json!({"event": "take-main", "main": main, "conflict": ["a.rs"]});
    lines(root, &[unnamed]);
    assert!(segment(root).starts_with("promotion queue empty (stuck - main conflict) · "));
    // beside a snapshot under way: the conflict alone, never the state it was in (489 T72)
    lines(
        root,
        &[
            conflict.clone(),
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-7", "changes": ["p"]}),
        ],
    );
    assert!(segment(root).starts_with(&format!(
        "1 promoting since {} (stuck - main conflict: r4 queued) · ",
        local(AT)
    )));
    // beside a stuck snapshot: one more cause
    repairs(root, &[("r2", "develop")]);
    let mut both = vec![conflict.clone()];
    both.extend(red5(&[tier5(
        "owed",
        &json!({"why": "check-red", "repair": "r2"}),
    )]));
    lines(root, &both);
    assert!(segment(root).starts_with(&format!(
        "2 promoting since {} (stuck - develop red: r2 queued; main conflict: r4 queued) · ",
        local(AT)
    )));
    // a later tip of main taken clean: the conflict no longer stands
    lines(
        root,
        &[
            conflict.clone(),
            json!({"event": "take-main", "main": "x", "to": "y"}),
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
    // the repair handed in: staging holds that tip of main, though no later take-main line was written
    git(root, &["update-ref", "refs/heads/staging", &main]);
    git(root, &["update-ref", "refs/heads/develop", &main]);
    lines(root, &[conflict]);
    assert!(segment(root).starts_with("promotion queue empty · "));
}

// A line of the tier review's replies (`l7r-lane/findings.jsonl`), not of the lane's log: marked by [`REPLY`].
fn reply(mut v: serde_json::Value) -> serde_json::Value {
    v[REPLY] = json!(true);
    v
}

// The mark [`reply`] puts on a line, taken off before it is written.
const REPLY: &str = "to-findings";

// 470 T131: lane-214's own lines (2026-12-05) in the order written, each with the reading after it - `None` where none is asked.
fn lane_214() -> Vec<(serde_json::Value, Option<&'static str>)> {
    let b = "lane-214";
    let fix = "66608815f9e54df1b411cd01613bc6c249ec6e07";
    let owed = |utc: &str| json!({"utc": utc, "event": "owed", "batch": b, "line": "lane: ...", "moved": true});
    let dispatch =
        |utc: &str| json!({"utc": utc, "event": "move", "move": "dispatch", "batch": b, "pid": 1});
    vec![
        (
            json!({"utc": "2026-12-05T18:57:05Z", "event": "batch", "batch": b, "mode": "snapshot", "changes": ["c1", "c2", "c3", "c4"]}),
            Some("gate"),
        ),
        (
            json!({"utc": "2026-12-05T18:57:13Z", "event": "owed", "batch": b, "line": "waits", "review": "/r/lane-214.md", "moved": true}),
            None,
        ),
        (dispatch("2026-12-05T18:57:13Z"), Some("gate + review")),
        (
            json!({"utc": "2026-12-05T19:03:59Z", "event": "fixup", "batch": b, "n": 1, "repair": "r255", "early": true}),
            None,
        ),
        (owed("2026-12-05T19:03:59Z"), None),
        (owed("2026-12-05T19:06:59Z"), Some("gate + review + fix-up")),
        (
            json!({"utc": "2026-12-05T19:07:05Z", "event": "beside", "batch": b, "n": 1, "done": 2, "t0": "2026-12-05T18:57:13.176Z", "t1": "2026-12-05T19:07:05.033Z", "minutes": 9.9}),
            Some("review + fix-up"),
        ),
        (owed("2026-12-05T19:07:23Z"), None),
        (dispatch("2026-12-05T19:07:23Z"), Some("review + fix-up")),
        // the review's reply recorded red: the review has ended
        (
            reply(
                json!({"utc": "2026-12-05T19:08:57Z", "event": "reviewed", "batch": b, "findings": ["f260", "f261"], "verdict": "FINDINGS"}),
            ),
            Some("fix-up"),
        ),
        (owed("2026-12-05T19:09:10Z"), None),
        (dispatch("2026-12-05T19:09:10Z"), Some("fix-up")),
        (
            json!({"utc": "2026-12-05T19:24:25Z", "event": "taken", "batch": b, "why": "fixup"}),
            None,
        ),
        // the re-run after the fix-up: the gate's second run (the GM's '(gate run #2)')
        (
            json!({"utc": "2026-12-05T19:24:25Z", "event": "fixed", "batch": b, "commit": fix, "code": 0}),
            Some("rechecking run #2"),
        ),
        (
            json!({"utc": "2026-12-05T19:24:26Z", "event": "owed", "batch": b, "line": "waits", "review": "/r/lane-214-fixup.md", "fixup": fix, "moved": true}),
            None,
        ),
        // ~19:25Z: it read '(rechecking + review + fix-up check)', the review long ended
        (
            dispatch("2026-12-05T19:24:26Z"),
            Some("rechecking run #2 + fix-up check"),
        ),
        // the fix-up check's reply recorded
        (
            reply(
                json!({"utc": "2026-12-05T19:25:27Z", "event": "fixed", "batch": b, "ids": ["f261"], "open": [], "commit": fix, "checked": true}),
            ),
            Some("rechecking run #2"),
        ),
        // the re-run ended green, the fix-up check answered: the landing that takes it comes next, no third gate (468 T214: the
        // run that took it gated nothing, its 1.4 minutes the push checks)
        (
            json!({"utc": "2026-12-05T19:27:50Z", "event": "beside", "batch": b, "n": 1, "head": fix, "done": 0, "minutes": 3.4}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T19:27:59Z", "event": "taken", "batch": b, "why": "review"}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T19:29:27Z", "event": "run", "batch": b, "n": 1, "code": 0, "minutes": 1.4, "red": []}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T19:29:27Z", "event": "push", "batch": b, "code": 0}),
            Some("pushing run #2"),
        ),
        (
            json!({"utc": "2026-12-05T19:29:29Z", "event": "landed", "batch": b, "runs": 1}),
            Some(""),
        ),
    ]
}

#[test]
fn lane_214_reads_its_review_ended_at_its_reply_and_each_gate_run_after_the_first_numbered() {
    let dir = repo("lane-segment-lane-214");
    let root = dir.path();
    let since = local("2026-12-05T18:57:05Z");
    let (mut lane, mut found) = (Vec::new(), String::new());
    // every reading at once, so a red names each line read wrong
    let (mut got, mut want) = (Vec::new(), Vec::new());
    for (line, reads) in lane_214() {
        if line[REPLY] == true {
            let mut l = line.clone();
            l.as_object_mut().unwrap().remove(REPLY);
            found.push_str(&l.to_string());
            found.push('\n');
            put(root, ".git/l7r-lane/findings.jsonl", &found);
        } else {
            lane.push(line.clone());
        }
        lines(root, &lane);
        let Some(state) = reads else { continue };
        want.push(if state.is_empty() {
            format!(
                "{}: promotion queue empty · validation queue empty\n",
                line["utc"]
            )
        } else {
            format!(
                "{}: promotion queue empty · 4 validating since {since} ({state})\n",
                line["utc"]
            )
        });
        got.push(format!("{}: {}", line["utc"], segment(root)));
    }
    assert_eq!(got, want);
}

mod active;
mod held;
mod kept;
mod on_top;
mod outside;
mod queued;
mod rebuild;
mod script;
mod slots;
mod took;
mod tree_hold;
mod validation_off;
