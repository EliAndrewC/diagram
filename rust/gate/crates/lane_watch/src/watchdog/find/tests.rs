// What the watchdog looks for: each condition its reader names, open owed items only with nothing running, and the live readers
// over a clone's files.

use karo_gate_task_tree::told;
use serde_json::json;

use super::super::{disk, flag, progress, stall, twice};
use super::{find, last_write, transcript, Finding, Live, Readers, Tier};

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn each_condition_that_holds_is_a_finding_and_open_items_count_only_with_nothing_running() {
    let busy = std::cell::Cell::new(false);
    let held = std::cell::Cell::new(false);
    let r = Readers {
        due: &|| {
            vec![
                (3, "#3 brief T5 (when: 2026-12-12)".to_owned()),
                (4, "#4 judge it (when: 2026-12-12)".to_owned()),
            ]
        },
        free_pick: &|| {
            super::super::pick::finding(&["477 T5".to_owned(), "477 T6".to_owned()], None)
        },
        dispatch: &|| Some(("review lane-9".to_owned(), "/b/9.md".to_owned())),
        open: &|| vec![3, 4],
        busy: &|| busy.get(),
        orphans: &|| vec![held_b4()],
        state: &|_| None,
        still: &|| {
            vec![super::Finding {
                kind: "still",
                line: "watchdog: still".to_owned(),
                evidence: json!({}),
            }]
        },
        stalls: &|| {
            vec![super::Finding {
                kind: "tier-red",
                line: "watchdog: tier red".to_owned(),
                evidence: json!({}),
            }]
        },
        idle: &|| {
            Some(super::Finding {
                kind: "promotion-idle",
                line: "watchdog: idle".to_owned(),
                evidence: json!({}),
            })
        },
        stray: &|| {
            vec![super::Finding {
                kind: "stray-builds",
                line: "watchdog: stray".to_owned(),
                evidence: json!({}),
            }]
        },
        hooks: &|| {
            Some(super::Finding {
                kind: "slow-hook",
                line: "watchdog: slow".to_owned(),
                evidence: json!({}),
            })
        },
        line: &Vec::new,
        held: &|_| held.get(),
    };
    let all = find(&r);
    let kinds: Vec<&str> = all.iter().map(|f| f.kind).collect();
    // each item due is a finding of its own, with the words the wait's step says it in
    assert!(all[1].line.contains("#4 judge it") && !all[1].line.contains("#3"));
    let as_lane = crate::wake::due_line(4, "#4 judge it (when: 2026-12-12)");
    assert_eq!(all[1].evidence, json!({"owed": [4], "as_lane": as_lane}));
    let all = &all[1..];
    let kinds = &kinds[1..];
    assert_eq!(
        kinds,
        [
            "owed-due",
            "pick",
            "dispatch",
            "orphan",
            "promotion-idle",
            "still",
            "stray-builds",
            "slow-hook",
            "tier-red",
            "unwoken"
        ]
    );
    assert!(all[1].line.contains("offers 477 T5"), "{}", all[1].line);
    assert_eq!(all[1].evidence, json!({"picks": ["477 T5", "477 T6"]}));
    assert_eq!(all[2].evidence, json!({"bundle": "/b/9.md"}));
    // the lane's owed lines and the heartbeat's stall come from the wait's own step, so they are no finding here
    assert!(all[9].line.contains("#3, #4"), "{}", all[9].line);
    let (gone, b4) = (
        &all[3].line,
        "/w/b4 (held by 477 T440 since 2026-12-13T13:57:00Z)",
    );
    assert!(gone.contains(b4), "{gone}");
    assert_eq!(
        all[3].evidence,
        json!({"trees": [{"tree": "/w/b4", "since": "2026-12-13T13:57:00Z", "holder": "477 T440"}]})
    );
    busy.set(true);
    assert_eq!(find(&r).len(), 10);
    // under a recorded lane hold the lane's stall is no finding, and what the hold did not stop is still said: promotion idle, the owed
    // dispatch, and the open items with nothing running
    busy.set(false);
    held.set(true);
    let kinds: Vec<&str> = find(&r).iter().map(|f| f.kind).collect();
    assert_eq!(
        kinds,
        [
            "owed-due",
            "owed-due",
            "pick",
            "dispatch",
            "orphan",
            "promotion-idle",
            "still",
            "stray-builds",
            "slow-hook",
            "unwoken"
        ]
    );
    let none = Readers {
        due: &Vec::new,
        free_pick: &|| None,
        dispatch: &|| None,
        open: &Vec::new,
        busy: &bool::default,
        orphans: &Vec::new,
        state: &|_| None,
        still: &Vec::new,
        stalls: &Vec::new,
        idle: &|| None,
        stray: &Vec::new,
        hooks: &|| None,
        line: &Vec::new,
        held: &|_| false,
    };
    assert!((none.state)(&held_b4()).is_none());
    assert!(find(&none).is_empty());
}

