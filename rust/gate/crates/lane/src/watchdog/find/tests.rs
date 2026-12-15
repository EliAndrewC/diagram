//! What the watchdog looks for (477 T398): each condition its reader names, open owed items only with nothing running, and the live
//! readers over a clone's files.

use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::{find, last_write, transcript, Live, Readers};

#[test]
fn each_condition_that_holds_is_a_finding_and_open_items_count_only_with_nothing_running() {
    let busy = std::cell::Cell::new(false);
    let r = Readers {
        due: &|| vec![(3, "#3 brief T5 (when: 2026-12-12)".to_owned())],
        free_pick: &|| vec!["477 T5".to_owned(), "477 T6".to_owned()],
        dispatch: &|| Some(("review lane-9".to_owned(), "/b/9.md".to_owned())),
        stall: &|| Some("main has not moved for 2 h".to_owned()),
        open: &|| vec![3, 4],
        busy: &|| busy.get(),
        orphans: &|| vec![held_b4()],
        lane: &|| {
            vec![
                "lane: batch lane-9 landed".to_owned(),
                "lane: repair r5 filed".to_owned(),
            ]
        },
    };
    let all = find(&r);
    let kinds: Vec<&str> = all.iter().map(|f| f.kind).collect();
    assert_eq!(
        kinds,
        [
            "owed-due",
            "pick",
            "dispatch",
            "lane-owed",
            "stall",
            "orphan",
            "unwoken"
        ]
    );
    assert!(all[1].line.contains("offers 477 T5"), "{}", all[1].line);
    assert_eq!(all[1].evidence, json!({"picks": ["477 T5", "477 T6"]}));
    assert_eq!(all[2].evidence, json!({"bundle": "/b/9.md"}));
    // 477 T494: the lane's owed lines past the mark, one finding, a line each
    assert_eq!(
        all[3].line,
        "lane: batch lane-9 landed\nlane: repair r5 filed"
    );
    assert_eq!(all[3].evidence, json!({"lines": 2}));
    assert!(all[6].line.contains("#3, #4"), "{}", all[6].line);
    let (gone, b4) = (
        &all[5].line,
        "/w/b4 (held by 477 T440 since 2026-12-13T13:57:00Z)",
    );
    assert!(gone.contains(b4), "{gone}");
    assert_eq!(
        all[5].evidence,
        json!({"trees": [{"tree": "/w/b4", "since": "2026-12-13T13:57:00Z", "holder": "477 T440"}]})
    );
    busy.set(true);
    assert_eq!(find(&r).len(), 6);
    let none = Readers {
        due: &Vec::new,
        free_pick: &Vec::new,
        dispatch: &|| None,
        stall: &|| None,
        open: &Vec::new,
        busy: &bool::default,
        orphans: &Vec::new,
        lane: &Vec::new,
    };
    assert!(find(&none).is_empty());
}

