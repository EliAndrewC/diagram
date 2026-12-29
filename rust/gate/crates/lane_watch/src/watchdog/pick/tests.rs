// A free tree's pick is the session's at once where the session hands out the work. Where the lane's runner does, it is the
// session's only once the runner has not filled the tree within its bound and has no brief under way.

use karo_gate_task_tree::told;
use serde_json::json;

use super::{finding, offered, Light, Runner, Standing, Stood, FILE, LIGHT_S};
use crate::watchdog::find::Live;

const FREED: f64 = 1_797_709_560.0;

fn refused(since: f64) -> Standing {
    Standing {
        since,
        said: "refused: builder-tree: its builder still lives".to_owned(),
        told: false,
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_tree_the_runner_fills_is_a_finding_only_past_its_bound_with_no_brief_under_way_and_once() {
    let picks = ["495 T40".to_owned(), "495 T41".to_owned()];
    let stood = |p: &str| Stood {
        tree: Some(("/w/b3".to_owned(), FREED)),
        // 495 T40's refusal is newer than the tree's release, 495 T41's older
        refused: Some(refused(if p == "495 T40" {
            FREED + 500.0
        } else {
            FREED - 900.0
        })),
        // a refusal's own time counts, never the check that saw the task offered again after its brief
        offered: FREED + 600.0,
        light: None,
    };
    let briefing = std::cell::Cell::new(false);
    let at = |now: f64, log: &[serde_json::Value]| {
        let r = Runner {
            stood: &stood,
            briefing: &|| briefing.get(),
            now,
            bound: 600.0,
            log,
        };
        finding(&picks, Some(&r))
    };
    assert_eq!(at(FREED + 599.0, &[]), None);
    // past the bound, a brief of the runner's under way: silent
    briefing.set(true);
    assert_eq!(at(FREED + 660.0, &[]), None);
    briefing.set(false);
    // the task refused longest is named, with what the runner said
    let f = at(FREED + 660.0, &[]).unwrap();
    assert!(f.line.contains("(/w/b3) is free and the lane's runner has not filled it in 11 minutes - it has not started 495 T41"), "{}", f.line);
    assert!(
        f.line
            .contains("last said: refused: builder-tree: its builder still lives"),
        "{}",
        f.line
    );
    // said once for that tree, whichever task is named, then again an hour on
    let log = [
        json!({"event": "wake", "t": FREED + 660.0, "found": [{"kind": f.kind, "evidence": f.evidence}]}),
    ];
    assert_eq!(at(FREED + 1200.0, &log), None);
    assert!(at(FREED + 660.0 + 3601.0, &log).is_some());
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_session_s_own_pick_is_a_finding_at_once_and_no_pick_is_none() {
    let picks = ["477 T5".to_owned()];
    let f = finding(&picks, None).unwrap();
    assert_eq!(
        f.line,
        "watchdog: a builder tree is free and make builder-next offers 477 T5 - brief it"
    );
    assert_eq!(f.evidence, json!({"picks": ["477 T5"]}));
    assert_eq!(finding(&[], None), None);
    // a pick the runner never tried, for a tree not made yet
    let r = Runner {
        stood: &|_| Stood::default(),
        briefing: &nobody,
        now: FREED,
        bound: 600.0,
        log: &[],
    };
    let f = finding(&picks, Some(&r)).unwrap();
    assert!(f.line.contains("a builder tree is free"), "{}", f.line);
    assert!(
        f.line.contains("its log holds no refusal of it"),
        "{}",
        f.line
    );
}

// No brief is being written.
fn nobody() -> bool {
    false
}

// A light task is said only while the light count is not reached and nothing has filled the light trees for an hour, whatever tree of
// theirs has been free longest; then once an hour.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_light_task_is_a_finding_only_where_nothing_fills_the_light_trees() {
    let picks = ["497 T97".to_owned()];
    let at = |at_work: usize, now: f64, log: &[serde_json::Value]| {
        let stood = |_: &str| Stood {
            light: Some(Light {
                at_work,
                count: 9,
                changed: FREED,
            }),
            ..Stood::default()
        };
        let r = Runner {
            stood: &stood,
            briefing: &nobody,
            now,
            bound: 600.0,
            log,
        };
        finding(&picks, Some(&r))
    };
    assert_eq!(at(8, FREED + LIGHT_S - 1.0, &[]), None);
    assert_eq!(at(9, FREED + 9.0 * LIGHT_S, &[]), None);
    let f = at(8, FREED + LIGHT_S, &[]).unwrap();
    assert!(
        f.line
            .contains("8 of 9 light builders work and no light tree has been taken since")
            && f.line.contains("497 T97 is ready"),
        "{}",
        f.line
    );
    let log = [
        json!({"event": "wake", "t": FREED + LIGHT_S, "found": [{"kind": f.kind, "evidence": f.evidence}]}),
    ];
    assert_eq!(at(8, FREED + LIGHT_S + 60.0, &log), None);
    assert!(at(8, FREED + 2.0 * LIGHT_S + 1.0, &log).is_some());
}

// The live reading over a clone: the tree and the refusal read from the pool and the lane's log, as the runner lives and once it has
// stopped.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_reading_asks_the_runner_s_process_the_pool_and_the_lane_s_log() {
    use karo_text::builder_pool::{write, Tree};
    let t = told::dir("lane-watchdog-pick");
    t.real_locks();
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    karo_gate_core::ci::fixtures::git(&repo, &["init", "-q"]);
    let common = repo.join(".git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let names = karo_lane::pool_hold::run::parse("495 T40").unwrap();
    karo_lane::pool_hold::run::set(&common, &names, ("a set", "r"), (false, 2, 10)).unwrap();
    let by = karo_lane::tiers::By {
        why: "497 T16's test",
        who: "test",
        utc: "2026-12-19T19:00:00Z",
    };
    karo_lane::tiers::set(&repo, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let tree = |name: &str, task: &str, since: &str| {
        let at = t.path().join(name);
        std::fs::create_dir_all(&at).unwrap();
        Tree {
            tree: at,
            feature: String::new(),
            tasks: if task.is_empty() {
                Vec::new()
            } else {
                vec![task.to_owned()]
            },
            since: since.to_owned(),
        }
    };
    // a light tree long free takes no Rust task, and a held tree is not free
    let pool = [
        tree("light1", "", "2026-12-19T10:00:00Z"),
        tree("b1", "T9", "2026-12-19T10:00:00Z"),
        tree("b2", "", "2026-12-19T19:50:00Z"),
        tree("b3", "", "2026-12-19T19:46:00Z"),
    ];
    write(&common, &pool).unwrap();
    let mv = json!({"move": crate::dispatch::run::REFUSED, "task": "495 T40 (repair r7)", "run": "r", "said": "refused: no tree"});
    crate::log::append(&common, "2026-12-19T19:47:00Z", crate::moves::MOVE, &mv).unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: None,
    };
    let picks = ["495 T40".to_owned()];
    let at = |utc: &str| live.pick(&picks, karo_os::iso::parse(utc).unwrap(), 600.0);
    let held = karo_os::tool::flock_within(&lane.join(karo_lane::lane_wake::CHECK_LOCK), 1.0);
    let held = held.unwrap().unwrap();
    assert_eq!(at("2026-12-19T19:56:59Z"), None);
    let f = at("2026-12-19T19:57:00Z").unwrap();
    assert!(f.line.contains("b3) is free"), "{}", f.line);
    assert!(
        f.line
            .contains("refused since 2026-12-19T19:47:00Z, last said: refused: no tree"),
        "{}",
        f.line
    );
    // a task just offered, never refused, for a tree free ten minutes and more: the runner has its whole bound from there, over checks a
    // minute apart
    let new = ["495 T42".to_owned()];
    let from = karo_os::iso::parse("2026-12-19T21:00:00Z").unwrap();
    let after = |s: f64| live.pick(&new, from + s, 600.0);
    for m in 0..10 {
        assert_eq!(after(f64::from(m) * 60.0), None, "{m} minutes on");
    }
    let f = after(600.0).unwrap();
    assert!(
        f.line
            .contains("in 10 minutes - it has not started 495 T42: its log holds no refusal"),
        "{}",
        f.line
    );
    // a member offered beside a free tree is said under designated work as without it
    let designated = |d| {
        karo_lane::pool_hold::designated::change(&common, |was| *was = d).unwrap();
    };
    designated(Some(karo_lane::pool_hold::designated::Designated {
        names: vec!["495 T42".to_owned()],
        ..Default::default()
    }));
    assert_eq!(after(600.0), Some(f));
    designated(None);
    // a light task: the clock is the light trees' last change, not the one longest free
    karo_gate_core::ci::fixtures::tasks(
        &repo,
        "specs/open/features/497-x",
        &["T41 [kind: docs/tooling] a page"],
    );
    let docs = ["497 T41".to_owned()];
    let light = |utc: &str| live.pick(&docs, karo_os::iso::parse(utc).unwrap(), 600.0);
    // ready only now, the trees unchanged since ten: nothing is said until it has waited the hour itself
    for m in (0..60).step_by(5) {
        let utc = format!("2026-12-19T13:{m:02}:00Z");
        assert_eq!(light(&utc), None, "{utc}");
    }
    let said = light("2026-12-19T14:00:00Z").unwrap();
    assert!(
        said.line
            .contains("no light tree has been taken since 2026-12-19T10:00:00Z"),
        "{}",
        said.line
    );
    let mut more = pool.to_vec();
    more.push(tree("light2", "", "2026-12-19T13:40:00Z"));
    write(&common, &more).unwrap();
    assert_eq!(light("2026-12-19T14:01:00Z"), None);
    // the runner stopped: the session's pick, at once
    assert!(karo_os::tool::flock(&held, "-u"));
    assert!(at("2026-12-19T19:47:30Z")
        .unwrap()
        .line
        .ends_with("- brief it"));
}

// Would catch: a pick's time lost between two checks or while its brief is under way, kept over a time nothing watched, or carried to
// another pick.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_pick_is_offered_since_the_first_check_that_saw_it() {
    let t = told::dir("lane-watchdog-pick-offered");
    let lane = karo_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&lane).unwrap();
    let at = |picks: &[&str], now: f64| {
        let picks: Vec<String> = picks.iter().map(|p| (*p).to_owned()).collect();
        let since = offered(t.path(), &picks, now, 600.0);
        picks.iter().map(|p| since[p]).collect::<Vec<f64>>()
    };
    assert_eq!(at(&["a"], 1000.0), [1000.0]);
    assert_eq!(at(&["b", "a"], 1060.0), [1060.0, 1000.0]);
    // out of the offer while briefed, and back
    assert_eq!(at(&["b"], 1120.0), [1060.0]);
    assert_eq!(at(&["a", "b"], 1659.0), [1000.0, 1060.0]);
    // unseen for the bound: nothing is known of the time between
    assert_eq!(at(&["b"], 2258.0), [1060.0]);
    assert_eq!(at(&["a", "b"], 2259.0), [2259.0, 1060.0]);
    // a torn record
    std::fs::write(lane.join(FILE), "{").unwrap();
    assert_eq!(at(&["b"], 2400.0), [2400.0]);
}