// Each alarm of a tier is said under a hold of the other tier and is silent under a hold of its own; the machine's own, of no tier, is
// said under both.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn each_alarm_is_silent_under_a_hold_of_its_own_tier_and_said_under_the_other_s() {
    let (promotion, validation) = (Some(Tier::Promotion), Some(Tier::Validation));
    let alarms = [
        (progress::SLOW, json!({"check": true}), promotion),
        (progress::SLOW, json!({"check": false}), validation),
        (progress::climb::CLIMB, json!({"check": true}), promotion),
        (progress::climb::CLIMB, json!({"check": false}), validation),
        (progress::DEVELOP, json!({}), promotion),
        (progress::stuck::STUCK, json!({}), promotion),
        (progress::MAIN, json!({}), validation),
        (twice::KIND, json!({"tier": "check"}), promotion),
        (twice::KIND, json!({"tier": "land"}), validation),
        // a builder's check is of no tier, and an open flag is said until it is answered
        (twice::KIND, json!({"tier": null}), None),
        (flag::OPEN, json!({"flag": "check-1"}), None),
        (stall::TIER_RED, json!({}), promotion),
        (stall::HAND_IN, json!({}), validation),
        (stall::QUEUED, json!({}), validation),
        (progress::SPLIT, json!({}), None),
        (disk::KIND, json!({}), None),
    ];
    for (kind, evidence, own) in alarms {
        for held in [Tier::Promotion, Tier::Validation] {
            let r = Readers {
                due: &Vec::new,
                free_pick: &|| None,
                dispatch: &|| None,
                open: &Vec::new,
                busy: &bool::default,
                orphans: &Vec::new,
                state: &|_| None,
                still: &Vec::new,
                stalls: &|| {
                    vec![Finding {
                        kind,
                        line: "watchdog: an alarm".to_owned(),
                        evidence: evidence.clone(),
                    }]
                },
                idle: &|| None,
                stray: &Vec::new,
                hooks: &|| None,
                line: &Vec::new,
                held: &|tier| tier == held,
            };
            let said = find(&r).len() == 1;
            assert_eq!(said, own != Some(held), "{kind} {evidence} under {held:?}");
        }
    }
}

// An orphan's hold is named with its report's STATE line, in the line and in its evidence.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_orphan_is_named_with_its_report_s_state() {
    let r = Readers {
        due: &Vec::new,
        free_pick: &|| None,
        dispatch: &|| None,
        open: &Vec::new,
        busy: &bool::default,
        orphans: &|| vec![held_b4()],
        state: &|_| Some("STATE: 477 T440; handed in".to_owned()),
        still: &Vec::new,
        stalls: &Vec::new,
        idle: &|| None,
        stray: &Vec::new,
        hooks: &|| None,
        line: &Vec::new,
        held: &|_| false,
    };
    let all = find(&r);
    let want =
        "(held by 477 T440 since 2026-12-13T13:57:00Z; its report: STATE: 477 T440; handed in)";
    let line = &all[0].line;
    assert!(line.contains(want), "{line}");
    assert_eq!(
        all[0].evidence["trees"][0]["state"],
        "STATE: 477 T440; handed in"
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_session_s_transcript_is_found_by_its_id_and_its_last_write_is_its_activity() {
    let t = told::dir("lane-watchdog-transcript");
    let home = t.path().display().to_string();
    let dir = t.path().join(".claude/projects/-karo");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("s1.jsonl"), "{}\n").unwrap();
    let found = transcript(Some(&home), Some("s1"));
    assert_eq!(found.as_deref(), Some(dir.join("s1.jsonl").as_path()));
    assert_eq!(transcript(Some(&home), Some("s2")), None);
    assert_eq!(transcript(Some(&home), Some("")), None);
    assert_eq!(transcript(None, Some("s1")), None);
    assert_eq!(transcript(Some("/nowhere"), Some("s1")), None);
    assert!(last_write(found.as_deref()).is_some_and(|t| t > 1.7e9));
    assert_eq!(last_write(None), None);
}

