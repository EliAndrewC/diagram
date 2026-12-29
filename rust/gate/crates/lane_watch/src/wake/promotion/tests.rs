// The unheld repairs, on a scratch repository and the wait's own clock: a repair no builder holds wakes `make lane-wait` with one
// line once past its bound.

use std::cell::Cell;
use std::path::Path;

use karo_gate_task_tree::told;
use serde_json::{json, Value};

use super::super::tests::{git, tick, HOLD_S};
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{
    last_sign, tier_alive_of, unheld, unheld_of, Open, Rest, Watch, ASK_S, UNHELD, UNHELD_S,
};
use crate::log;
use karo_lane::lane_wake::heartbeat::HEARTBEAT_S;

// A line of the lane's log at `utc`.
fn at(common: &Path, utc: &str, event: &str, fields: &Value) {
    log::append(common, utc, event, fields).unwrap();
}

// An open repair no builder holds, filed past its bound, wakes the wait with one line that names it and why it is passed over. It
// is said once a stall, so a wait started again waits for what comes next, and the repairs are asked at most once each `ASK_S`.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn a_repair_no_builder_holds_past_its_bound_wakes_the_wait_once() {
    let t = told::dir("lane-wake-unheld");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r329", "kind": "integrate"});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let filed = karo_os::iso::parse("2026-12-07T14:05:26Z").unwrap();
    let clock = Cell::new(filed + UNHELD_S + 5.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at(
            &common,
            "2026-12-07T15:00:00Z",
            "owed",
            &json!({"line": "another line"}),
        );
    };
    let alive = || false;
    let asks = Cell::new(0);
    let open = || {
        asks.set(asks.get() + 1);
        vec![stands(
            "r329",
            "no route briefs a feature-less repair",
            None,
        )]
    };
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
        promotion: Some(Watch {
            unheld_s: UNHELD_S,
            unheld: &open,
        }),
        quiet: None,
    };
    let first = wait(&w).unwrap();
    assert_eq!(
        first,
        ["lane: 1 repair(s) owed with no builder at work on them past 15 minutes: r329 (15 minutes; no route briefs a feature-less repair) - make builder-next names what can be handed out, make lane lists the lane's repairs (477 T104)"]
    );
    assert_eq!(sleeps.get(), 0);
    // said once: the re-armed wait asks again, finds it said, and wakes on the next line
    assert_eq!(wait(&w).unwrap(), ["another line"]);
    assert_eq!(asks.get(), 2);
    let said = log::read(&common)
        .to_vec()
        .iter()
        .filter(|l| l["why"] == UNHELD)
        .count();
    assert_eq!(said, 1);
}

// An open repair, as the wait's reader gives it.
fn stands(id: &str, why: &str, since: Option<f64>) -> Open {
    Open {
        id: id.to_owned(),
        why: why.to_owned(),
        since,
    }
}

// A repair filed within its bound, one whose filing time does not read, one with no entry and one already said are not said.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn an_unheld_repair_is_said_past_its_bound_and_once() {
    let entries = [
        json!({"repair": "r1", "utc": "1970-01-01T00:00:00Z"}),
        json!({"repair": "r2", "utc": "1970-01-01T01:00:00Z"}),
        json!({"repair": "r3", "utc": "no time"}),
        json!({"repair": "r5", "utc": "1970-01-01T00:00:00Z"}),
    ];
    let open = ["r1", "r2", "r3", "r4", "r5"].map(|r| stands(r, "ready", None));
    let lane = [json!({"event": "owed", "why": UNHELD, "repairs": ["r5"]})];
    let f = unheld(&entries, &open, &lane, 3600.0, 1800.0, Rest::default()).unwrap();
    assert_eq!(f["repairs"], json!(["r1"]));
    assert!(f["line"]
        .as_str()
        .unwrap()
        .contains(": r1 (60 minutes; ready) - "));
    assert!(unheld(
        &entries,
        &open[1..4],
        &lane,
        3600.0,
        1800.0,
        Rest::default()
    )
    .is_none());
}

