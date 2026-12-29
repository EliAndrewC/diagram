// The line opens with the builders active over the builders the system allows: the recorded count (`make builders-set`) lowered
// to the living sampler's stepped one, as `builder_queue::builders` reads it. Active are the builders'
// trees that the pool's registry holds and a live builder works in, and the rest are named (`active.rs` holds the liveness
// cases); one that the lane's runner briefed stands apart (`outside.rs`).

use std::path::Path;

use crate::asks::tests::repo;
use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use crate::lane::tests::ask;

// The whole line, its head included (the module's `segment` takes it off).
pub(super) fn whole(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

// `active` of `n` builders as the line's head reads them.
fn head(active: usize, n: usize) -> String {
    format!("{active} / {n} builders{}", super::super::SEP)
}

// This process, as the sampler's pid file names a living sampler: its pid and start time.
fn me() -> String {
    let pid = std::process::id();
    let proc_stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let start = proc_stat
        .rsplit_once(')')
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap()
        .to_owned();
    format!("{pid} {start}")
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed.
#[test]
fn the_line_opens_with_the_builders_active_of_the_recorded_slots_lowered_to_the_living_sampler_s_step(
) {
    let dir = repo("lane-segment-slots");
    let root = dir.path();
    let rest = "promotion queue empty · validation queue empty\n";
    // no record: the knob's default, 4, and no tree held
    assert_eq!(whole(root), format!("{}{rest}", head(0, 4)));
    // the recorded count (make builders-set N=3), in the clone and in the coordinator's tree the registry below names
    let scheduler = std::cell::Cell::new("runner");
    let record = |n: &str| {
        let text = json!({"builders": {"state": n}, "run-dispatch": {"state": scheduler.get()}});
        karo_os::testkit::knobs::write(root, &text.to_string());
        karo_os::testkit::knobs::write(&root.join("coordinator"), &text.to_string());
    };
    record("3");
    assert_eq!(whole(root), format!("{}{rest}", head(0, 3)));
    // two trees held, no builder in either: none active, both named
    super::pool(root, "HEAD");
    let none = head(0, 3).replacen(
        " builders",
        " builders (no builder: 470 T1 in b1 (none was started), 468 T2 in b2 (none was started))",
        1,
    );
    assert_eq!(whole(root), format!("{none}{rest}"));
    // Asserts STATUS_LINE_SAYS_EACH_ONCE.empty_while_scheduled.
    // with the scheduler off they are not named, and are again once it is on
    scheduler.set("session");
    record("3");
    assert_eq!(whole(root), format!("{}{rest}", head(0, 3)));
    scheduler.set("runner");
    record("3");
    assert_eq!(whole(root), format!("{none}{rest}"));
    // each builder wrote an event-log line just now: both active; the reserved trees and the free one never
    let now = |tree: &str| {
        let tree = format!("{}/{tree}", root.display());
        json!({"t": stamp_now(), "ev": "PreToolUse", "tree": tree}).to_string()
    };
    put(root, ".git/karo-events/470-x.jsonl", &now("b1"));
    put(root, ".git/karo-events/468-y.jsonl", &now("b2"));
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    // a step the sampler wrote with no living sampler is not read; a living one lowers the count
    put(
        root,
        ".git/karo-builders-auto.json",
        &json!({"count": 2}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    put(root, ".git/karo-sampler.pid", &me());
    assert_eq!(whole(root), format!("{}{rest}", head(2, 2)));
    // never raised past the recorded count
    put(
        root,
        ".git/karo-builders-auto.json",
        &json!({"count": 5}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    // the builders active may stand past a count lowered under them, since a step down stops no builder
    record("1");
    assert!(whole(root).starts_with(&head(2, 1)));
}

#[test]
fn a_repair_s_tree_the_session_briefed_is_a_builder_active() {
    let dir = repo("lane-segment-repair");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "main", "tasks": ["r5"], "since": "x"},
        {"tree": format!("{}/b2", root.display()), "feature": "", "tasks": [], "since": "x"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    let tree = format!("{}/b1", root.display());
    let line = json!({"t": stamp_now(), "ev": "PreToolUse", "tree": tree}).to_string();
    put(root, ".git/karo-events/477-x.jsonl", &line);
    assert!(whole(root).starts_with(&head(1, 4)), "{}", whole(root));
}

// Now as the event log stamps it.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "now is a positive count of seconds"
)]
pub(super) fn stamp_now() -> String {
    stamp(karo_os::iso::now() as u64)
}

// `secs` since the epoch as the event log stamps it (`2026-12-12T20:11:03.000Z`).
pub(super) fn stamp(secs: u64) -> String {
    karo_os::iso::utc(secs).replace('Z', ".000Z")
}

// The head alone as the built-in format says it: `slots`' fields rendered, the line cut at its first part.
fn slots(active: &super::super::active::Active, n: usize, queued: usize) -> String {
    use super::super::format::{fill, Fields, BUILT_IN};
    let mut f = Fields::default();
    super::super::slots(&mut f, active, n, queued);
    let line = fill(BUILT_IN, &f).unwrap();
    line.split_once(super::super::SEP).unwrap().0.to_owned()
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed.
#[test]
fn the_head_reads_the_builders_active_over_the_slots_in_the_gm_s_form() {
    use super::super::active::Active;
    let a = |counted, outside| Active {
        counted,
        outside,
        ..Active::default()
    };
    assert_eq!(
        [
            slots(&a(0, [0; 3]), 0, 0),
            slots(&a(1, [0; 3]), 1, 0),
            slots(&a(6, [0; 3]), 6, 17),
            slots(&a(6, [1, 0, 0]), 6, 0),
            slots(&a(4, [1, 2, 3]), 6, 1),
        ],
        [
            "0 / 0 builders",
            "1 / 1 builders",
            "6 / 6 builders, 17 queued",
            "6 + 1fix / 6 builders",
            "4 + 6fix / 6 builders, 1 queued",
        ]
    );
    // the light builders
    let light = Active {
        counted: 6,
        light: 2,
        outside: [1, 0, 0],
        ..Active::default()
    };
    assert_eq!(slots(&light, 6, 0), "6 + 2doc + 1fix / 6 builders");
    // the held trees with no builder in them, by name
    let stopped = Active {
        counted: 3,
        empty: vec!["b1".to_owned(), "b2".to_owned()],
        ..Active::default()
    };
    let named = "3 / 8 builders (empty: b1, b2), 2 queued";
    assert_eq!(slots(&stopped, 8, 2), named);
    // and by the hand-in or filing that still runs in them
    let own = |handing_in: &[&str], filing: &[&str], empty: &[&str]| {
        let names = |v: &[&str]| v.iter().map(|n| (*n).to_owned()).collect();
        let a = Active {
            handing_in: names(handing_in),
            filing: names(filing),
            empty: names(empty),
            ..Active::default()
        };
        slots(&a, 8, 0)
    };
    assert_eq!(
        [
            own(&["light6"], &[], &[]),
            own(&[], &["light4"], &["b1"]),
            own(&["light6", "b2"], &["light4"], &["b1"]),
        ],
        [
            "0 / 8 builders (handing in: light6)",
            "0 / 8 builders (filing: light4; empty: b1)",
            "0 / 8 builders (handing in: light6, b2; filing: light4; empty: b1)",
        ]
    );
    // and by the pool-hold their tasks wait under, alone and beside the others
    let mut held = Active {
        waiting: vec!["b9".to_owned()],
        ..Active::default()
    };
    assert_eq!(slots(&held, 8, 0), "0 / 8 builders (waiting: b9)");
    held.empty = vec!["b1".to_owned()];
    let both = "0 / 8 builders (waiting: b9; empty: b1)";
    assert_eq!(slots(&held, 8, 0), both);
    held.filing = vec!["light4".to_owned()];
    let all = "0 / 8 builders (filing: light4; waiting: b9; empty: b1)";
    assert_eq!(slots(&held, 8, 0), all);
    // a question to the session, said once it has stood
    held.asking = vec!["light3".to_owned()];
    held.asked = vec!["b2".to_owned()];
    let asking = all.replace("b1)", "b1; waiting for an answer: light3)");
    assert_eq!(slots(&held, 8, 0), asking);
    let alone = Active {
        asking: vec!["light3".to_owned()],
        ..Active::default()
    };
    let want = "0 / 8 builders (waiting for an answer: light3)";
    assert_eq!(slots(&alone, 8, 0), want);
}

// SC-004. Would catch: the line's count under `make designate` taking in other work, not saying so, or naming the tasks.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn under_designated_work_the_line_counts_its_waiting_tasks_and_says_so() {
    use karo_lane::pool_hold::designated::{change, Designated};
    let dir = repo("lane-segment-designated");
    let root = dir.path();
    let spec = "specs/open/features/451-x";
    karo_gate_core::ci::fixtures::tasks(root, spec, &["T1 a", "T2 b", "T3 c"]);
    let head = || {
        whole(root)
            .split(super::super::SEP)
            .next()
            .unwrap()
            .to_owned()
    };
    let before = head();
    assert!(!before.contains("designated"), "{before}");
    let designate = |names: &[&str]| {
        let d = Designated {
            names: names.iter().map(|n| (*n).to_owned()).collect(),
            changed: names.join(" "),
            ..Designated::default()
        };
        change(&root.join(".git"), |was| *was = Some(d)).unwrap();
        head()
    };
    assert_eq!(
        designate(&["451 T1", "451 T2"]),
        "0 / 4 builders, 2 designated queued"
    );
    // none waits: the line still says that the mode stands
    assert_eq!(
        designate(&["451 T9"]),
        "0 / 4 builders, 0 designated queued"
    );
}