// The live readers over a clone: the dispatch owed until an event log or the transcript holds it,
// and busy with a builder's tree held or an agent of the session running.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_readers_read_the_clone_s_files() {
    let t = told::dir("lane-watchdog-live");
    let common = t.path().join("repo/.git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let events = t.path().join("events");
    std::fs::create_dir_all(&events).unwrap();
    let live = Live {
        common: &common,
        events: &events,
        transcript: None,
    };
    assert!(live.due(1e10).is_empty());
    assert_eq!(live.dispatch(), None);
    assert!(!live.busy());
    // a review owed on the lane's open batch
    let bundle = "/c/.git/karo-lane/reviews/9.md";
    let batch = json!({"event": "batch", "batch": "lane-9", "changes": ["abc"]});
    let owed = json!({"event": "owed", "batch": "lane-9", "line": "review it", "review": bundle, "utc": "2026-12-12T00:00:00Z"});
    std::fs::write(
        lane.join(karo_text::names::LANE_LOG),
        format!("{batch}\n{owed}\n"),
    )
    .unwrap();
    assert_eq!(
        live.dispatch(),
        Some(("review it".to_owned(), bundle.to_owned()))
    );
    // the session's transcript holds its dispatch
    let file = t.path().join("s.jsonl");
    let call = json!({"type": "assistant", "message": {"content": [
        {"type": "tool_use", "name": "Agent", "input": {"prompt": format!("review {bundle}")}}
    ]}});
    std::fs::write(&file, format!("{call}\n")).unwrap();
    let told = Live {
        transcript: Some(&file),
        ..live
    };
    assert_eq!(told.dispatch(), None);
    // an agent of the session still running
    std::fs::write(&file, "{\"toolUseResult\": {\"agentId\": \"b1\"}}\n").unwrap();
    assert!(told.busy());
    // a builder's tree held
    let held = karo_text::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477-x".to_owned(),
        tasks: vec!["T5".to_owned()],
        since: "2026-12-12T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    assert!(live.busy());
}

// A tree `b4` held for a task since 13:57Z.
fn held_b4() -> karo_text::builder_pool::Tree {
    karo_text::builder_pool::Tree {
        tree: std::path::PathBuf::from("/w/b4"),
        feature: "477".to_owned(),
        tasks: vec!["T440".to_owned()],
        since: "2026-12-13T13:57:00Z".to_owned(),
    }
}

// The live orphan reader. With no transcript it finds none. A held tree past the limit, with nothing in it and no running brief
// naming it, is one until a running agent's brief names it or a wake line has said it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_live_orphan_reader_reads_the_pool_the_proc_and_the_session_s_briefs() {
    let t = told::dir("lane-watchdog-orphans");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let events = t.path().join("events");
    let none = Live {
        common: &common,
        events: &events,
        transcript: None,
    };
    let late = karo_os::iso::parse("2026-12-13T14:40:00Z").unwrap();
    assert!(none.orphans(late, 600.0, &proc).is_empty());
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let live = Live {
        transcript: Some(&file),
        ..none
    };
    let gone = live.orphans(late, 600.0, &proc);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].tree, tree);
    // nor is one whose task `make pool-hold` holds, until the hold's date has passed
    let hold = |until| {
        let name = ["477 T440".to_owned()];
        karo_lane::pool_hold::set_until(&common, &name, ("until T39 lands", "u"), until).unwrap();
    };
    hold(None);
    assert!(live.orphans(late, 600.0, &proc).is_empty());
    hold(Some(1));
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
    // nor one whose task is held off as stopped early, until the time its builder named
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let early = |until: &str| {
        let line = serde_json::json!({"utc": "2026-12-13T14:00:00Z", "event": "move", "move": "run-early", "task": "477 T440", "until": until});
        std::fs::write(&lane, format!("{line}\n")).unwrap();
    };
    early("2999-01-01T00:00:00Z");
    assert!(live.orphans(late, 600.0, &proc).is_empty());
    early("2026-12-13T14:10:00Z");
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
    // nor one held for work outside the designated set, and a member's is, as with none designated
    let designated = |name: Option<&str>| {
        use karo_lane::pool_hold::designated::{change, Designated};
        let d = name.map(|n| Designated {
            names: vec![n.to_owned()],
            ..Designated::default()
        });
        change(&common, |was| *was = d).unwrap();
        live.orphans(late, 600.0, &proc).len()
    };
    assert_eq!(designated(Some("478")), 0);
    assert_eq!(designated(Some("477")), 1);
    assert_eq!(designated(None), 1);
    // nor one whose hand-briefed builder has just ended, by the pool's log
    let at = tree.display().to_string();
    let pool = common.join(karo_text::names::POOL_LOG);
    let brief = json!({"utc": "2026-12-13T13:57:00Z", "event": "brief", "tree": at, "hand": true});
    let ended = json!({"utc": "2026-12-13T14:39:00Z", "event": "builder-ended", "tree": at, "started": "2026-12-13T13:58:00Z"});
    std::fs::write(&pool, format!("{brief}\n{ended}\n")).unwrap();
    assert!(live.orphans(late, 600.0, &proc).is_empty());
    std::fs::remove_file(&pool).unwrap();
    // said once: a wake line naming the hold
    let wake = json!({"event": "wake", "found": [{"kind": "orphan", "evidence": {"trees": [
        {"tree": tree.display().to_string(), "since": "2026-12-13T13:57:00Z"}
    ]}}]});
    std::fs::write(
        karo_text::names::lane_dir(&common).join(super::super::state::LOG),
        format!("{wake}\n"),
    )
    .unwrap();
    assert!(live.orphans(late, 600.0, &proc).is_empty());
}

