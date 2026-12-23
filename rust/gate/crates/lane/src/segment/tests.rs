// `l7r-gate lane segment` (470 T124, the GM's words by T127) on a real repository: an empty clone, a clone with builders, hand-ins
// and an open batch, each promotion's and the batch's states, a standing hold, and a directory in no repository.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use serde_json::json;

use crate::lane::tests::ask;

// The line after its head, `<Y> / <X> builders` (470 T150, 499 T44, 477 T417; `slots`' own tests read its counts), nothing outside
// a repository.
fn segment(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let rest = said
        .stdout
        .split_once(super::SEP)
        // the held trees with no builder named after it (501 T68)
        .filter(|(head, _)| head.ends_with(" builders") || head.contains(" builders (empty: "));
    assert!(said.stdout.is_empty() || rest.is_some(), "{}", said.stdout);
    rest.map(|(_, r)| r.to_owned()).unwrap_or_default()
}

// 470 T162: a hand-in as `make lane` reads it - a commit with a subject of its own (one main's commit shares reads as carried
// there), its task branch, and its `done` line appended to the pool's log - `feature_task` as `470 T1`.
pub(super) fn hand_in(root: &Path, feature_task: &str) -> String {
    let (feature, task) = feature_task.split_once(' ').unwrap();
    let head = git(root, &["rev-parse", "HEAD"]);
    put(
        root,
        &format!("{feature}-{task}.txt"),
        &format!("h {head}\n"),
    );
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
    let log = root.join(".git").join(l7r_base::names::POOL_LOG);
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
    said_by_date(utc, "+%-I:%M")
}

// What the line says of a lane held since [`HELD_AT`] (511 T19): off, with the day and time.
fn held_off() -> String {
    format!(
        "validation off since {}",
        said_by_date(HELD_AT, "+%a %-I:%M %p")
    )
}

fn said_by_date(utc: &str, format: &str) -> String {
    let done = std::process::Command::new("date")
        .args(["-d", utc, format])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

const HELD_AT: &str = "2026-12-05T00:00:00Z";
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

// 502 T36: the coordinator's watchdog down while the lane runs ends the line, and leaves it once one runs.
#[test]
fn a_watchdog_down_while_the_lane_runs_is_shown() {
    use l7r_lane::lane_wake::{watchdog, CHECK_LOCK, WATCHDOG_LOCK};
    let dir = repo("lane-segment-watchdog");
    let common = dir.path().join(".git");
    put(dir.path(), ".git/l7r-lane/lane.jsonl", "");
    let wake = json!({"t": 1_797_963_900.0, "event": "wake"});
    watchdog::record(&common, &wake).unwrap();
    let hold = |name: &str| {
        let lock = l7r_base::names::lane_dir(&common).join(name);
        l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap()
    };
    let _runner = hold(CHECK_LOCK);
    let since = local("2026-12-22T18:25:00Z");
    let said = segment(dir.path());
    let want = format!(" · watchdog down since {since}\n");
    assert!(said.ends_with(&want), "{said}");
    // a stop that stands is said too, as a stop
    let stop = json!({"t": 1_797_964_200.0, "event": "stop", "reason": "the GM's stop"});
    watchdog::record(&common, &stop).unwrap();
    let said = segment(dir.path());
    let at = local("2026-12-22T18:30:00Z");
    let want = format!(" · watchdog stopped on purpose since {at}\n");
    assert!(said.ends_with(&want), "{said}");
    let _watch = hold(WATCHDOG_LOCK);
    assert!(!segment(dir.path()).contains("watchdog"));
}

#[test]
fn a_promotion_and_an_open_batch_in_review_read_their_counts_and_starts_and_no_builder_count() {
    let dir = repo("lane-segment-full");
    let root = dir.path();
    queued::staged(root);
    // an old done ref on main, landed: counted nowhere
    git(root, &["update-ref", "refs/l7r/done/461-T5", "HEAD"]);
    let a = hand_in(root, "463 T9");
    let b = hand_in(root, "463 T10");
    git(root, &["update-ref", "refs/heads/develop", &b]);
    // a builder in flight: its task branch at its base, on develop, is no hand-in
    git(root, &["update-ref", "refs/heads/task/470-T1", &b]);
    let c = hand_in(root, "463 T11");
    // after the freeze: a hand-in and a filing - the hand-in alone queued (497 T89)
    hand_in(root, "463 T12");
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
    // 470 T129: no batch id, the state in parentheses - the gate beside the owed review runs with it; 494 T47: validation's
    // queue T10, on develop, alone - T11, still on staging, is promotion's
    let want = format!(
        "1 promoting since {} (checking), 1 queued · 1 validating since {} (gate + review), 1 queued\n",
        local(AT),
        local(BATCH_AT)
    );
    assert_eq!(segment(root), want);
    // no running clock: read again, the line is the same
    assert_eq!(segment(root), want);
}

// 497 T89: PROMOTION COUNTS HAND-INS, as validation does. On 2026-12-20 at 11:25Z the line read `26 promoting`: 2 finished tasks, 8
// filings, 11 merges and carries and 5 an ejected change with its revert - the GM read it as 26 tasks soon on develop. Here that
// shape in small: the snapshot holds 2 hand-ins, a filing, a merge that took main, and an ejected hand-in with its revert; after it
// one hand-in and one filing wait. Promotion reads 2 and 1; a round of filings alone says so.
#[test]
fn promotion_counts_hand_ins_less_the_ejected_never_filings_merges_or_reverts() {
    let dir = repo("lane-segment-waiting");
    let root = dir.path();
    queued::staged(root);
    let base = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &base]);
    git(root, &["checkout", "-qb", "side"]);
    commit(root, "m1.txt", "1\n");
    git(root, &["checkout", "-q", "main"]);
    let a = hand_in(root, "463 T9");
    commit(root, "filed.txt", "filed\n");
    git(root, &["merge", "-q", "--no-ff", "-m", "take main", "side"]);
    let ejected = hand_in(root, "463 T10");
    commit(root, "revert.txt", "reverted\n");
    let b = hand_in(root, "463 T11");
    let s = git(root, &["rev-parse", "HEAD"]);
    // no snapshot yet: the three hand-ins wait (staging's chain is six), the ejected one none once its `eject` line stands
    git(root, &["update-ref", "refs/heads/staging", &s]);
    let chain: Vec<String> = git(
        root,
        &["rev-list", "--first-parent", &format!("{base}..{s}")],
    )
    .lines()
    .map(str::to_owned)
    .collect();
    assert_eq!(chain.len(), 6);
    assert_eq!(
        segment(root),
        "promotion: 3 queued · validation queue empty\n"
    );
    let snapshot = json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-2", "snapshot": s, "develop": base, "changes": chain});
    // ejected by a batch of validation's, whose ejection holds no promotion
    let eject = json!({"event": "eject", "batch": "lane-1", "change": ejected, "repair": "r1", "why": "red"});
    lines(root, &[eject.clone(), snapshot.clone()]);
    // after the freeze: a hand-in and a filing
    let c = hand_in(root, "463 T12");
    commit(root, "filed2.txt", "filed\n");
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/staging", &tip]);
    assert_eq!(
        segment(root),
        format!(
            "2 promoting since {} (checking), 1 queued · validation queue empty\n",
            local(AT)
        )
    );
    assert!(chain.contains(&a) && chain.contains(&b) && !chain.contains(&c));
    // a snapshot of the filing alone: filings promoting, the hand-in still queued after it
    let filing = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &c]);
    let only = json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-3", "snapshot": filing, "develop": c, "changes": [filing]});
    lines(
        root,
        &[
            eject,
            snapshot,
            json!({"event": "moved", "tier": "check", "id": "check-2"}),
            only,
        ],
    );
    assert_eq!(
        segment(root),
        format!(
            "filings promoting since {} (checking) · validation: 3 queued\n",
            local(AT)
        )
    );
}

