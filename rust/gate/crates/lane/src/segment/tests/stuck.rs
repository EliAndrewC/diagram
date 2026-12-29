// A stuck promotion names each cause and where its repair stands, from its `owed` lines, the repair entries, the pool's log and
// the registry; and a conflict of main's merge reads as main's change waiting, never as promotion stuck.

use std::path::Path;

use crate::asks::tests::{checkout, commit, point, repo, tip};
use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use super::{lines, local, pool, pool_log, segment, AT};

// The repair entries, one a line, `repair` and `why` each.
pub(super) fn repairs(dir: &Path, entries: &[(&str, &str)]) {
    let text: String = entries
        .iter()
        .map(|(r, why)| json!({"repair": r, "kind": "integrate", "why": why}).to_string() + "\n")
        .collect();
    put(dir, ".git/karo-lane/repairs.jsonl", &text);
}

// A line of snapshot `check-5`'s, `event` with `extra`.
pub(super) fn tier5(event: &str, extra: &serde_json::Value) -> serde_json::Value {
    let mut v =
        json!({"utc": AT, "event": event, "tier": "check", "id": "check-5", "changes": ["p", "q"]});
    for (k, x) in extra.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    v
}

// Snapshot `check-5` run red, then `more`.
pub(super) fn red5(more: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut v = vec![
        tier5("snapshot", &json!({})),
        tier5("run", &json!({"code": 1})),
    ];
    v.extend_from_slice(more);
    v
}

pub(super) fn reads5(state: &str) -> String {
    format!("filings promoting since {} ({state}) · ", local(AT))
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
    // the hand-ins' red that a red merge of main left behind: its integrate entry's `why` hand-ins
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
    assert!(segment(root).starts_with(&format!(
        "filings promoting since {} (checking) · ",
        local(AT)
    )));
    // a task id taken twice: the coordinator's to fix
    lines(root, &red5(&[owed(json!({"why": "taken-ids"}))]));
    assert!(segment(root).starts_with(&reads5("stuck - task ID clash: coordinator alerted")));
    // a feature closed without its report: the coordinator's to pay
    lines(root, &red5(&[owed(json!({"why": "closing-owed"}))]));
    assert!(segment(root).starts_with(&reads5("stuck - closing owed: coordinator alerted")));
    // a bisection ending on a change it cannot eject: `stuck`, or a later snapshot's `sources`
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
fn a_taking_of_main_in_conflict_reads_as_main_waiting_until_staging_holds_that_main_or_main_is_taken(
) {
    let dir = repo("lane-segment-conflict");
    let root = dir.path();
    let base = tip(root, "HEAD");
    point(root, "refs/heads/develop", &base);
    point(root, "refs/heads/staging", &base);
    checkout(root, "side");
    commit(root, "m.txt");
    let main = tip(root, "HEAD");
    checkout(root, "main");
    let conflict =
        json!({"event": "take-main", "main": main, "conflict": ["a.rs"], "repair": "r4"});
    lines(root, std::slice::from_ref(&conflict));
    assert_eq!(
        segment(root),
        "promotion queue empty · main change waiting on r4 (queued) · validation queue empty\n"
    );
    // a conflict line naming no repair
    let unnamed = json!({"event": "take-main", "main": main, "conflict": ["a.rs"]});
    lines(root, &[unnamed]);
    assert!(segment(root)
        .starts_with("promotion queue empty · main change waiting on its conflict's repair · "));
    // beside a snapshot under way: promotion goes on, its own state said
    lines(
        root,
        &[
            conflict.clone(),
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-7", "changes": ["p"]}),
        ],
    );
    assert!(segment(root).starts_with(&format!(
        "filings promoting since {} (checking) · main change waiting on r4 (queued) · ",
        local(AT)
    )));
    // beside a stuck snapshot: no cause of its
    repairs(root, &[("r2", "develop")]);
    let mut both = vec![conflict.clone()];
    both.extend(red5(&[tier5(
        "owed",
        &json!({"why": "check-red", "repair": "r2"}),
    )]));
    lines(root, &both);
    assert!(segment(root).starts_with(&format!(
        "filings promoting since {} (stuck - develop red: r2 queued) · main change waiting on r4 (queued) · ",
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
    point(root, "refs/heads/staging", &main);
    point(root, "refs/heads/develop", &main);
    lines(root, &[conflict]);
    assert!(segment(root).starts_with("promotion queue empty · "));
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle.
// Catches the line written as a bisection begins read as its end: on 2026-12-24 check-3811 read `stuck` from 2:47 AM ET while its
// first prefix ran. An `owed` line after it, with nothing ejected, is still stuck.
#[test]
fn a_bisection_said_to_begin_is_finding_the_bad_commit_until_the_line_that_ends_it() {
    let dir = repo("lane-segment-stuck-unnamed");
    let root = dir.path();
    let begun = [
        tier5("attribute", &json!({"how": "none"})),
        tier5("probe", &json!({"code": 0})),
        tier5("owed", &json!({"why": "check-red", "unnamed": true})),
    ];
    lines(root, &red5(&begun));
    assert!(segment(root).starts_with(&reads5("finding bad commit")));
    let mut ended = begun.to_vec();
    ended.push(tier5("owed", &json!({"why": "check-red"})));
    lines(root, &red5(&ended));
    assert!(segment(root).starts_with(&reads5("stuck")));
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle.
// Catches `stuck` said while the runner's own check runs, and a check of anyone else's, or another program of the runner's,
// taken for it.
#[test]
fn a_promotion_is_not_stuck_while_a_check_of_its_runner_s_runs() {
    let dir = repo("lane-segment-stuck-at-work");
    let root = dir.path();
    let process = |pid: u32, parent: u32, words: &[&str]| {
        let at = format!(".git/proc/{pid}");
        put(
            root,
            &format!("{at}/stat"),
            &format!("{pid} (x) S {parent} 1"),
        );
        put(root, &format!("{at}/cmdline"), &(words.join("\0") + "\0"));
    };
    let check = ["make", "--no-print-directory", "check-tier", "rust-changed"];
    let mut own = vec![json!({"utc": AT, "event": "start", "tier": "check", "pid": 900})];
    own.extend(red5(&[tier5("owed", &json!({"why": "check-red"}))]));
    lines(root, &own);
    // a builder of the runner's with a check of its own, and a check under another process
    process(901, 900, &["claude", "check-tier"]);
    process(902, 901, &check);
    process(903, 1, &check);
    process(904, 900, &["make", "lane"]);
    assert!(segment(root).starts_with(&reads5("stuck")));
    process(905, 900, &check);
    assert!(segment(root).starts_with(&reads5("finding bad commit")));
    // with no start of a runner in the log no process is its
    lines(root, &own[1..]);
    assert!(segment(root).starts_with(&reads5("stuck")));
}