// A held tree whose run-list builder has ended in it since its hold, owing the session something, is no orphan finding: that
// end's `owed` line has named the tree and woken the session.
#[test]
fn a_tree_whose_run_builder_ended_owing_since_its_hold_is_said_by_its_end_not_again() {
    let t = told::dir("lane-watchdog-orphan-ended");
    t.real_locks();
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: Some(&file),
    };
    let late = karo_os::iso::parse("2026-12-13T14:40:00Z").unwrap();
    let log = |at: &str, mv: serde_json::Value| {
        crate::log::append(&common, at, crate::moves::MOVE, &mv).unwrap();
    };
    let out = "/agents/run-477-T440.log";
    let dispatch = json!({"move": crate::dispatch::run::DISPATCHED, "task": "477 T440", "agent_log": out,
        "builder": tree.display().to_string(), "report": t.path().join("477-T440.md").display().to_string()});
    log("2026-12-13T13:56:58Z", dispatch);
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
    // ended by the runner a minute ago: a live runner has its end still to read, and with none alive no one will
    log(
        "2026-12-13T14:39:00Z",
        json!({"move": crate::dispatch::reap::REAP, "agent_log": out}),
    );
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
    let runner = karo_os::tool::flock_within(&crate::locks::lock_path(&common), 5.0);
    assert!(live.orphans(late, 600.0, &proc).is_empty());
    karo_os::tool::flock_released(&runner.unwrap().unwrap());
    log(
        "2026-12-13T14:20:00Z",
        json!({"move": crate::dispatch::run::ENDED, "task": "477 T440", "agent_log": out, "owes": true}),
    );
    assert!(live.orphans(late, 600.0, &proc).is_empty());
}

