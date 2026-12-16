// RED FIRST (477 T617): the stalls of 2026-12-16 the watchdog could see and did not say - the correctness tier red ~11:00Z to
// ~13:00Z with nothing ejected and no repair filed, hand-ins waiting past the hour, validation queued with no batch open and
// origin/main unmoved - each a finding past its bound, once and then hourly, naming the next command.

use l7r_shared::lane_log::HandIn;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::{
    memory, period, read, said, stalls, tier_red, Bounds, Lane, Red, HAND_IN, QUEUED, TIER_RED,
};

fn at(utc: &str) -> f64 {
    l7r_shared::iso::parse(utc).unwrap()
}

fn run(utc: &str, id: &str, red: &[&str]) -> Value {
    let code = i32::from(!red.is_empty());
    json!({"utc": utc, "event": "run", "tier": "check", "id": id, "code": code, "red": red,
        "attempt": format!("/a/{id}.log")})
}

// The tier's lines of 2026-12-16 10:20Z-12:37Z, cut short: develop moved, check-2896 red, check-2897's repair r570 filed, then
// check-2898 to check-2900 red and bisected with nothing ejected and nothing filed.
fn tier() -> Vec<Value> {
    vec![
        json!({"utc": "2026-12-16T10:20:52Z", "event": "moved", "tier": "check"}),
        run("2026-12-16T10:35:16Z", "check-2896", &["rust-changed"]),
        json!({"utc": "2026-12-16T10:37:26Z", "event": "owed", "tier": "check", "why": "check-red"}),
        run("2026-12-16T10:57:21Z", "check-2897", &["hooks-changed"]),
        json!({"utc": "2026-12-16T11:03:42Z", "event": "owed", "tier": "check", "why": "check-red", "repair": "r570"}),
        run("2026-12-16T11:31:27Z", "check-2898", &["hooks-changed"]),
        run("2026-12-16T11:45:34Z", "check-2898", &[]),
        run("2026-12-16T11:53:45Z", "check-2899", &["hooks-changed"]),
        run("2026-12-16T12:13:16Z", "check-2900", &["hooks-changed"]),
    ]
}

fn bounds() -> Bounds {
    Bounds::of(&|_| None).unwrap()
}

fn hand_in(feature: &str, task: &str, commit: &str, utc: &str) -> HandIn {
    HandIn {
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        commit: commit.to_owned(),
        at: utc.to_owned(),
        repair_of: None,
        build_half: false,
    }
}

// The parts of `parts` that `line` does not hold.
fn lacks<'a>(line: &str, parts: &[&'a str]) -> Vec<&'a str> {
    parts
        .iter()
        .copied()
        .filter(|p| !line.contains(p))
        .collect()
}

