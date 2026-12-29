// A hand-briefed builder that stops at its context cap is followed by a fresh one in its tree, by the tooling: `make builder-next` names
// its task first, the runner's sweep briefs it before any new pick, and the status line names its empty tree meanwhile. Otherwise the tree
// stands with no builder until someone launches one by hand.

use karo_gate_core::ci::fixtures::put;
use karo_lane::tiers::{set, By, BUILDER_COUNT, LANE_DISPATCH, RUN_DISPATCH};
use karo_text::builder_pool;
use serde_json::json;

use super::repair::{ejected, hand_in_as, held_as};
use super::{ask, handed, World, FEATURE, STAGING};
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::{handouts, in_flight, stopped::BEFORE, DISPATCHED};
use crate::dispatch::PROGRAM;

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_stopped_builder_s_task_is_named_first_and_briefed_again_in_its_tree() {
    let w = World::new("flow-stopped");
    let (since, now) = ("2026-12-22T01:00:00Z", "2026-12-22T03:58:00Z");
    let by = By {
        why: "the flow of 501 T68",
        who: "test",
        utc: now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.since = since.to_owned();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let gone = w.root.join("gone.jsonl");
    let lines = [
        json!({"utc": since, "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "fix", "hand": true}),
        json!({"utc": "2026-12-22T03:18:00Z", "event": "builder-ended", "tree": w.tree, "started": "2026-12-22T01:00:30Z", "transcript": gone}),
    ];
    let log = format!(".git/{}", karo_text::names::POOL_LOG);
    put(&w.root, &log, &lines.map(|l| format!("{l}\n")).concat());
    let name = w.tree.file_name().unwrap().to_string_lossy().into_owned();
    let line = ask(&["segment"], &w.root).stdout;
    let said = format!("(no builder: 900 T01 in {name} (its builder ended with no report))");
    assert!(line.contains(&said), "{line}");
    let args = ["900".to_owned()];
    let next =
        || karo_gate_task_brief::builder_queue::run("builder-next", &args, &w.root, 3).stdout;
    let first = format!("builder-next: FIRST, ahead of any new pick - 900 T01 holds {name} with no builder in it (its builder ended 2026-12-22T03:18:00Z): brief it again there (resume 1 of 2)\n  make builder-brief T=T01 F=900 KIND=fix\n");
    assert!(next().starts_with(&first), "{}", next());
    // the runner's sweep: its brief again, its builder started in the tree it holds, the hold's one brief before counted
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    let tree = w.tree.display();
    let script = format!("#!/bin/sh\necho 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}'\n");
    karo_gate_core::write_executable(&shell, &script);
    // it works until told to end: one ending by itself would free a place for the next listed task at a moment of its own
    let end = w.root.join("end");
    let (dir, at) = (w.root.display(), end.display());
    let works =
        format!("#!/bin/sh\ncat\nwhile [ -d '{dir}' ] && [ ! -e '{at}' ]; do sleep 0.02; done\n");
    karo_gate_core::write_executable(&claude, &works);
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let sent = || {
        let made = handouts(&w.common, &env, now);
        let all = made.into_iter().filter(|l| l["move"] == DISPATCHED);
        all.collect::<Vec<_>>()
    };
    // one builder's place, which T01 holds
    set(&w.coordinator, BUILDER_COUNT, "1", by).unwrap();
    // the session's to hand out: the runner briefs nothing
    set(&w.coordinator, RUN_DISPATCH, "session", by).unwrap();
    assert!(sent().is_empty());
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T02".to_owned(), None)];
    karo_lane::pool_hold::run::set(&w.common, &listed, ("the flow", since), (false, 2, 10))
        .unwrap();
    // the pool paused: nothing briefed, nothing named
    karo_lane::pool_hold::pause(&w.common, "the GM's pause", now).unwrap();
    assert!(sent().is_empty());
    assert!(!next().contains("FIRST"));
    karo_lane::pool_hold::resume(&w.common).unwrap();
    let made = sent();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["task"], "900 T01");
    assert_eq!(made[0]["cmd"], "make builder-brief T=T01 F=900 KIND=fix");
    assert_eq!(made[0]["builder"], json!(w.tree));
    assert_eq!(made[0][BEFORE], 1);
    // at work: not briefed twice, and its place not free
    assert!(sent().is_empty());
    // ended, its end not read yet: still not briefed twice, its place the next listed task's
    std::fs::write(&end, "").unwrap();
    let gone = || {
        (0..750).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            !in_flight(&w.common, std::path::Path::new("/proc"))
        })
    };
    assert!(gone());
    let made = sent();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["task"], "900 T02");
    assert!(gone());
}