// The watchdog frees a tree whose run-list builder ended in it with its report written and nothing left in it, whether the hold
// was said or not, through the release it is handed, one line each. A tree that still carries work is left, and one whose release
// failed stays an orphan finding.
#[test]
fn the_live_mend_frees_a_clean_tree_its_run_builder_ended_in() {
    let t = told::dir("lane-watchdog-heal-live");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: Some(&file),
    };
    let late = karo_os::iso::parse("2026-12-13T14:40:00Z").unwrap();
    let report = t.path().join("477-T440.md");
    let out = "/agents/run-477-T440.log";
    let dispatch = json!({"move": crate::dispatch::run::DISPATCHED, "task": "477 T440", "agent_log": out,
        "builder": tree.display().to_string(), "report": report.display().to_string()});
    // dispatched long before the report's write, which stands at the test's own time
    crate::log::append(
        &common,
        "2026-12-13T13:56:58Z",
        crate::moves::MOVE,
        &dispatch,
    )
    .unwrap();
    let ended = json!({"move": crate::dispatch::run::ENDED, "task": "477 T440", "agent_log": out, "owes": true});
    crate::log::append(&common, "2026-12-13T14:20:00Z", crate::moves::MOVE, &ended).unwrap();
    std::fs::write(
        &report,
        "STATE: 477 T440 handed in\nFOR THE SESSION: one thing\n",
    )
    .unwrap();
    let freed = std::cell::RefCell::new(Vec::new());
    let release = |_: &std::path::Path, t: &karo_text::builder_pool::Tree| {
        freed.borrow_mut().push(t.holder());
        karo_gate_core::Reply {
            stdout: "builder-tree: b4 is free\n".to_owned(),
            stderr: String::new(),
            code: 0,
        }
    };
    let at = (late, 600.0, proc.as_path());
    let lines = live.heal(at, &|_| true, &release);
    assert_eq!(freed.borrow().as_slice(), ["477 T440"]);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["tree"], tree.display().to_string());
    assert_eq!(lines[0]["holder"], "477 T440");
    assert_eq!(lines[0]["since"], "2026-12-13T13:57:00Z");
    assert_eq!(lines[0]["code"], 0);
    assert_eq!(lines[0]["said"], "builder-tree: b4 is free");
    // work in it: nothing freed
    assert!(live.heal(at, &|_| false, &release).is_empty());
    assert_eq!(freed.borrow().len(), 1);
    // b4 no git tree: work it cannot read, so its owing end said it - no finding
    assert!(live.orphans(late, 600.0, &proc).is_empty());
    // b4 a clean repository the stub did not free: a release that failed is the finding
    karo_gate_core::ci::fixtures::git(&tree, &["init", "-q"]);
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
}

// A tree held by a repair is freed where its run-list builder ended with its report written, though the dispatch names `main r521
// (repair r521)` and not the holder `main r521`. It is freed too where the repair it was briefed for is closed (a `moot` line of
// the pool's log), whether or not a run-list builder ended in it.
#[test]
fn the_live_mend_frees_a_closed_or_ended_repair_s_clean_tree() {
    let t = told::dir("lane-watchdog-heal-repair");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b2");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: "main".to_owned(),
        tasks: vec!["r521".to_owned()],
        since: "2026-12-14T18:32:51Z".to_owned(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: Some(&file),
    };
    let late = karo_os::iso::parse("2026-12-15T16:00:00Z").unwrap();
    let at = (late, 600.0, proc.as_path());
    let release = |_: &std::path::Path, t: &karo_text::builder_pool::Tree| karo_gate_core::Reply {
        stdout: format!("builder-tree: {} is free\n", t.holder()),
        stderr: String::new(),
        code: 0,
    };
    let clean = |_: &std::path::Path| true;
    // the repair's brief, still open: nothing ended, nothing freed
    let pool = common.join(karo_text::names::POOL_LOG);
    let brief = json!({"utc": "2026-12-14T18:32:51Z", "event": "brief", "tree": tree.display().to_string(),
        "detail": "main r521", "kind": "fix", "repair": "r521"});
    std::fs::write(&pool, format!("{brief}\n")).unwrap();
    assert!(live.heal(at, &clean, &release).is_empty());
    // closed by `make repair-moot`: freed
    let moot = json!({"utc": "2026-12-14T20:31:24Z", "event": "moot", "repair_of": "r521", "moot": "carried in substance"});
    std::fs::write(&pool, format!("{brief}\n{moot}\n")).unwrap();
    let freed = live.heal(at, &clean, &release);
    assert_eq!(freed.len(), 1);
    assert_eq!(freed[0]["holder"], "main r521");
    // still open, its run-list builder ended with its report written: freed as a task's is
    std::fs::write(&pool, format!("{brief}\n")).unwrap();
    let report = t.path().join("main-r521.md");
    let out = "/agents/run-main-r521.log";
    let dispatch = json!({"move": crate::dispatch::run::DISPATCHED, "task": "main r521 (repair r521)", "agent_log": out,
        "builder": tree.display().to_string(), "report": report.display().to_string()});
    crate::log::append(
        &common,
        "2026-12-14T18:32:45Z",
        crate::moves::MOVE,
        &dispatch,
    )
    .unwrap();
    let ended = json!({"move": crate::dispatch::run::ENDED, "task": "main r521 (repair r521)", "agent_log": out, "owes": true});
    crate::log::append(&common, "2026-12-14T18:34:08Z", crate::moves::MOVE, &ended).unwrap();
    std::fs::write(&report, "STATE: main r521 moot\n").unwrap();
    assert_eq!(live.heal(at, &clean, &release).len(), 1);
}

