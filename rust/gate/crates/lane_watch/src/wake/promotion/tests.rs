// The promotion's heartbeat (477 T104): a correctness tier that takes no snapshot while `staging` stands ahead of `develop`, and a
// repair no builder holds, each past its bound, wake `make lane-wait` with one line - run on a scratch repository and the wait's own
// clock, as the heartbeat's own tests run (`wake/tests/heartbeat.rs`).

use std::cell::Cell;
use std::path::Path;

use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::tests::{git, tick, HOLD_S};
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{
    ahead, frozen, tier_alive_of, unheld, unheld_of, Change, Watch, FROZEN, FROZEN_S, UNHELD,
    UNHELD_S,
};
use crate::log;
use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;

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

// RED FIRST (477 T104): the freeze of 2026-12-07 - the tier's last snapshot check-1636, its runner restarted in place, a take of
// main's repair r326 owed, `staging` ahead of `develop` - with `origin/main` absent, so the heartbeat says nothing: the wait wakes
// with one line naming the oldest wait and why, written `owed`; a re-armed wait is quiet for the rest of that ceiling and says it
// again at the next.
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
    let _ = l7r_shared::lane_wake::take_unread(&common);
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
        pool_idle: None,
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

// RED FIRST (477 T104, the coordinator's addition: r329 sat unbriefable): an open repair no builder holds, filed past its bound,
// wakes the wait with one line naming it and why it is passed over; said once a repair, so a re-armed wait waits for what comes
// next, and the repairs are asked once a poll at most each `ASK_S`.
#[test]
fn a_repair_no_builder_holds_past_its_bound_wakes_the_wait_once() {
    let t = TempDir::new("lane-wake-unheld");
    git(t.path(), &["init", "-q"]);
    let common = t.path().join(".git");
    let dir = common.join(log::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r329", "kind": "integrate"});
    std::fs::write(dir.join(crate::repairs::FILE), format!("{entry}\n")).unwrap();
    let filed = l7r_shared::iso::parse("2026-12-07T14:05:26Z").unwrap();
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
        vec![(
            "r329".to_owned(),
            "no route briefs a feature-less repair".to_owned(),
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
        pool_idle: None,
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
        ["lane: 1 repair(s) owed with no builder holding them past 30 minutes: r329 (filed 30 minutes ago; no route briefs a feature-less repair) - make builder-next names what can be handed out, make lane lists the lane's repairs (477 T104)"]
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

// A repair filed within its bound, one whose filing time does not read, one with no entry and one already said are not said.
#[test]
fn an_unheld_repair_is_said_past_its_bound_and_once() {
    let entries = [
        json!({"repair": "r1", "utc": "1970-01-01T00:00:00Z"}),
        json!({"repair": "r2", "utc": "1970-01-01T01:00:00Z"}),
        json!({"repair": "r3", "utc": "no time"}),
        json!({"repair": "r5", "utc": "1970-01-01T00:00:00Z"}),
    ];
    let open: Vec<(String, String)> = ["r1", "r2", "r3", "r4", "r5"]
        .iter()
        .map(|r| ((*r).to_owned(), "ready".to_owned()))
        .collect();
    let lane = [json!({"event": "owed", "why": UNHELD, "repairs": ["r5"]})];
    let f = unheld(&entries, &open, &lane, 3600.0, 1800.0).unwrap();
    assert_eq!(f["repairs"], json!(["r1"]));
    assert!(f["line"]
        .as_str()
        .unwrap()
        .contains(": r1 (filed 60 minutes ago; ready) - "));
    assert!(unheld(&entries, &open[1..4], &lane, 3600.0, 1800.0).is_none());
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
    // a feature-less integrate entry, ejected (r329's shape): offered or passed over, held by no tree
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
    std::fs::write(
        common.join(l7r_shared::builder_pool::FILE),
        pool.to_string(),
    )
    .unwrap();
    let found = unheld_of(&common)();
    let ids: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(ids, ["r9"], "{found:?}");
}

// RED FIRST (477 T486): a ceiling said is not said again because `develop` moved under it by a filing - at 14:04Z to 14:35Z on
// 2026-12-13 the 30-minute ceiling of one freeze (`since` 1797168885) was written four times, once each develop's spec-only
// filings moved its tip (`l7r-lane/lane.jsonl`'s `frozen` lines).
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

// 477 T750: under a deliberate stop - a recorded lane hold - the frozen tier's line is still written, once a ceiling, but `info`:
// the tier resting is the hold working, so it wakes no one; under a pool pause alone (it stops handouts, not the lane) it owes.
#[test]
fn a_freeze_under_a_lane_hold_is_written_owing_nothing_and_under_a_pause_alone_owes() {
    let (_t, common, _develop, _hand_in, ct) = tiers("lane-wake-frozen-stopped");
    at(
        &common,
        "2026-01-01T00:00:00Z",
        "snapshot",
        &json!({"tier": "check", "id": "check-1"}),
    );
    l7r_shared::pool_hold::pause(&common, "the GM's wind-down", "2026-01-01T00:00:00Z").unwrap();
    let hold = l7r_shared::lane_hold::Hold {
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
    l7r_shared::lane_hold::write(&common, &hold).unwrap();
    let full = log::read(&common);
    assert!(super::step(&common, &watch, &full, ct + 4.0 * FROZEN_S, &mut asked).unwrap());
    let said: Vec<Value> = log::read(&common)
        .iter()
        .filter(|l| l["why"] == FROZEN)
        .cloned()
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    let owes = said[0].get(l7r_shared::lane_wake::INFO).is_none();
    assert!(owes, "{said:?}");
    assert_eq!(said[1][l7r_shared::lane_wake::INFO], true);
}
