// The promotion's heartbeat, on a scratch repository and the wait's own clock: a correctness tier that takes no snapshot while
// `staging` stands ahead of `develop`, and a repair no builder holds, each wake `make lane-wait` with one line once past its
// bound.

use std::cell::Cell;
use std::path::Path;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::tests::{git, tick, HOLD_S};
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{
    ahead, frozen, last_sign, tier_alive_of, unheld, unheld_of, Change, Open, Watch, FROZEN,
    FROZEN_S, UNHELD, UNHELD_S,
};
use crate::log;
use l7r_lane::lane_wake::heartbeat::HEARTBEAT_S;

// A line of the lane's log at `utc`.
fn at(common: &Path, utc: &str, event: &str, fields: &Value) {
    log::append(common, utc, event, fields).unwrap();
}

// A repository whose `develop` is its first commit and whose `staging` holds one hand-in more: the scratch dir, the common
// directory, `develop`'s tip, the hand-in's sha and its commit time.
fn tiers(name: &str) -> (TempDir, std::path::PathBuf, String, String, f64) {
    let t = TempDir::new(name);
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let develop = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &develop]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "477 T93: a hand-in"],
    );
    let hand_in = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &hand_in]);
    let ct: f64 = git(t.path(), &["log", "-1", "--format=%ct", &hand_in])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    (t, common, develop, hand_in, ct)
}

// A frozen tier: its last snapshot long ago, its runner restarted in place, a repair of its take of main owed, and `staging`
// ahead of `develop`. `origin/main` is absent, so the heartbeat says nothing. The wait wakes with one line that names the oldest
// wait and why, written `owed`; a wait started again is quiet for the rest of that period and says it again at the next.
#[test]
fn a_tier_that_takes_no_snapshot_while_staging_is_ahead_wakes_the_wait_once_a_ceiling() {
    let (_t, common, develop, hand_in, ct) = tiers("lane-wake-frozen");
    at(
        &common,
        "2026-01-01T00:00:00Z",
        "snapshot",
        &json!({"tier": "check", "id": "check-1636"}),
    );
    at(
        &common,
        "2026-01-01T00:00:10Z",
        "run",
        &json!({"tier": "check", "id": "check-1636", "red": []}),
    );
    at(
        &common,
        "2026-01-01T00:05:00Z",
        "owed",
        &json!({"tier": "check", "why": "main", "repair": "r326", "line": "lane: r326"}),
    );
    for _ in 0..2 {
        at(
            &common,
            "2026-01-01T00:06:00Z",
            "stop",
            &json!({"tier": "check", "why": "the lane's tree's tool moved under this runner"}),
        );
        at(
            &common,
            "2026-01-01T00:06:00Z",
            "start",
            &json!({"tier": "check", "why": "make lane-start"}),
        );
    }
    // the tier's owed line read past the mark, as the prompt would have shown it
    let _ = l7r_lane::lane_wake::take_unread(&common);
    let clock = Cell::new(ct + 2.0 * FROZEN_S + 10.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
    let alive = || false;
    let tier_alive = || true;
    let none = Vec::new;
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        offer: None,
        drained: None,
        promotion: Some(Watch {
            frozen_s: FROZEN_S,
            unheld_s: UNHELD_S,
            tier_alive: &tier_alive,
            unheld: &none,
        }),
        quiet: None,
    };
    let first = wait(&w).unwrap();
    assert_eq!(first.len(), 1, "{first:?}");
    let head = format!(
        "lane: the correctness tier has taken no snapshot for 60 minutes (its last check-1636 at 2026-01-01T00:00:00Z) while staging stands 1 commit(s) ahead of develop ({}) - the oldest waiting: {} 477 T93: a hand-in (60 minutes); why: it owes repair r326 (main); its runner started 2 time(s) since with no snapshot taken - make lane shows its state",
        &develop[..10],
        &hand_in[..10]
    );
    assert!(first[0].starts_with(&head), "{first:?}");
    assert_eq!(sleeps.get(), 0);
    let said = || {
        log::read(&common)
            .to_vec()
            .iter()
            .filter(|l| l["why"] == FROZEN)
            .count()
    };
    assert_eq!(said(), 1);
    // re-armed: quiet the rest of the second ceiling, said again at the third
    let again = wait(&w).unwrap();
    let (again, want) = (&again[0], "has taken no snapshot for 90 minutes");
    assert!(again.contains(want), "{again}");
    assert_eq!(said(), 2);
    let polls = sleeps.get();
    assert!((355..=360).contains(&polls), "{polls}");
}

