use std::path::Path;

use karo_lane::lane_hold::Hold;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{needed, Seen, MORE};
use crate::lines::runner_parked;
use crate::log;
use crate::tier::lane_only;
use crate::wake::{self, promotion, step::Waiter, Wait};
use crate::watchdog::idle;

// The time of the `n`th line of [`lines`], a minute a line.
fn at(n: usize) -> f64 {
    karo_os::iso::parse("2026-12-20T00:00:00Z").unwrap()
        + 60.0 * f64::from(u32::try_from(n).unwrap())
}

// A lane's log of `rounds` rounds: a runner's start, a batch that lands, one that stops, is taken up again and lands, one that awaits its
// fix-up and one parked, the runner's error stop, and beside them the correctness tier's snapshots, runs and promotions and every `owed`
// line the wait writes.
fn lines(rounds: usize) -> Vec<Value> {
    let mut out = Vec::new();
    for r in 0..rounds {
        let [a, b, c] = ["a", "b", "c"].map(|x| format!("{r}{x}"));
        let round = [
            json!({"event": "start", "pid": r}),
            json!({"event": "start", "tier": "check", "pid": 9}),
            json!({"event": "batch", "batch": a, "changes": ["aa"]}),
            json!({"event": "snapshot", "tier": "check", "id": format!("check-{r}")}),
            json!({"event": "run", "batch": a, "code": 0}),
            json!({"event": "run", "tier": "check", "id": format!("check-{r}"), "red": ["x"]}),
            json!({"event": "owed", "tier": "check", "why": "check-red", "repair": "r1"}),
            json!({"event": "landed", "batch": a, "landed": ["aa"]}),
            json!({"event": "owed", "batch": a, "line": "landed", "info": true}),
            json!({"event": "waits", "tier": "check", "change": "aa", "repair": "r1"}),
            json!({"event": "batch", "batch": b, "changes": ["bb"]}),
            json!({"event": "stop", "batch": b, "why": "error: no space"}),
            json!({"event": "owed", "why": "runner", "batch": b}),
            json!({"event": "owed", "why": "runner", "unserved": ["cc"]}),
            json!({"event": "start", "pid": r + 100}),
            json!({"event": "revert", "batch": b}),
            json!({"event": "owed", "why": "stalled", "batch": b}),
            json!({"event": "knob", "to": "x"}),
            json!({"event": "landed", "batch": b, "landed": ["bb"]}),
            json!({"event": "gave-up", "supervisor": "lane", "line": "it gave up"}),
            json!({"event": "owed", "why": "gave-up", "gave_up": stamp(at(out.len() + 19))}),
            json!({"event": "gave-up", "tier": "check", "supervisor": "check", "line": "gone"}),
            json!({"event": "batch", "batch": c, "changes": ["cc"]}),
            json!({"event": "move", "move": "parked", "pid": r + 100}),
            json!({"event": "move", "move": "unparked", "pid": r + 100}),
            json!({"event": "fixup", "batch": c, "repair": "r2"}),
            json!({"event": "owed", "why": "unheld", "repairs": ["r2"]}),
            json!({"event": "owed", "why": "hold", "held_since": stamp(at(3))}),
            json!({"event": "backup-push"}),
            json!({"event": "owed", "why": "heartbeat", "since": 5.0, "period": r}),
            json!({"event": "taken", "batch": c}),
            json!({"event": "landed", "batch": c, "landed": ["cc"]}),
            json!({"event": "stop", "why": "make lane-stop"}),
        ];
        for mut l in round {
            l["utc"] = json!(stamp(at(out.len())));
            out.push(l);
        }
    }
    out
}

fn stamp(t: f64) -> String {
    crate::watchdog::stamp(t)
}

// Every question a poll puts to the lane's log `full`, answered at `now`; the watchdog's log is under `common`.
fn answers(common: &Path, full: &[Value], now: f64) -> String {
    let all = lane_only(full);
    let waiting = [log::HandIn {
        feature: "461-x".to_owned(),
        tasks: vec!["T01".to_owned()],
        commit: "cc".to_owned(),
        at: stamp(now),
        repair_of: None,
        build_half: false,
    }];
    let hold = Hold {
        utc: stamp(at(3)),
        reason: "x".to_owned(),
        who: "y".to_owned(),
        wind_down: false,
    };
    let open = promotion::Open {
        id: "r2".to_owned(),
        why: "ready".to_owned(),
        since: None,
    };
    let filed = [json!({"repair": "r2", "utc": stamp(at(0))})];
    let said = |p: usize| {
        let is = |l: &Value| l["why"] == "heartbeat" && l["period"] == p;
        all.iter().any(is)
    };
    let open_now: Vec<String> = log::batches(&all)
        .into_iter()
        .filter(log::Batch::open)
        .map(|b| format!("{b:?}"))
        .collect();
    let dead = wake::dead(&all).map(|b| wake::dead_line(&all, &b));
    let unserved = wake::unserved(&all, &waiting);
    format!(
        "{:?}",
        (
            (wake::error_stops(&all), dead, open_now),
            (
                wake::stalled(&all, now, 120.0),
                wake::awaiting(&all, now, 120.0)
            ),
            (wake::unserved_line(&all, &unserved), unserved),
            wake::held_stale(&all, &hold, now, 0.0, &waiting),
            (wake::gave_up(full), idle::said_since(common, full)),
            (wake::moving(&all, now, 180.0), runner_parked(&all)),
            promotion::unheld(&filed, &[open], full, now, 60.0, promotion::Rest::default()),
            [said(0), said(1), said(2)],
        )
    )
}