// The watchdog's wake line saying `found` at `t`.
fn woke(t: f64, found: &[super::Finding]) -> Value {
    let said: Vec<Value> = found
        .iter()
        .map(|f| json!({"kind": f.kind, "line": f.line, "evidence": f.evidence}))
        .collect();
    json!({"event": "wake", "t": t, "found": said})
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_tier_red_stands_from_its_first_red_run_since_develop_moved_or_a_repair_or_eject() {
    let lines = tier();
    let red = tier_red(&lines).unwrap();
    assert_eq!(
        red,
        Red {
            since: at("2026-12-16T11:31:27Z"),
            id: "check-2898".to_owned(),
            attempt: "/a/check-2898.log".to_owned(),
        }
    );
    // an eject (an owed line naming its change) settles it, as develop moving does
    let mut ejected = lines.clone();
    ejected.push(json!({"event": "owed", "tier": "check", "change": "abc", "info": true}));
    assert_eq!(tier_red(&ejected), None);
    let mut moved = lines.clone();
    moved.push(json!({"event": "moved", "tier": "check"}));
    assert_eq!(tier_red(&moved), None);
    // a red run whose time does not read is passed over; a red code with no red list still counts
    let odd = [
        json!({"event": "run", "code": 1, "utc": "soon"}),
        json!({"event": "run", "code": 2, "utc": "2026-12-16T12:00:00Z"}),
    ];
    assert_eq!(tier_red(&odd).unwrap().id, "?");
    assert_eq!(tier_red(&odd).unwrap().since, at("2026-12-16T12:00:00Z"));
    assert_eq!(tier_red(&[]), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stall_is_said_at_its_bound_then_once_an_hour() {
    assert_eq!(period(0.0, 1199.0, 1200.0, 3600.0), None);
    assert_eq!(period(0.0, 1200.0, 1200.0, 3600.0), Some(0));
    assert_eq!(period(0.0, 4799.0, 1200.0, 3600.0), Some(0));
    assert_eq!(period(0.0, 4800.0, 1200.0, 3600.0), Some(1));
    assert_eq!(period(0.0, 9e9, 1200.0, 0.0), Some(0));
    let log = [
        json!({"event": "start"}),
        json!({"event": "wake", "found": [{"kind": TIER_RED, "evidence": {"key": "k#0"}}]}),
    ];
    assert!(said(&log, TIER_RED, "k#0"));
    assert!(!said(&log, TIER_RED, "k#1"));
    assert!(!said(&log, HAND_IN, "k#0"));
}

// 2026-12-16: the tier red since 11:31:27Z is said at 11:51:27Z, not at 11:50Z, quiet once said, and again at 12:51:27Z.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_tier_red_past_twenty_minutes_wakes_once_then_hourly() {
    let lane = Lane {
        tier: tier(),
        ..Lane::default()
    };
    let b = bounds();
    assert!(stalls(&lane, &[], at("2026-12-16T11:50:00Z"), &b).is_empty());
    let first = at("2026-12-16T11:51:27Z");
    let found = stalls(&lane, &[], first, &b);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, TIER_RED);
    let line = &found[0].line;
    let parts = [
        "stood red 20 minutes (since 2026-12-16T11:31:27Z, check-2898)",
        "no change ejected and no repair filed",
        "/a/check-2898.log",
        "make task-add F=",
    ];
    assert_eq!(lacks(line, &parts), [""; 0]);
    assert_eq!(found[0].evidence["key"], "2026-12-16T11:31:27Z#0");
    assert_eq!(found[0].evidence["snapshot"], "check-2898");
    let log = [woke(first, &found)];
    assert!(stalls(&lane, &log, first + 3599.0, &b).is_empty());
    let again = stalls(&lane, &log, first + 3600.0, &b);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].evidence["key"], "2026-12-16T11:31:27Z#1");
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_hand_in_waiting_an_hour_wakes_naming_the_oldest() {
    let lane = Lane {
        waiting: vec![
            hand_in("485", "T151", "bbbbbbbbbbbb", "2026-12-16T11:20:00Z"),
            hand_in("485", "T136", "aaaaaaaaaaaa", "2026-12-16T11:00:00Z"),
            hand_in("477", "T1", "cccc", "late"),
        ],
        batch_open: true,
        unmoved: Some(("lane: origin/main has not moved".to_owned(), 0.0)),
        ..Lane::default()
    };
    let b = bounds();
    assert!(stalls(&lane, &[], at("2026-12-16T11:59:59Z"), &b).is_empty());
    let found = stalls(&lane, &[], at("2026-12-16T12:00:00Z"), &b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, HAND_IN);
    let line = &found[0].line;
    let parts = [
        "3 hand-in(s) wait on the lane, the oldest 485 T136 (aaaaaaaaaa) handed in 60 minutes ago",
        "make lane",
    ];
    assert_eq!(lacks(line, &parts), [""; 0]);
    assert_eq!(found[0].evidence["commit"], "aaaaaaaaaaaa");
}