// An open repair no builder holds, filed past its bound, wakes the wait with one line that names it and why it is passed over. It
// is said once a stall, so a wait started again waits for what comes next, and the repairs are asked at most once each `ASK_S`.
#[test]
fn a_repair_no_builder_holds_past_its_bound_wakes_the_wait_once() {
    let t = TempDir::new("lane-wake-unheld");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r329", "kind": "integrate"});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let filed = l7r_base::iso::parse("2026-12-07T14:05:26Z").unwrap();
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
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        offer: None,
        drained: None,
        promotion: Some(Watch {
            frozen_s: FROZEN_S,
            unheld_s: UNHELD_S,
            tier_alive: &alive,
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

fn change(sha: &str, at: f64) -> Change {
    Change {
        sha: sha.to_owned(),
        at,
        subject: "x".repeat(70),
    }
}

// Each reason the tier stands, read from its own lines and its runner; and the quiet cases.
#[test]
fn the_freeze_names_why_the_tier_stands() {
    let dev = "d".repeat(40);
    let c = [change(&"a".repeat(40), 0.0)];
    let line = |full: &[Value], alive: bool| {
        frozen(full, &dev, &c, alive, 4000.0, 1800.0).unwrap()["line"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // no snapshot ever, the runner down
    let l = line(&[], false);
    assert!(l.contains("for 67 minutes (none in the log)"), "{l}");
    let want = format!("aaaaaaaaaa {} (67 minutes)", "x".repeat(60));
    assert!(l.contains(&want), "{l}");
    let want = "why: the correctness tier's runner is not running (make lane-start starts it) - ";
    assert!(l.contains(want), "{l}");
    // nothing to say: said so
    assert!(line(&[], true).contains("why: no line of the tier says why - "));
    // a snapshot still running, its start the clock
    let snap = json!({"utc": "1970-01-01T00:01:40Z", "event": "snapshot", "tier": "check", "id": "check-9"});
    let l = line(std::slice::from_ref(&snap), true);
    let want = "for 65 minutes (its last check-9 at 1970-01-01T00:01:40Z)";
    assert!(l.contains(want), "{l}");
    assert!(l.contains("its snapshot check-9 has not finished (65 minutes since it started; its attempt file l7r-lane/attempts/check-9.log)"), "{l}");
    // ended red, cut short at a change that waits, and owing a line with no repair
    let full = [
        snap.clone(),
        json!({"event": "run", "tier": "check", "id": "check-9", "red": ["rust/gate/crates/lane test"]}),
        json!({"event": "waits", "tier": "check", "change": "b".repeat(40), "repair": "r329"}),
        json!({"event": "owed", "tier": "check", "why": "taken-ids"}),
        json!({"event": "owed", "tier": "check", "why": "taken-ids"}),
        json!({"event": "owed", "why": "lane's own, not the tier's"}),
    ];
    let l = line(&full, true);
    let want = "why: its snapshot check-9 ended red (rust/gate/crates/lane test) and was not run again; its snapshot is cut short at bbbbbbbbbb, which waits on repair r329; it owes taken-ids - ";
    assert!(l.contains(want), "{l}");
    // a green run says nothing of itself
    let green = [
        snap.clone(),
        json!({"event": "run", "tier": "check", "id": "check-9", "red": []}),
    ];
    assert!(line(&green, true).contains("why: no line of the tier says why"));
    // quiet: no change waiting, a freeze younger than its bound, a ceiling already said
    assert!(frozen(&[], &dev, &[], true, 4000.0, 1800.0).is_none());
    assert!(frozen(&[], &dev, &c, true, 1000.0, 1800.0).is_none());
    let fields = frozen(&[], &dev, &c, true, 4000.0, 1800.0).unwrap();
    let mut said = fields.clone();
    said["event"] = json!("owed");
    assert!(frozen(&[said], &dev, &c, true, 4000.0, 1800.0).is_none());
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
    let f = unheld(&entries, &open, &lane, 3600.0, 1800.0).unwrap();
    assert_eq!(f["repairs"], json!(["r1"]));
    assert!(f["line"]
        .as_str()
        .unwrap()
        .contains(": r1 (60 minutes; ready) - "));
    assert!(unheld(&entries, &open[1..4], &lane, 3600.0, 1800.0).is_none());
}

// Catches a repair said once and then left for hours after a later builder of it stopped, and one named the moment its builder ends,
// its filing hours old.
#[test]
fn a_repair_left_again_is_said_again_and_its_clock_is_the_stall_s() {
    let entries = [json!({"repair": "r1", "utc": "1970-01-01T00:00:00Z"})];
    let lane =
        [json!({"utc": "1970-01-01T01:00:00Z", "event": "owed", "why": UNHELD, "repairs": ["r1"]})];
    let said = |since: f64, now: f64| {
        let open = [stands("r1", "ready", Some(since))];
        unheld(&entries, &open, &lane, now, 900.0).map(|f| f["line"].to_string())
    };
    // the stall that line named, two hours on
    assert!(said(1800.0, 10_800.0).is_none());
    // a builder ended after it: its own fifteen minutes, then one line more
    assert!(said(7200.0, 8099.0).is_none());
    assert!(said(7200.0, 8100.0).unwrap().contains("r1 (15 minutes; "));
    // a sign from before the filing does not start the clock early
    let early = [stands("r1", "ready", Some(-900.0))];
    assert!(unheld(&entries, &early, &[], 899.0, 900.0).is_none());
}

// Catches a clock held back by the refused briefs of a repair no builder starts on, and one started early by an end that is not read.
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
#[test]
fn a_repair_whose_held_tree_has_no_builder_is_open() {
    let t = TempDir::new("lane-wake-empty");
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
    std::fs::write(common.join(l7r_base::builder_pool::FILE), pool.to_string()).unwrap();
    let briefed = "2026-12-22T00:46:42Z";
    let mut lines = vec![
        json!({"utc": briefed, "event": "brief", "tree": b9, "detail": "main r690", "kind": "fix", "repair": "r690", "runner": true}),
        json!({"utc": briefed, "event": "brief", "tree": b1, "detail": "477 T1", "kind": "fix", "hand": true}),
    ];
    let write = |lines: &[Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(common.join(l7r_base::names::POOL_LOG), text).unwrap();
    };
    write(&lines);
    let why = format!("{} holds it with no builder in it - ", b9.display());
    let died = stands(
        "r690",
        &format!("{why}it died or never started"),
        l7r_base::iso::parse(briefed),
    );
    assert_eq!(unheld_of(&common)(), [died]);
    let end = "2026-12-22T00:56:00Z";
    lines.push(json!({"utc": end, "event": "builder-ended", "tree": b9, "started": "2026-12-22T00:46:50Z", "transcript": t.path().join("gone.jsonl")}));
    write(&lines);
    let ended = stands(
        "r690",
        &format!("{why}it ended {end}"),
        l7r_base::iso::parse(end),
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

// The production readers on a clone with no tiers' branches and no repairs: nothing ahead, nothing unheld.
#[test]
fn the_readers_on_a_bare_clone_find_nothing() {
    let t = TempDir::new("lane-wake-promotion-bare");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    assert!(ahead(&common).is_none());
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
    std::fs::write(common.join(l7r_base::builder_pool::FILE), pool.to_string()).unwrap();
    let found = unheld_of(&common)();
    let ids: Vec<&str> = found.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["r9"], "{found:?}");
}

// A period already said is not said again because `develop` moved under it, as each spec-only filing moves it.
#[test]
fn a_ceiling_said_is_not_said_again_when_develop_moves_by_a_filing() {
    let c = [change(&"a".repeat(40), 0.0)];
    let mut said = frozen(&[], &"d".repeat(40), &c, true, 4000.0, 1800.0).unwrap();
    said["event"] = json!("owed");
    assert!(frozen(
        std::slice::from_ref(&said),
        &"e".repeat(40),
        &c,
        true,
        4000.0,
        1800.0
    )
    .is_none());
    // the next ceiling of the same freeze is said
    assert!(frozen(&[said], &"e".repeat(40), &c, true, 5500.0, 1800.0).is_some());
}

// Under a recorded lane hold the frozen tier's line is still written, once a period, but as `info`: the tier rests by choice, so
// it wakes no one. Under a pause of the pool alone, which stops handouts and not the lane, it owes.
#[test]
fn a_freeze_under_a_lane_hold_is_written_owing_nothing_and_under_a_pause_alone_owes() {
    let (_t, common, _develop, _hand_in, ct) = tiers("lane-wake-frozen-stopped");
    at(
        &common,
        "2026-01-01T00:00:00Z",
        "snapshot",
        &json!({"tier": "check", "id": "check-1"}),
    );
    l7r_lane::pool_hold::pause(&common, "the GM's wind-down", "2026-01-01T00:00:00Z").unwrap();
    let hold = l7r_lane::lane_hold::Hold {
        utc: "2026-01-01T00:00:00Z".to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    let tier_alive = || true;
    let none = Vec::new;
    let watch = Watch {
        frozen_s: FROZEN_S,
        unheld_s: UNHELD_S,
        tier_alive: &tier_alive,
        unheld: &none,
    };
    let mut asked = 0.0;
    let full = log::read(&common);
    assert!(super::step(&common, &watch, &full, ct + 2.0 * FROZEN_S, &mut asked).unwrap());
    // the pause alone: the line owes
    l7r_lane::lane_hold::write(&common, &hold).unwrap();
    let full = log::read(&common);
    assert!(super::step(&common, &watch, &full, ct + 4.0 * FROZEN_S, &mut asked).unwrap());
    let said: Vec<Value> = log::read(&common)
        .iter()
        .filter(|l| l["why"] == FROZEN)
        .cloned()
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    let owes = said[0].get(l7r_lane::lane_wake::INFO).is_none();
    assert!(owes, "{said:?}");
    assert_eq!(said[1][l7r_lane::lane_wake::INFO], true);
}