// Catches a line dropped that a question still turns on, at every line of a log and with a wait going on after it.
#[test]
fn the_lines_kept_answer_as_the_whole_log_does() {
    let all = lines(3);
    let t = TempDir::new("lane-seen-kept");
    std::fs::create_dir_all(karo_text::names::lane_dir(t.path())).unwrap();
    // promotion idle said after the second of the three snapshots
    let said = at(all.len() / 2);
    let wake = json!({"event": "wake", "t": said, "found": [{"kind": idle::IDLE}]});
    crate::watchdog::record(t.path(), &wake).unwrap();
    let mut kept = Vec::new();
    for (i, l) in all.iter().enumerate() {
        kept = needed([kept, vec![l.clone()]].concat());
        for later in [0.0, 150.0, 7200.0] {
            let now = at(i) + later;
            let [some, whole] = [&kept, &all[..=i]].map(|l| answers(t.path(), l, now));
            assert_eq!(some, whole, "{i}: {l}");
        }
    }
    assert!(kept.len() < all.len() * 2 / 3, "{} kept", kept.len());
}

fn write(common: &Path, text: &str) {
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::fs::write(log::path(common), text).unwrap();
}

fn text(lines: &[Value]) -> String {
    lines
        .iter()
        .flat_map(|l| [l.to_string(), "\n".to_owned()])
        .collect()
}

// Catches an unended line lost or kept twice, and rows kept of a log rewritten or gone.
#[test]
fn a_reading_follows_the_log() {
    let t = TempDir::new("lane-seen");
    let mut seen = Seen::of(t.path());
    assert!(seen.read().is_empty());
    let start = text(&[json!({"event": "start"})]);
    let last = r#"{"event":"stop"}"#;
    write(t.path(), &format!("{start}{last}"));
    assert_eq!((seen.read().len(), seen.read().len()), (2, 2));
    write(t.path(), &format!("{start}{last}\n[1]\n"));
    assert_eq!(seen.read()[1], json!({"event": "stop"}));
    write(t.path(), &format!("{last}\n"));
    assert_eq!(seen.read(), [json!({"event": "stop"})]);
    std::fs::remove_file(log::path(t.path())).unwrap();
    assert!(seen.read().is_empty());
}

// The bytes this thread has read (`rchar` of its `io`).
fn read_bytes() -> usize {
    let io = std::fs::read_to_string("/proc/thread-self/io").unwrap();
    let read = io.lines().find_map(|l| l.strip_prefix("rchar: "));
    read.unwrap().parse().unwrap()
}

// A poll of the wait over a long log. Catches one that reads or parses the whole log again, and one that keeps it.
#[test]
fn a_poll_on_a_long_log_reads_what_was_added_and_keeps_little() {
    let t = TempDir::new("lane-seen-long");
    let c = t.path();
    // each but the supervisor's end that no line has told of, which would wake it
    let quiet = lines(600)
        .into_iter()
        .filter(|l| l["supervisor"] != "check");
    let whole = text(&quiet.collect::<Vec<_>>());
    write(c, &whole);
    // what the log holds already has been shown
    let _ = karo_lane::lane_wake::take_unread(c);
    let now = || at(20_000);
    let w = Wait {
        common: c,
        poll_s: 5.0,
        grace_s: 1e9,
        stall_s: 1e9,
        fixup_stall_s: 1e9,
        hold_s: 1e9,
        heartbeat_s: 1e9,
        heartbeat: None,
        settle_s: 0.0,
        now: &now,
        sleep: &drop,
        alive: &|| true,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
        promotion: None,
        quiet: None,
    };
    let mut waiter = Waiter::start(&w);
    assert_eq!(waiter.step(&w), Ok(None));
    for _ in 0..5 {
        log::append(c, &stamp(now()), "knob", &json!({"to": "x"})).unwrap();
        let before = read_bytes();
        assert_eq!(waiter.step(&w), Ok(None));
        let read = read_bytes() - before;
        assert!(read < whole.len() / 20, "{read} of {}", whole.len());
    }
    let mut seen = Seen::of(c);
    let kept = seen.read().len();
    // of a round, its error stop, the supervisor's end, the two moves of a park and the six `owed` lines the wait wrote
    assert!(kept < 10 * 600 + 2 * MORE, "{kept} kept");
}