// Catches a repair said once and then left for hours after a later builder of it stopped, and one named the moment its builder ends,
// its filing hours old.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn a_repair_left_again_is_said_again_and_its_clock_is_the_stall_s() {
    let entries = [json!({"repair": "r1", "utc": "1970-01-01T00:00:00Z"})];
    let lane =
        [json!({"utc": "1970-01-01T01:00:00Z", "event": "owed", "why": UNHELD, "repairs": ["r1"]})];
    let said = |since: f64, now: f64| {
        let open = [stands("r1", "ready", Some(since))];
        unheld(&entries, &open, &lane, now, 900.0, Rest::default()).map(|f| f["line"].to_string())
    };
    // the stall that line named, two hours on
    assert!(said(1800.0, 10_800.0).is_none());
    // a builder ended after it: its own fifteen minutes, then one line more
    assert!(said(7200.0, 8099.0).is_none());
    assert!(said(7200.0, 8100.0).unwrap().contains("r1 (15 minutes; "));
    // a sign from before the filing does not start the clock early
    let early = [stands("r1", "ready", Some(-900.0))];
    assert!(unheld(&entries, &early, &[], 899.0, 900.0, Rest::default()).is_none());
}

// Catches a clock held back by the refused briefs of a repair no builder starts on, and one started early by an end that is not read.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn the_last_sign_of_a_builder_is_its_brief_end_release_or_move() {
    let line = |s: u32, event: &str, tree: &str, repair: &str| json!({"utc": format!("1970-01-01T00:00:{s:02}Z"), "event": event, "tree": tree, "repair": repair});
    let mut pool = vec![
        line(1, "release", "b1", ""),
        line(2, "brief", "b1", "r1"),
        line(3, "sampler", "b1", ""),
        line(4, "release", "b2", ""),
    ];
    assert_eq!(last_sign(&[], &[], "r1"), None);
    assert_eq!(last_sign(&pool, &[], "r1"), Some(2.0));
    pool.push(line(5, "builder-ended", "b1", ""));
    assert_eq!(last_sign(&pool, &[], "r1"), Some(5.0));
    pool.push(line(6, "release", "b1", ""));
    // the tree is another task's from here on
    pool.push(line(7, "brief", "b1", "r2"));
    pool.push(line(8, "release", "b1", ""));
    assert_eq!(last_sign(&pool, &[], "r1"), Some(6.0));
    let moved = |s: u32, m: &str, k: &str, v: &str| json!({"utc": format!("1970-01-01T00:00:{s:02}Z"), "event": "move", "move": m, k: v});
    let mut lane = vec![moved(9, "run-ended", "task", "477 T1 (repair r1)")];
    lane.push(moved(20, "run-refused", "task", "477 T1 (repair r1)"));
    lane.push(moved(21, "run-ended", "task", "477 T1 (repair r11)"));
    assert_eq!(last_sign(&pool, &lane, "r1"), Some(9.0));
    lane.push(moved(10, "woke", "repair", "r1"));
    assert_eq!(last_sign(&pool, &lane, "r1"), Some(10.0));
}

