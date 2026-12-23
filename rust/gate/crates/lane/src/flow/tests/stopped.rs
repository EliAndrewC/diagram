// A hand-briefed builder that stops at its context cap is followed by a fresh one in its tree, by the tooling: `make builder-next` names
// its task first, the runner's sweep briefs it before any new pick, and the status line names its empty tree meanwhile. Otherwise the tree
// stands with no builder until someone launches one by hand.

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::put;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};
use serde_json::json;

use super::World;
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
    let log = format!(".git/{}", l7r_base::names::POOL_LOG);
    put(&w.root, &log, &lines.map(|l| format!("{l}\n")).concat());
    let name = w.tree.file_name().unwrap().to_string_lossy().into_owned();
    let line = crate::segment::line(&w.common, &w.root);
    assert!(line.contains(&format!("(empty: {name})")), "{line}");
    let args = ["900".to_owned()];
    let next =
        || l7r_gate_task_brief::builder_queue::run("builder-next", &args, &w.root, "", 3).stdout;
    let first = format!("builder-next: FIRST, ahead of any new pick - 900 T01 holds {name} with no builder in it (its builder ended 2026-12-22T03:18:00Z): brief it again there (resume 1 of 2)\n  make builder-brief T=T01 F=900 KIND=fix\n");
    assert!(next().starts_with(&first), "{}", next());
    // the runner's sweep: its brief again, its builder started in the tree it holds, the hold's one brief before counted
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    let tree = w.tree.display();
    let script = format!("#!/bin/sh\necho 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}'\n");
    l7r_gate_core::write_executable(&shell, &script);
    // it works until told to end: one ending by itself would free a place for the next listed task at a moment of its own
    let end = w.root.join("end");
    let (dir, at) = (w.root.display(), end.display());
    let works =
        format!("#!/bin/sh\ncat\nwhile [ -d '{dir}' ] && [ ! -e '{at}' ]; do sleep 0.02; done\n");
    l7r_gate_core::write_executable(&claude, &works);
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
    // the session's to hand out: the runner briefs nothing
    set(&w.coordinator, RUN_DISPATCH, "session", by).unwrap();
    assert!(sent().is_empty());
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T02".to_owned(), None)];
    l7r_lane::pool_hold::run::set(&w.common, &listed, ("the flow", since), (false, 2, 10)).unwrap();
    // the pool paused: nothing briefed, nothing named
    l7r_lane::pool_hold::pause(&w.common, "the GM's pause", now).unwrap();
    assert!(sent().is_empty());
    assert!(!next().contains("FIRST"));
    l7r_lane::pool_hold::resume(&w.common).unwrap();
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