// Catches a repair left with no builder because the runner that briefed it was killed before the builder's start (r690, 2026-12-22, 56
// minutes): the brief took its tree and no line of the lane's log names it, so the queue read it as in flight.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_whose_runner_died_before_its_builder_s_start_is_started_again() {
    let w = World::new("flow-stopped-repair");
    let briefed = "2026-12-22T00:46:42Z";
    let by = By {
        why: "the flow of 501 T71",
        who: "test",
        utc: briefed,
    };
    set(&w.coordinator, LANE_DISPATCH, "runner", by).unwrap();
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let entry = crate::repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "main-abc".to_owned(),
        why: "main".to_owned(),
        units: vec!["rust-changed".to_owned()],
        attempt: String::new(),
    };
    let repair = crate::repairs::file_with(&w.common, briefed, &entry, &[]).unwrap();
    let b9 = w.root.parent().unwrap().join("b9");
    std::fs::create_dir_all(&b9).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(builder_pool::Tree {
        tree: b9.clone(),
        feature: "main".to_owned(),
        tasks: vec![repair.clone()],
        since: "2026-12-22T00:46:40Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let brief = json!({"utc": briefed, "event": "brief", "tree": b9, "detail": format!("main {repair}"), "kind": "fix", "repair": repair, "outside": true, "runner": true});
    let log = format!(".git/{}", karo_text::names::POOL_LOG);
    put(&w.root, &log, &format!("{brief}\n"));
    // the killed runner's turn on the repair: its mark left, its lock gone with it
    let turn = karo_lane::lane_wake::briefing::path(&w.common, &repair);
    std::fs::create_dir_all(turn.parent().unwrap()).unwrap();
    std::fs::write(&turn, karo_lane::lane_wake::briefing::MARK).unwrap();
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    let block = format!(
        "BUILDER-BRIEF main {repair} KIND=fix JOBS=1 TREE={}",
        b9.display()
    );
    karo_gate_core::write_executable(&shell, &format!("#!/bin/sh\necho '{block}'\n"));
    karo_gate_core::write_executable(&claude, "#!/bin/sh\ncat\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let sent = |now: &str| {
        let mut made = handouts(&w.common, &env, now);
        made.retain(|l| l["move"] == DISPATCHED && l["builder"] == json!(b9));
        made
    };
    // while that runner lives its builder may still be starting; once it is gone the next sweep starts one, with no grace waited out
    let holds = std::fs::File::open(&turn).unwrap();
    assert!(karo_os::tool::flock(&holds, "-n"));
    assert!(sent("2026-12-22T00:46:50Z").is_empty());
    assert!(karo_os::tool::flock(&holds, "-u"));
    let made = sent("2026-12-22T00:46:50Z");
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["task"], format!("main {repair} (repair {repair})"));
    assert_eq!(made[0][BEFORE], 1);
    let done = (0..750).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        !in_flight(&w.common, std::path::Path::new("/proc"))
    });
    assert!(done);
}

// Catches a tree its killed runner's brief took left empty through a whole sweep of the next runner (528 T69 in light8, 2026-12-25, 14
// minutes): the brief runs on past `make lane-stop NOW=1` and writes its line only once the next runner's sweep has begun.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_brief_that_outlived_its_runner_gets_its_builder_in_the_next_runner_s_first_sweep() {
    let w = World::new("flow-cut-off");
    let (since, now) = ("2026-12-25T07:59:43Z", "2026-12-25T07:59:49Z");
    let by = By {
        why: "the flow of S16",
        who: "test",
        utc: since,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    set(&w.coordinator, BUILDER_COUNT, "2", by).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.since = since.to_owned();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let listed = [("900 T02".to_owned(), None)];
    karo_lane::pool_hold::run::set(&w.common, &listed, ("the flow", since), (false, 2, 10))
        .unwrap();
    // no process has the killed runner's pid
    let lock = karo_gate_task_base::run_held::briefing_path(&w.common, "900", "T01");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let left = format!("999999999 {}", karo_gate_task_base::run_held::BRIEFS);
    std::fs::write(&lock, left).unwrap();
    // T01's brief ends while T02's is made
    let line =
        json!({"utc": since, "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "fix"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let other = w.root.parent().unwrap().join("b9");
    std::fs::create_dir_all(&other).unwrap();
    let block = |t: &str, tree: &std::path::Path| {
        format!(
            "BUILDER-BRIEF 900 {t} KIND=fix JOBS=1 TREE={}",
            tree.display()
        )
    };
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in\n*T=T02*) echo '{line}' >> '{}'; echo '{}';;\n*) echo '{}';;\nesac\n",
        log.display(),
        block("T02", &other),
        block("T01", &w.tree)
    );
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    karo_gate_core::write_executable(&shell, &script);
    karo_gate_core::write_executable(&claude, "#!/bin/sh\ncat\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let mut made = handouts(&w.common, &env, now);
    made.retain(|l| l["move"] == DISPATCHED);
    let of = |k: &str| made.iter().map(|l| l[k].clone()).collect::<Vec<_>>();
    assert_eq!(of("task"), ["900 T02", "900 T01"]);
    assert_eq!(of("builder"), [json!(other), json!(w.tree)]);
    assert_eq!(made[1][BEFORE], 1);
    let done = (0..750).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        !in_flight(&w.common, std::path::Path::new("/proc"))
    });
    assert!(done);
}

