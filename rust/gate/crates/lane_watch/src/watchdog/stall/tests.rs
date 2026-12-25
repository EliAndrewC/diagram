// The stalls the watchdog reads from the lane's records - the correctness tier red with nothing ejected and no repair filed, a
// hand-in waiting past the hour, validation queued with no batch open and its work kept from `develop` - are each a finding past
// its bound, once and then hourly, naming the next command.

use l7r_gate_task_tree::told;
use l7r_lane::lane_log::HandIn;
use serde_json::{json, Value};

use super::{
    memory, period, read, said, stalls, tier_red, Bounds, Lane, Red, HAND_IN, QUEUED, TIER_RED,
};

fn at(utc: &str) -> f64 {
    l7r_base::iso::parse(utc).unwrap()
}

fn run(utc: &str, id: &str, red: &[&str]) -> Value {
    let code = i32::from(!red.is_empty());
    json!({"utc": utc, "event": "run", "tier": "check", "id": id, "code": code, "red": red,
        "attempt": format!("/a/{id}.log")})
}

// Lines of the tier as the lane recorded them, cut short: `develop` moved, check-2896 red, check-2897's repair r570 filed, then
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
    let since = tier_red(&odd).unwrap().since;
    assert!((since - at("2026-12-16T12:00:00Z")).abs() < f64::EPSILON);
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

// The tier, red since 11:31:27Z, is said at 11:51:27Z and not at 11:50Z, is quiet once said, and is said again at 12:51:27Z.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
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
    let text = &found[0].line;
    let parts = [
        "stood red 20 minutes (since 2026-12-16T11:31:27Z, check-2898)",
        "no change ejected and no repair filed",
        "/a/check-2898.log",
        "make task-add F=",
    ];
    assert_eq!(lacks(text, &parts), [""; 0]);
    assert_eq!(found[0].evidence["key"], "2026-12-16T11:31:27Z#0");
    assert_eq!(found[0].evidence["snapshot"], "check-2898");
    let log = [woke(first, &found)];
    assert!(stalls(&lane, &log, first + 3599.0, &b).is_empty());
    let again = stalls(&lane, &log, first + 3600.0, &b);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].evidence["key"], "2026-12-16T11:31:27Z#1");
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn a_hand_in_waiting_an_hour_wakes_naming_the_oldest() {
    let lane = Lane {
        waiting: vec![
            hand_in("485", "T151", "bbbbbbbbbbbb", "2026-12-16T11:20:00Z"),
            hand_in("485", "T136", "aaaaaaaaaaaa", "2026-12-16T11:00:00Z"),
            hand_in("477", "T1", "cccc", "late"),
        ],
        batch_open: true,
        unmoved: Some(("lane: work has waited".to_owned(), 0.0)),
        ..Lane::default()
    };
    let b = bounds();
    assert!(stalls(&lane, &[], at("2026-12-16T11:59:59Z"), &b).is_empty());
    let found = stalls(&lane, &[], at("2026-12-16T12:00:00Z"), &b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, HAND_IN);
    let text = &found[0].line;
    let parts = [
        "3 hand-in(s) wait on the lane, the oldest 485 T136 (aaaaaaaaaa) handed in 60 minutes ago",
        "make lane",
    ];
    assert_eq!(lacks(text, &parts), [""; 0]);
    assert_eq!(found[0].evidence["commit"], "aaaaaaaaaaaa");
}

// Hand-ins queued with no batch open, and the work kept from `develop` past its bound, wake the session with the heartbeat's line
// and what the queue waits on.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn validation_queued_with_no_batch_and_main_unmoved_wakes_with_what_it_waits_on() {
    let now = at("2026-12-16T13:10:00Z");
    let stall = "lane: work has waited 35 minutes to reach develop (abc) - it waits on: 1 hand-in(s) waiting";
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
    let text = &found[0].line;
    assert!(text.starts_with("watchdog: validation has 1 hand-in(s) queued and no batch open"));
    let parts = [
        "the correctness tier red since 2026-12-16T11:31:27Z (check-2898); open repair(s) r570, r571; memory: a handout refused",
        "make lane shows its state",
    ];
    assert_eq!(lacks(text, &parts), [""; 0]);
    assert!(text.ends_with(stall));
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
    let t = told::dir("lane-watchdog-stall");
    let common = t.path();
    let dir = l7r_base::names::lane_dir(common);
    std::fs::create_dir_all(&dir).unwrap();
    let lines: String = tier().iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(
        dir.join(l7r_base::names::LANE_LOG),
        lines + "{\"event\":\"start\"}\n",
    )
    .unwrap();
    let lane = read(common, at("2026-12-16T13:00:00Z"), 1800.0);
    assert_eq!(lane.tier.len(), tier().len());
    assert!(lane.waiting.is_empty() && lane.unmoved.is_none() && lane.repairs.is_empty());
    assert!(!lane.batch_open && lane.memory.is_none());
}