// Catches a repair whose tree is held with no builder in it passed over as in flight: its runner killed before the builder's start, or
// its builder ended, whether or not the runner lived to read that end. A tree held for a task is no repair.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn a_repair_whose_held_tree_has_no_builder_is_open() {
    let t = told::dir("lane-wake-empty");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let entry = json!({"utc": "2026-12-22T00:46:02Z", "repair": "r690", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-abc", "why": "main", "units": ["rust-changed"]});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let since = "2026-12-22T00:46:40Z";
    let (b1, b9) = (t.path().join("b1"), t.path().join("b9"));
    let pool = json!({"trees": [
        {"tree": b9, "feature": "main", "tasks": ["r690"], "since": since},
        {"tree": b1, "feature": "477", "tasks": ["T1"], "since": since},
    ]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    let briefed = "2026-12-22T00:46:42Z";
    let mut lines = vec![
        json!({"utc": briefed, "event": "brief", "tree": b9, "detail": "main r690", "kind": "fix", "repair": "r690", "runner": true}),
        json!({"utc": briefed, "event": "brief", "tree": b1, "detail": "477 T1", "kind": "fix", "hand": true}),
    ];
    let write = |lines: &[Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(common.join(karo_text::names::POOL_LOG), text).unwrap();
    };
    write(&lines);
    let why = format!("{} holds it with no builder in it - ", b9.display());
    let died = stands(
        "r690",
        &format!("{why}it died or never started"),
        karo_os::iso::parse(briefed),
    );
    assert_eq!(unheld_of(&common)(), [died]);
    let end = "2026-12-22T00:56:00Z";
    lines.push(json!({"utc": end, "event": "builder-ended", "tree": b9, "started": "2026-12-22T00:46:50Z", "transcript": t.path().join("gone.jsonl")}));
    write(&lines);
    let ended = stands(
        "r690",
        &format!("{why}it ended {end}"),
        karo_os::iso::parse(end),
    );
    assert_eq!(unheld_of(&common)(), [ended]);
    // the run list's builder of it ended after its runner was killed: no one reads the end, its output's last write is the clock's
    let out = t.path().join("a.log");
    std::fs::write(&out, "done").unwrap();
    let wrote = crate::dispatch::reap::written(&out.to_string_lossy());
    assert!(wrote.is_some());
    at(
        &common,
        briefed,
        "move",
        &json!({"move": "run-dispatch", "task": "main r690 (repair r690)", "agent_log": out}),
    );
    let unread = stands("r690", &format!("{why}it ended {end}"), wrote);
    assert_eq!(unheld_of(&common)(), [unread]);
}

// The production readers on a clone with no repairs: nothing unheld.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn the_readers_on_a_bare_clone_find_nothing() {
    let t = told::dir("lane-wake-promotion-bare");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    assert!(unheld_of(&common)().is_empty());
    // no correctness tier's runner holds its lock
    assert!(!tier_alive_of(&common)());
    // a repair entry of an ejected change that names no feature: offered or passed over, held by no tree
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let sha = "e".repeat(40);
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r9", "feature": "", "tasks": [], "kind": "integrate", "ejected": [sha], "batch": "lane-1", "why": "conflict"});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    at(
        &common,
        "2026-12-07T14:05:26Z",
        "eject",
        &json!({"batch": "lane-1", "change": sha, "repair": "r9", "why": "conflict"}),
    );
    // a builder's tree held for another task, passed over by the held trees' filter, and a free one
    let pool = json!({"trees": [{"tree": "/x/b1", "feature": "477", "tasks": ["T1"], "since": ""}, {"tree": "/x/b2", "feature": "", "tasks": [], "since": ""}]});
    std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    let found = unheld_of(&common)();
    let ids: Vec<&str> = found.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["r9"], "{found:?}");
}

// Under a recorded lane hold an unheld repair's line is still written, but as `info`, so it wakes no one. Under a pause of the pool
// alone, which stops handouts and not the lane, it owes. The repairs are not asked again within `ASK_S`.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn an_unheld_repair_under_a_lane_hold_is_written_owing_nothing_and_under_a_pause_alone_owes() {
    let t = told::dir("lane-wake-unheld-stopped");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let filed = "2026-01-01T00:00:00Z";
    let entries: String = ["r1", "r2"]
        .iter()
        .map(|r| format!("{}\n", json!({"utc": filed, "repair": r})))
        .collect();
    std::fs::write(dir.join(crate::repairs::FILE), entries).unwrap();
    karo_lane::pool_hold::pause(&common, "the GM's wind-down", filed).unwrap();
    let open = Cell::new("r1");
    let unheld = || vec![stands(open.get(), "ready", None)];
    let watch = Watch {
        unheld_s: UNHELD_S,
        unheld: &unheld,
    };
    let mut asked = f64::MIN;
    let now = karo_os::iso::parse(filed).unwrap() + 2.0 * UNHELD_S;
    let mut step = |now: f64| {
        let full = log::read(&common);
        super::step(&common, &watch, &full, now, &mut asked).unwrap()
    };
    assert!(step(now));
    let hold = karo_lane::lane_hold::Hold {
        utc: filed.to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    open.set("r2");
    assert!(!step(now + ASK_S - 1.0));
    assert!(step(now + ASK_S));
    let said: Vec<Value> = log::read(&common)
        .iter()
        .filter(|l| l["why"] == UNHELD)
        .cloned()
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].get(karo_lane::lane_wake::INFO).is_none(),
        "{said:?}"
    );
    assert_eq!(said[1][karo_lane::lane_wake::INFO], true);
}