// An owed item that waits on a landing (`landed:<feature> T<n>`) is due once the lane has landed the task, so that an idle
// session is woken for it. Would catch a reader that asks the items' dates alone.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_owed_item_waiting_on_a_landing_is_due_once_its_task_landed() {
    let t = told::dir("lane-watchdog-landing");
    let common = t.path().join(".git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let write = |at: &std::path::Path, line: serde_json::Value| {
        std::fs::write(at, format!("{line}\n")).unwrap();
    };
    let row = json!({"note": "resume the close-out", "when": "landed:490 T54", "state": "open"});
    write(&common.join(karo_lane::owed_due::FILE), row);
    let live = Live {
        common: &common,
        events: t.path(),
        transcript: None,
    };
    assert!(live.due(1e9).is_empty());
    let done = json!({"event": "done", "handed_in": true, "detail": "490 T54", "commit": "dbb0911590", "utc": "2026-12-18T13:38:47Z"});
    write(&common.join(karo_text::names::POOL_LOG), done);
    let landed =
        json!({"event": "landed", "batch": "lane-584", "landed": ["dbb0911590"], "ejected": []});
    write(&lane.join(karo_text::names::LANE_LOG), landed);
    let want = "#1 resume the close-out (when: landed:490 T54) - landed on origin/main: 490 T54 (dbb0911590)";
    assert_eq!(live.due(1e9), vec![(1, want.to_owned())]);
}

// Would catch an item that waits on a condition said while an agent works on it, and one that an agent which hangs keeps unsaid for good.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_agent_keeps_a_condition_s_item_unsaid_three_hours_at_most() {
    let t = told::dir("lane-watchdog-taken");
    let common = t.path().join(".git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let landed = json!({"event": "landed", "batch": "lane-584", "utc": "2026-12-18T13:49:48Z", "landed": ["x"], "ejected": []});
    std::fs::write(lane.join(karo_text::names::LANE_LOG), format!("{landed}\n")).unwrap();
    let row = json!({"note": "read it", "when": "batch:lane-584", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{row}\n")).unwrap();
    let tr = t.path().join("s.jsonl");
    std::fs::write(&tr, "{\"toolUseResult\": {\"agentId\": \"b1\"}}\n").unwrap();
    let agents = t.path().join("s/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    let meta = agents.join("agent-b1.meta.json");
    std::fs::write(&meta, "{\"description\": \"#1: read the batch\"}").unwrap();
    std::fs::write(agents.join("agent-b1.jsonl"), "{}\n").unwrap();
    let live = Live {
        common: &common,
        events: t.path(),
        transcript: Some(&tr),
    };
    assert!(live.due(1e9).is_empty());
    let began = std::time::SystemTime::now() - karo_lane::quiet_job::KEEPS;
    let file = std::fs::File::options().append(true).open(&meta).unwrap();
    file.set_modified(began).unwrap();
    assert_eq!(live.due(1e9).len(), 1);
}

// 511 T21: the line's faults are asked by the stand-in too, a lane hold standing or not; a tree said as an orphan in the same check is
// not said again as one the line calls empty.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_line_s_faults_are_said_under_a_hold_and_an_orphan_s_tree_once() {
    let fault = |kind: &'static str, tree: &str| super::Finding {
        kind,
        line: format!("watchdog: {tree}"),
        evidence: json!({"tree": tree}),
    };
    let r = Readers {
        due: &Vec::new,
        free_pick: &|| None,
        dispatch: &|| None,
        open: &Vec::new,
        busy: &bool::default,
        orphans: &|| vec![held_b4()],
        state: &|_| None,
        still: &Vec::new,
        stalls: &Vec::new,
        idle: &|| None,
        stray: &Vec::new,
        hooks: &|| None,
        line: &|| {
            let empty = super::super::line::EMPTY;
            vec![
                fault(empty, "/w/b4"),
                fault(empty, "/w/b5"),
                fault("over-count", ""),
            ]
        },
        held: &|_| true,
    };
    let kinds = |f: &[super::Finding]| f.iter().map(|f| f.line.clone()).collect::<Vec<_>>();
    let all = kinds(&find(&r));
    assert_eq!(all[1..], ["watchdog: /w/b5", "watchdog: "]);
    assert_eq!(kinds(&super::standing(&r)).len(), 3);
}

#[test]
fn a_session_with_no_transcript_has_no_briefs() {
    assert!(super::briefs(None).is_empty());
    assert!(super::briefs(Some(std::path::Path::new("/none/such.jsonl"))).is_empty());
}