// The live reading over a clone whose `develop` lacks a waiting hand-in, with repair r1 open: the hand-in waiting, the stall's
// line and its start read from the heartbeat (the hand-in's arrival), the repair named.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_reading_names_the_waiting_hand_in_the_stall_and_the_open_repair() {
    use l7r_lane::lane_log::write::{file, Entry};
    let t = told::dir("lane-watchdog-stall-live");
    let git = |args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(t.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args);
        let out = l7r_gate_core::spawn::output(&mut git).unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    let _ = git(&["init", "-q"]);
    let _ = git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    let _ = git(&[
        "update-ref",
        "--create-reflog",
        "refs/remotes/origin/main",
        "HEAD",
    ]);
    // the stall is the work kept from `develop`, which here stands at main
    let _ = git(&[
        "update-ref",
        "--create-reflog",
        "refs/heads/develop",
        "HEAD",
    ]);
    let _ = git(&["commit", "-q", "--allow-empty", "-m", "485 T136"]);
    let sha = git(&["rev-parse", "HEAD"]);
    let _ = git(&["branch", "task/485-T136", &sha]);
    let common = t.path().join(".git");
    let e = Entry {
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T5".to_owned()],
        kind: "fix".to_owned(),
        ejected: vec!["abc".to_owned()],
        batch: "check-7".to_owned(),
        why: "red".to_owned(),
        units: Vec::new(),
        attempt: "a.log".to_owned(),
    };
    assert_eq!(file(&common, "2026-12-03T10:00:00Z", &e).unwrap(), "r1");
    let eject = json!({"repair": "r1", "change": "abc", "branch": "staging", "batch": "check-7"});
    crate::log::append(&common, "2026-12-03T10:00:01Z", "eject", &eject).unwrap();
    let done = json!({"utc": "2026-12-03T11:02:00Z", "event": "done", "commit": sha, "detail": "485 T136", "handed_in": true});
    std::fs::write(common.join(l7r_base::names::POOL_LOG), format!("{done}\n")).unwrap();
    let (_, moved) = l7r_lane::lane_wake::heartbeat::develop_moved(&common).unwrap();
    let lane = read(&common, moved + 3600.0, 1800.0);
    assert_eq!(lane.waiting.len(), 1, "{lane:?}");
    assert_eq!(lane.waiting[0].commit, sha);
    let (stall, since) = lane.unmoved.unwrap();
    assert!(stall.contains("485 T136"), "{stall}");
    assert!((since - at("2026-12-03T11:02:00Z")).abs() < f64::EPSILON);
    assert_eq!(lane.repairs, ["r1"]);
}

// With validation switched off, a batch left open is parked, so none is read as open and it hides no queue; the stall's line
// names the switch.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts VALIDATION_STOPS_APART.no_stall_said.
#[test]
fn validation_off_reads_a_parked_batch_as_none_open_and_names_the_switch() {
    let t = told::dir("lane-watchdog-validation");
    let git = |args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(t.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args);
        let out = l7r_gate_core::spawn::output(&mut git).unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    let _ = git(&["init", "-q"]);
    let _ = git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    let _ = git(&[
        "update-ref",
        "--create-reflog",
        "refs/heads/develop",
        "HEAD",
    ]);
    let _ = git(&["commit", "-q", "--allow-empty", "-m", "f"]);
    let _ = git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let common = t.path().join(".git");
    let batch = json!({"batch": "lane-569", "changes": ["abcdef1"]});
    crate::log::append(&common, "2026-12-17T10:00:00Z", "batch", &batch).unwrap();
    let (_, moved) = l7r_lane::lane_wake::heartbeat::develop_moved(&common).unwrap();
    assert!(read(&common, moved + 7200.0, 1800.0).batch_open);
    std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
    let record = json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": "2026-12-17T19:00:00Z"}});
    std::fs::write(
        t.path().join(l7r_lane_facts::switches::FILE),
        record.to_string(),
    )
    .unwrap();
    let lane = read(&common, moved + 7200.0, 1800.0);
    assert!(!lane.batch_open);
    let (stall, _) = lane.unmoved.unwrap();
    let named = "validation is OFF by the switch (";
    assert!(stall.contains(named), "{stall}");
    assert!(!stall.contains("lane-569"), "{stall}");
}

