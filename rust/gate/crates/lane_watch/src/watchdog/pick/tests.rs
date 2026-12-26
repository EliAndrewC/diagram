// A free tree's pick is the session's at once where the session hands out the work. Where the lane's runner does, it is the
// session's only once the runner has not filled the tree within its bound and has no brief under way.

use l7r_gate_task_tree::told;
use serde_json::json;

use super::{finding, Light, Runner, Standing, Stood, LIGHT_S};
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
    use l7r_text::builder_pool::{write, Tree};
    let t = told::dir("lane-watchdog-pick");
    t.real_locks();
    let repo = t.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    l7r_gate_core::ci::fixtures::git(&repo, &["init", "-q"]);
    let common = repo.join(".git");
    let lane = l7r_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let names = l7r_lane::pool_hold::run::parse("495 T40").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "r"), (false, 2, 10)).unwrap();
    let by = l7r_lane::tiers::By {
        why: "497 T16's test",
        who: "test",
        utc: "2026-12-19T19:00:00Z",
    };
    l7r_lane::tiers::set(&repo, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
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
    let at = |utc: &str| live.pick(&picks, l7r_os::iso::parse(utc).unwrap(), 600.0);
    let held = l7r_os::tool::flock_within(&lane.join(l7r_lane_facts::runner::RUNNER_LOCK), 1.0);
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
    // a light task: the clock is the light trees' last change, not the one longest free
    std::fs::create_dir_all(repo.join("specs/open/features/497-x")).unwrap();
    std::fs::write(
        repo.join("specs/open/features/497-x/tasks.md"),
        "# Tasks\n\n- [ ] T41 [kind: docs/tooling] a page\n",
    )
    .unwrap();
    let docs = ["497 T41".to_owned()];
    let light = |utc: &str| live.pick(&docs, l7r_os::iso::parse(utc).unwrap(), 600.0);
    let said = light("2026-12-19T11:00:00Z").unwrap();
    assert!(
        said.line
            .contains("no light tree has been taken since 2026-12-19T10:00:00Z"),
        "{}",
        said.line
    );
    let mut more = pool.to_vec();
    more.push(tree("light2", "", "2026-12-19T10:40:00Z"));
    write(&common, &more).unwrap();
    assert_eq!(light("2026-12-19T11:00:00Z"), None);
    // the runner stopped: the session's pick, at once
    assert!(l7r_os::tool::flock(&held, "-u"));
    assert!(at("2026-12-19T19:47:30Z")
        .unwrap()
        .line
        .ends_with("- brief it"));
}