#[test]
fn promotion_reads_its_state_checking_finding_stuck_or_rechecking_and_empty_once_develop_moved() {
    let dir = repo("lane-segment-tier");
    let root = dir.path();
    let tier = |id: &str, event: &str, code: i32| json!({"utc": AT, "event": event, "tier": "check", "id": id, "code": code, "changes": ["p", "q", "r"]});
    let reads = |state: &str| format!("filings promoting since {} ({state}) · ", local(AT));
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
    assert!(segment(root).starts_with(&reads("finding bad commit")));
    lines(
        root,
        &[
            tier("check-1", "snapshot", 0),
            tier("check-1", "run", 1),
            tier("check-1", "attribute", 0),
            json!({"event": "run", "tier": "check", "id": "check-1", "code": 0, "prefix": "abc"}),
        ],
    );
    assert!(segment(root).starts_with(&reads("finding bad commit")));
    // a prefix's red run (the bisection's) alone is the bisection's too, never a red of the snapshot's own run
    lines(
        root,
        &[
            tier("check-2", "snapshot", 0),
            json!({"event": "run", "tier": "check", "id": "check-2", "code": 1, "prefix": "abc"}),
        ],
    );
    assert!(segment(root).starts_with(&reads("finding bad commit")));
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
    assert!(segment(root).starts_with(&reads("finding bad commit run #2")));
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
    assert!(segment(root).starts_with("filings promoting (checking) · "));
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
    let reads = |state: &str| format!("filings promoting since {} ({state}) · ", local(AT));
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
    assert!(segment(root).starts_with(&reads("finding bad commit")));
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
    assert!(segment(root).ends_with(&format!(" · {}\n", held_off())));
    // a hold over an open batch (511 T19; the GM 2026-12-22, of `118 validating since 8:42` a day after validation was switched off)
    lines(root, &[formed, json!({"event": "push", "batch": "lane-7"})]);
    assert!(segment(root).ends_with(&format!(" · {}, 2 queued\n", held_off())));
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
    assert!(segment(root).ends_with(&format!(" · {}, 1 queued\n", held_off())));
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

// 470 T130: the pool's log, one line a value.
fn pool_log(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/builder-pool.log", &text);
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
mod entered;
mod format;
mod held;
mod kept;
mod on_top;
mod outside;
mod queued;
mod rebuild;
mod script;
mod slots;
mod stuck;
mod took;
mod tree_hold;
mod validation_off;
mod waits;