// A snapshot of another id supersedes a red, which then no longer stands. A snapshot of the red's own id, as its bisection takes,
// does not settle it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn a_red_a_later_snapshot_superseded_no_longer_stands() {
    let snapshot =
        |utc: &str, id: &str| json!({"utc": utc, "event": "snapshot", "tier": "check", "id": id});
    let mut lines = vec![
        snapshot("2026-12-21T10:24:57Z", "check-3479"),
        run("2026-12-21T10:51:28Z", "check-3479", &["hooks-changed"]),
        snapshot("2026-12-21T12:00:00Z", "check-3479"),
        run("2026-12-21T12:36:04Z", "check-3479", &["rust-changed"]),
    ];
    assert!((tier_red(&lines).unwrap().since - at("2026-12-21T10:51:28Z")).abs() < f64::EPSILON);
    lines.push(snapshot("2026-12-21T12:42:54Z", "check-3480"));
    assert_eq!(tier_red(&lines), None);
    let lane = Lane {
        tier: lines.clone(),
        ..Lane::default()
    };
    assert!(stalls(&lane, &[], at("2026-12-21T13:12:42Z"), &bounds()).is_empty());
    // the new snapshot's own red stands from its run
    lines.push(run("2026-12-21T13:35:45Z", "check-3480", &["rust-changed"]));
    assert_eq!(tier_red(&lines).unwrap().id, "check-3480");
}

// The red of check-3479, named by an open repair task and by the arbiter's ruling `ask:check-3479-frozen`, is placed and said no
// more; the queue's line still names it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn a_red_an_open_task_or_a_ruling_names_is_placed_and_not_said() {
    let lane = |placed: &[&str]| Lane {
        tier: vec![run(
            "2026-12-21T10:51:28Z",
            "check-3479",
            &["hooks-changed"],
        )],
        placed: placed.iter().map(|p| (*p).to_owned()).collect(),
        ..Lane::default()
    };
    let now = at("2026-12-21T13:12:42Z");
    let b = bounds();
    assert_eq!(stalls(&lane(&[]), &[], now, &b).len(), 1);
    assert_eq!(
        stalls(&lane(&["- [ ] T09 check-34790 red"]), &[], now, &b).len(),
        1
    );
    assert!(stalls(
        &lane(&["- [ ] T01 promotion's reds check-3479 do not reproduce"]),
        &[],
        now,
        &b
    )
    .is_empty());
    assert!(stalls(&lane(&["ask:check-3479-frozen"]), &[], now, &b).is_empty());
    let mut queued = lane(&["ask:check-3479-frozen"]);
    queued.waiting = vec![hand_in("501", "T01", "abc", "2026-12-21T13:12:00Z")];
    queued.unmoved = Some(("heartbeat: stalled".to_owned(), at("2026-12-21T12:00:00Z")));
    let found = stalls(&queued, &[], now, &b);
    assert_eq!(found.len(), 1, "{found:?}");
    let names = "the correctness tier red since 2026-12-21T10:51:28Z (check-3479)";
    assert_eq!(lacks(&found[0].line, &[names]), [""; 0]);
}

// The live reading reads what places a red from the coordinator's tree (here the common directory's parent) while a red stands,
// and nothing while none does.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_reading_reads_the_placings_only_while_a_red_stands() {
    let t = told::dir("lane-watchdog-stall-placed");
    let common = t.path().join(".git");
    let dir = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&dir).unwrap();
    let d = t.path().join("specs/9501-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("tasks.md"),
        "# Tasks\n\n- [ ] T01 check-3479's red\n",
    )
    .unwrap();
    let red = run("2026-12-21T10:51:28Z", "check-3479", &["hooks-changed"]);
    std::fs::write(dir.join(l7r_base::names::LANE_LOG), format!("{red}\n")).unwrap();
    let now = at("2026-12-21T13:12:42Z");
    assert_eq!(
        read(&common, now, 1800.0).placed,
        ["- [ ] T01 check-3479's red"]
    );
    let moved = json!({"utc": "2026-12-21T11:00:00Z", "event": "moved", "tier": "check"});
    std::fs::write(
        dir.join(l7r_base::names::LANE_LOG),
        format!("{red}\n{moved}\n"),
    )
    .unwrap();
    assert!(read(&common, now, 1800.0).placed.is_empty());
}