#[test]
fn the_session_s_transcript_is_found_by_its_id_and_its_last_write_is_its_activity() {
    let t = TempDir::new("lane-watchdog-transcript");
    let home = t.path().display().to_string();
    let dir = t.path().join(".claude/projects/-diagram");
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

/// The live readers over a clone: the dispatch owed until an event log or the transcript holds it, no stall while a runner lives,
/// and busy with a builder's tree held or an agent of the session running.
#[test]
fn the_live_readers_read_the_clone_s_files() {
    let t = TempDir::new("lane-watchdog-live");
    let common = t.path().join("repo/.git");
    let lane = l7r_shared::lane_wake::dir(&common);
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
    assert_eq!(live.stall(1e10), None);
    assert!(!live.busy());
    // a review owed on the lane's open batch
    let bundle = "/c/.git/l7r-lane/reviews/9.md";
    let batch = json!({"event": "batch", "batch": "lane-9", "changes": ["abc"]});
    let owed = json!({"event": "owed", "batch": "lane-9", "line": "review it", "review": bundle, "utc": "2026-12-12T00:00:00Z"});
    std::fs::write(
        lane.join(l7r_shared::lane_wake::FILE),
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
    // a runner alive: no stall said
    let lock = lane.join(l7r_shared::lane_wake::RUNNER_LOCK);
    let _held = l7r_shared::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(live.stall(1e10), None);
    // a builder's tree held
    let held = l7r_shared::builder_pool::Tree {
        tree: t.path().join("b1"),
        feature: "477-x".to_owned(),
        tasks: vec!["T5".to_owned()],
        since: "2026-12-12T00:00:00Z".to_owned(),
    };
    l7r_shared::builder_pool::write(&common, &[held]).unwrap();
    assert!(live.busy());
}

/// The stall reader with no runner alive: `origin/main` unmoved past the heartbeat's ceiling while `develop` stands ahead of it is
/// the heartbeat's own stall line.
#[test]
fn a_main_unmoved_with_develop_ahead_and_no_runner_is_a_stall() {
    let t = TempDir::new("lane-watchdog-stall");
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(t.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", &main]);
    git(&["commit", "-q", "--allow-empty", "-m", "ahead"]);
    let tip = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/develop", &tip]);
    let common = t.path().join(".git");
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: None,
    };
    let said = live.stall(1e12).unwrap();
    assert!(said.contains("has not moved"), "{said}");
    assert!(said.contains("develop 1 commit(s) ahead"), "{said}");
}

/// r497's tree b4, held by 477 T440 since 13:57Z.
fn held_b4() -> l7r_shared::builder_pool::Tree {
    l7r_shared::builder_pool::Tree {
        tree: std::path::PathBuf::from("/w/b4"),
        feature: "477".to_owned(),
        tasks: vec!["T440".to_owned()],
        since: "2026-12-13T13:57:00Z".to_owned(),
    }
}

/// The live orphan reader (477 T487): none with no transcript; a held tree past the ceiling with nothing in it and no running brief
/// naming it is one, until a running agent's brief names it or a wake line has said it.
#[test]
fn the_live_orphan_reader_reads_the_pool_the_proc_and_the_session_s_briefs() {
    let t = TempDir::new("lane-watchdog-orphans");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(l7r_shared::lane_wake::dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = l7r_shared::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    l7r_shared::builder_pool::write(&common, &[held]).unwrap();
    let events = t.path().join("events");
    let none = Live {
        common: &common,
        events: &events,
        transcript: None,
    };
    let late = l7r_shared::iso::parse("2026-12-13T14:40:00Z").unwrap();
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
    // said once: a wake line naming the hold
    let wake = json!({"event": "wake", "found": [{"kind": "orphan", "evidence": {"trees": [
        {"tree": tree.display().to_string(), "since": "2026-12-13T13:57:00Z"}
    ]}}]});
    std::fs::write(
        l7r_shared::lane_wake::dir(&common).join(super::super::LOG),
        format!("{wake}\n"),
    )
    .unwrap();
    assert!(live.orphans(late, 600.0, &proc).is_empty());
}

/// 477 T547: a held tree whose run-list builder ended in it since its hold, owing the session, is no orphan finding - its end's
/// `owed` line named the tree and woke the session already (477 T531's b1: the end at 18:59:41Z, the orphan wake at 19:01:17Z).
#[test]
fn a_tree_whose_run_builder_ended_owing_since_its_hold_is_said_by_its_end_not_again() {
    let t = TempDir::new("lane-watchdog-orphan-ended");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(l7r_shared::lane_wake::dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = l7r_shared::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    l7r_shared::builder_pool::write(&common, &[held]).unwrap();
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: Some(&file),
    };
    let late = l7r_shared::iso::parse("2026-12-13T14:40:00Z").unwrap();
    let log = |at: &str, mv: serde_json::Value| {
        crate::log::append(&common, at, crate::moves::MOVE, &mv).unwrap();
    };
    let out = "/agents/run-477-T440.log";
    let dispatch = json!({"move": crate::dispatch::run::DISPATCHED, "task": "477 T440", "agent_log": out,
        "builder": tree.display().to_string(), "report": t.path().join("477-T440.md").display().to_string()});
    log("2026-12-13T13:56:58Z", dispatch);
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
    log(
        "2026-12-13T14:20:00Z",
        json!({"move": crate::dispatch::run::ENDED, "task": "477 T440", "agent_log": out, "owes": true}),
    );
    assert!(live.orphans(late, 600.0, &proc).is_empty());
}

/// 477 T547: the live mend frees a gone tree whose run-list builder ended in it with its report written and nothing left in it -
/// said hold or not - by the release it is handed, one line each; a tree still carrying work is left; a release that failed leaves
/// the tree an orphan finding.
#[test]
fn the_live_mend_frees_a_clean_tree_its_run_builder_ended_in() {
    let t = TempDir::new("lane-watchdog-heal-live");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(l7r_shared::lane_wake::dir(&common)).unwrap();
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let tree = t.path().join("b4");
    let held = l7r_shared::builder_pool::Tree {
        tree: tree.clone(),
        ..held_b4()
    };
    l7r_shared::builder_pool::write(&common, &[held]).unwrap();
    let file = t.path().join("s.jsonl");
    std::fs::write(&file, "").unwrap();
    let events = t.path().join("events");
    let live = Live {
        common: &common,
        events: &events,
        transcript: Some(&file),
    };
    let late = l7r_shared::iso::parse("2026-12-13T14:40:00Z").unwrap();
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
    let release = |_: &std::path::Path, t: &l7r_shared::builder_pool::Tree| {
        freed.borrow_mut().push(t.holder());
        l7r_gate_core::Reply {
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
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(&tree)
        .status()
        .unwrap();
    assert!(init.success());
    assert_eq!(live.orphans(late, 600.0, &proc).len(), 1);
}