// T01'S HAND-BRIEFED BUILDER DIED WITH NO REPORT (S1947, 2026-12-26): the sweep offers its task, the brief it runs is made in the tree that
// builder left, and the next builder's hand-in ticks T01. Nobody frees the tree or writes a report for the dead one.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_whose_hand_briefed_builder_died_is_briefed_again_in_its_tree_and_handed_in() {
    let w = World::new("flow-hand-died");
    let since = "2026-12-16T16:28:30Z";
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        since.clone_into(&mut t.since);
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let brief = json!({"utc": since, "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "fix", "hand": true});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let before = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{before}{brief}\n")).unwrap();
    let mut env = karo_gate_task_tree::world::staged(w.root.parent().unwrap());
    "2026-12-16T16:40:00Z".clone_into(&mut env.now);
    let at = karo_os::iso::parse(&env.now).unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(at);
    let found = karo_queue::handout::idle::stopped::stopped(&w.common, &env.proc, at);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].command(),
        "make builder-brief T=T01 F=900 KIND=fix"
    );
    // the brief as the runner makes it: a process under the one that holds the task's lock
    let me = std::process::id();
    let stat = format!("{me} (karo-gate) S 4343 1\n");
    put(&env.proc, &format!("{me}/stat"), &stat);
    let turn = karo_gate_task_base::run_held::briefing(&w.common, "900 T01", 4343);
    let ask = ["T01", FEATURE, "fix"].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    drop(turn);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
}

// T01'S REPAIR WHOSE BUILDER, STARTED BY THE RUNNER THAT FILED IT, DIED AT ONCE (r741, 2026-12-27): its tree is offered again, the brief offered
// is made there with no escape, and that builder's hand-in ticks T01. Nobody frees the tree.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_whose_builder_died_at_once_is_briefed_again_in_its_tree_and_handed_in() {
    let w = World::new("flow-died");
    let repair = ejected(&w);
    held_as(&w, (FEATURE, "T01"), Some(&repair));
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        "2026-12-16T16:28:30Z".clone_into(&mut t.since);
    }
    builder_pool::write(&w.common, &trees).unwrap();
    // the brief was the runner's own
    let log = w.common.join(karo_text::names::POOL_LOG);
    let (named, own) = (
        format!("\"repair\":\"{repair}\""),
        format!("\"repair\":\"{repair}\",\"runner\":true"),
    );
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, text.replace(&named, &own)).unwrap();
    let mut env = karo_gate_task_tree::world::staged(w.root.parent().unwrap());
    "2026-12-16T16:40:00Z".clone_into(&mut env.now);
    let at = karo_os::iso::parse(&env.now).unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(at);
    let found = karo_queue::handout::idle::stopped::stopped(&w.common, &env.proc, at);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].command(),
        format!("make builder-brief T=T01 F={FEATURE} KIND=fix REPAIR={repair}")
    );
    let ask = ["T01", FEATURE, "fix", "", "", "", "", "", &repair].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
}

// T01'S HAND-IN WAS REFUSED AND THE SESSION ANSWERED (S1930; S1911 on 2026-12-26): the refusal is the session's, so nothing is offered until
// its answer stands in a handoff of the task; then the sweep offers it, the brief is made in the held tree, and the next hand-in ticks T01.
// Asserts POOL_TREES_KEPT_BUSY.answered_taken_up.
#[test]
fn a_task_whose_refused_hand_in_was_answered_is_briefed_again_in_its_tree_and_handed_in() {
    let w = World::new("flow-answered");
    let since = "2026-12-16T16:28:30Z";
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        since.clone_into(&mut t.since);
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let gone = w.root.join("gone.jsonl");
    let brief = json!({"utc": since, "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "fix", "hand": true});
    let end = json!({"utc": "2026-12-16T16:32:00Z", "event": "builder-ended", "tree": w.tree, "started": "2026-12-16T16:28:40Z", "transcript": gone});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let before = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{before}{brief}\n{end}\n")).unwrap();
    let time = |utc: &str| {
        let at = karo_os::iso::parse(utc).unwrap();
        std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(at)
    };
    let write = |rel: &str, text: &str, utc: &str| {
        put(&w.common, rel, text);
        let f = std::fs::File::options()
            .write(true)
            .open(w.common.join(rel));
        f.unwrap().set_modified(time(utc)).unwrap();
    };
    let state =
        "STATE: 900 T01; NOT met: the hand-in is refused\nFOR THE SESSION: clear the ref?\n";
    write("karo-reports/900-T01.md", state, "2026-12-16T16:31:00Z");
    let mut env = karo_gate_task_tree::world::staged(w.root.parent().unwrap());
    "2026-12-16T16:40:00Z".clone_into(&mut env.now);
    let at = time(&env.now);
    let offered = || karo_queue::handout::idle::stopped::stopped(&w.common, &env.proc, at);
    assert!(offered().is_empty());
    let notes = "karo-handoffs/900-T01-notes.md";
    write(notes, "it is cleared: hand in", "2026-12-16T16:34:00Z");
    let found = offered();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].command(),
        "make builder-brief T=T01 F=900 KIND=fix"
    );
    let ask = ["T01", FEATURE, "fix"].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
}