// The GM's question: "validation: 13 queued" with nothing happening - queued, no batch open, main unmoved past its bound - wakes
// with the heartbeat's line and what it waits on.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn validation_queued_with_no_batch_and_main_unmoved_wakes_with_what_it_waits_on() {
    let now = at("2026-12-16T13:10:00Z");
    let stall = "lane: origin/main (abc) has not moved for 35 minutes while the lane has work - it waits on: 1 hand-in(s) waiting";
    let mut lane = Lane {
        tier: tier(),
        waiting: vec![hand_in("485", "T151", "bbbb", "2026-12-16T12:50:00Z")],
        unmoved: Some((stall.to_owned(), now - 35.0 * 60.0)),
        repairs: vec!["r570".to_owned(), "r571".to_owned()],
        memory: Some("memory: a handout refused".to_owned()),
        ..Lane::default()
    };
    let b = Bounds {
        tier_red_s: 9e9,
        ..bounds()
    };
    let found = stalls(&lane, &[], now, &b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, QUEUED);
    let line = &found[0].line;
    assert!(line.starts_with("watchdog: validation has 1 hand-in(s) queued and no batch open"));
    let parts = [
        "the correctness tier red since 2026-12-16T11:31:27Z (check-2898); open repair(s) r570, r571; memory: a handout refused",
        "make lane shows its state",
    ];
    assert_eq!(lacks(line, &parts), [""; 0]);
    assert!(line.ends_with(stall));
    assert_eq!(found[0].evidence["queued"], 1);
    // said, quiet within the hour
    assert!(stalls(&lane, &[woke(now, &found)], now + 60.0, &b).is_empty());
    // a batch open, or nothing queued: no finding
    lane.batch_open = true;
    assert!(stalls(&lane, &[], now, &b).is_empty());
    lane.batch_open = false;
    let none = Lane {
        waiting: lane.waiting.clone(),
        unmoved: lane.unmoved.clone(),
        ..Lane::default()
    };
    let bare = stalls(&none, &[], now, &b);
    assert_eq!(
        lacks(&bare[0].line, &["waits on: nothing the watchdog can name"]),
        [""; 0]
    );
    let empty = Lane {
        unmoved: lane.unmoved.clone(),
        ..Lane::default()
    };
    assert!(stalls(&empty, &[], now, &b).is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_recent_memory_refusal_is_said_and_a_knob_no_number_is_refused() {
    let line = json!({"utc": "2026-12-16T12:37:13Z", "event": "memory-refused", "detail": "485 T151",
        "mem_use": {"used": 6_082_301_952_u64, "line": 5_576_192_768_u64}});
    let pool = [
        json!({"event": "brief"}),
        line,
        json!({"event": "memory-refused", "utc": "soon"}),
    ];
    let said = memory(&pool, at("2026-12-16T12:40:00Z")).unwrap();
    assert_eq!(
        said,
        "memory: a handout (485 T151) refused at 5.7 GiB in use against its line of 5.2 GiB at 2026-12-16T12:37:13Z"
    );
    assert_eq!(memory(&pool, at("2026-12-16T12:47:13Z")), None);
    let bare = [json!({"event": "memory-refused", "utc": "2026-12-16T12:37:13Z"})];
    assert!(memory(&bare, at("2026-12-16T12:38:00Z"))
        .unwrap()
        .contains("(?) refused at ? GiB"));
    assert!(Bounds::of(&|k| (k == super::QUEUED_KNOB).then(|| "half".to_owned())).is_err());
}

// The live reading over a clone with no origin/main: the tier's lines read, nothing waiting, no stall, no repair.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_reading_reads_the_tier_s_lines() {
    let t = TempDir::new("lane-watchdog-stall");
    let common = t.path();
    let dir = l7r_shared::lane_wake::dir(common);
    std::fs::create_dir_all(&dir).unwrap();
    let lines: String = tier().iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(
        dir.join(l7r_shared::lane_wake::FILE),
        lines + "{\"event\":\"start\"}\n",
    )
    .unwrap();
    let lane = read(common, at("2026-12-16T13:00:00Z"), 1800.0);
    assert_eq!(lane.tier.len(), tier().len());
    assert!(lane.waiting.is_empty() && lane.unmoved.is_none() && lane.repairs.is_empty());
    assert!(!lane.batch_open && lane.memory.is_none());
}
