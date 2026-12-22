// 470 T150 (the GM 2026-12-05: "before showing me the promoting stats and the validating stats, I would like to see something like 3
// builder slots"): the line opens with the builder slots the system allows - the recorded count (`make builders-set`) lowered to
// the living sampler's stepped one, `L7R_BUILDERS` over both, as `builder_queue::builders` reads it. 477 T417 (the GM 2026-12-12:
// "instead of X build slots, it will say Y / X builders active"): the builders active before them, `Y / X builders` since 499 T44 - the
// builders' trees the pool's registry holds that a live builder works in, the rest named (`active.rs` holds the liveness cases); one
// the lane's runner briefed stands apart (489 T72, `outside.rs`).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use crate::lane::tests::ask;

// The whole line, its head included (the module's `segment` takes it off).
pub(super) fn whole(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

// `active` of `n` builders as the line's head reads them, `L7R_BUILDERS` over `n` where the test's own process names one.
fn head(active: usize, n: usize) -> String {
    let n = std::env::var("L7R_BUILDERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(n);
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

#[test]
fn the_line_opens_with_the_builders_active_of_the_recorded_slots_lowered_to_the_living_sampler_s_step(
) {
    let dir = repo("lane-segment-slots");
    let root = dir.path();
    let rest = "promotion queue empty · validation queue empty\n";
    // no record: the knob's default, 4, and no tree held
    assert_eq!(whole(root), format!("{}{rest}", head(0, 4)));
    // the recorded count (make builders-set N=3), in the clone and in the coordinator's tree the registry below names
    let record = |n: &str| {
        let text = json!({"builders": {"state": n}}).to_string();
        put(root, "docs/settings/switches.json", &text);
        put(root, "coordinator/docs/settings/switches.json", &text);
    };
    record("3");
    assert_eq!(whole(root), format!("{}{rest}", head(0, 3)));
    // two trees held, no builder in either: none active, both named (501 T68)
    super::pool(root, "HEAD");
    let none = head(0, 3).replacen(" builders", " builders (empty: b1, b2)", 1);
    assert_eq!(whole(root), format!("{none}{rest}"));
    // each builder wrote an event-log line just now: both active; the reserved trees and the free one never
    let now = |tree: &str| {
        let tree = format!("{}/{tree}", root.display());
        json!({"t": stamp_now(), "ev": "PreToolUse", "tree": tree}).to_string()
    };
    put(root, ".git/l7r-events/470-x.jsonl", &now("b1"));
    put(root, ".git/l7r-events/468-y.jsonl", &now("b2"));
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    // a step the sampler wrote with no living sampler is not read; a living one lowers the count
    put(
        root,
        ".git/l7r-builders-auto.json",
        &json!({"count": 2}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    put(root, ".git/l7r-sampler.pid", &me());
    assert_eq!(whole(root), format!("{}{rest}", head(2, 2)));
    // never raised past the recorded count
    put(
        root,
        ".git/l7r-builders-auto.json",
        &json!({"count": 5}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(2, 3)));
    // the builders active may stand past a count lowered under them (a step down stops no builder, 470 T66)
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
    put(root, ".git/l7r-events/477-x.jsonl", &line);
    assert!(whole(root).starts_with(&head(1, 4)), "{}", whole(root));
}

// Now as the event log stamps it, asked of `date`.
pub(super) fn stamp_now() -> String {
    let done = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%S.000Z"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// The head alone as the built-in format says it (499 T44): `slots`' fields rendered, the line cut at its first part.
fn slots(active: &super::super::active::Active, n: usize, queued: usize) -> String {
    use super::super::format::{parse, render, Fields, DEFAULT};
    let mut f = Fields::default();
    super::super::slots(&mut f, active, n, queued);
    let line = render(&parse(DEFAULT).unwrap(), &f);
    line.split_once(super::super::SEP).unwrap().0.to_owned()
}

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
            // the GM's forms (489 T72), no word `active` (499 T44)
            "6 / 6 builders, 17 queued",
            "6 + 1fix / 6 builders",
            "4 + 6fix / 6 builders, 1 queued",
        ]
    );
    // the light builders, the GM's form (497 T07)
    let light = Active {
        counted: 6,
        light: 2,
        outside: [1, 0, 0],
        ..Active::default()
    };
    assert_eq!(slots(&light, 6, 0), "6 + 2doc + 1fix / 6 builders");
    // the held trees with no builder in them, by name (501 T68)
    let stopped = Active {
        counted: 3,
        empty: vec!["b1".to_owned(), "b2".to_owned()],
        ..Active::default()
    };
    let named = "3 / 8 builders (empty: b1, b2), 2 queued";
    assert_eq!(slots(&stopped, 8, 2), named);
}