// Would catch a repair whose line was written under a lane hold, where it wakes no one, counted as said once the hold is released, so that
// it never wakes the session; and one said the minute the lane starts again, before its runner could brief a builder.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn a_repair_written_under_a_lane_hold_is_owed_once_its_bound_passes_after_the_release() {
    let t = told::dir("lane-wake-unheld-released");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let filed = "2026-01-01T00:00:00Z";
    let entry = json!({"utc": filed, "repair": "r1"});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let hold = karo_lane::lane_hold::Hold {
        utc: filed.to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    let unheld = || vec![stands("r1", "ready", None)];
    let watch = Watch {
        unheld_s: UNHELD_S,
        unheld: &unheld,
    };
    let mut asked = f64::MIN;
    let mut step = |now: f64| {
        let full = log::read(&common);
        super::step(&common, &watch, &full, now, &mut asked).unwrap()
    };
    let held = karo_os::iso::parse(filed).unwrap() + 2.0 * UNHELD_S;
    assert!(step(held));
    // written once under the hold, however long it lasts
    let last = held + 4.0 * UNHELD_S;
    assert!(!step(last));
    assert!(karo_lane::lane_hold::remove(&common).unwrap());
    assert!(!step(last + UNHELD_S - 1.0));
    assert!(step(last + UNHELD_S + ASK_S));
    assert!(!step(last + 3.0 * UNHELD_S));
    let said: Vec<bool> = log::read(&common)
        .iter()
        .filter(|l| l["why"] == UNHELD)
        .map(|l| l[karo_lane::lane_wake::INFO] == true)
        .collect();
    assert_eq!(said, [true, false]);
}

// Catches a repair whose builder's start hangs on the thread beside promotion's step, or was left there by a runner since stopped, that no
// one is told of: its line is marked the runner's, which else counts as worked.
// Asserts COORDINATOR_KEPT_AWAKE.unheld_repair_said.
#[test]
fn a_repair_whose_builder_the_thread_beside_never_starts_is_open_past_its_bound() {
    let t = told::dir("lane-wake-unstarted");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let by = karo_lane::tiers::By {
        why: "the trial of 525 T09",
        who: "test",
        utc: "2026-12-26T12:00:00Z",
    };
    karo_lane::tiers::set(t.path(), karo_lane::tiers::LANE_DISPATCH, "runner", by).unwrap();
    let entry = json!({"utc": "2026-12-22T00:46:02Z", "repair": "r690", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-abc", "why": "main", "units": ["rust-changed"]});
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let left =
        json!({"tier": "check", "repair": "r690", "line": "red", "moved": true, "starting": true});
    // left a moment ago: the runner's, its brief under way
    let now = karo_gate_core::record::repo::utc_now();
    at(&common, &now, "owed", &left);
    assert!(unheld_of(&common)().is_empty());
    at(&common, "2026-12-22T00:46:04Z", "owed", &left);
    let said = "promotion's runner left its builder's start to a thread beside its step, and none has started";
    assert_eq!(unheld_of(&common)(), [stands("r690", said, None)]);
    // its builder started since
    let started = json!({"tier": "check", "repair": "r690", "line": "red", "moved": true});
    at(&common, "2026-12-22T00:46:50Z", "owed", &started);
    assert!(unheld_of(&common)().is_empty());
}
