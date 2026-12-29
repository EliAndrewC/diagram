// A run-list builder that built its task and waits on others is not followed by another at once: the task is held off in its tree, its end
// wakes no one, and once the last of the others is on `develop`, not when it is handed in to `staging`, a fresh builder goes on there. Otherwise each builder sent
// meanwhile waits in a builder's place (S1518, 2026-12-25), or the work stands in its tree for good. The wait names its task by the number
// alone, of the same feature, as 532 T44's did (2026-12-29). Its report says `not handed in:`, as S2839's did that day, which
// was read as a hand-in and set no hold.

use karo_gate_core::ci::fixtures::put;
use karo_lane::tiers::{set, By, RUN_DISPATCH};
use karo_records::features::task_view;
use karo_text::builder_pool;
use serde_json::json;

use super::World;
use crate::dispatch::builder::{FIELD, SHELL};
use crate::dispatch::run::{early, ends, handouts, DISPATCHED, ENDED};
use crate::dispatch::PROGRAM;
use crate::{log, moves};

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_built_task_that_waits_is_held_in_its_tree_and_briefed_again_once_the_others_land() {
    let w = World::new("flow-built-waits");
    let since = "2026-12-22T01:00:00Z";
    let by = By {
        why: "the flow of S1610",
        who: "test",
        utc: since,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.since = since.to_owned();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let brief =
        json!({"utc": since, "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "fix"});
    let pool = format!(".git/{}", karo_text::names::POOL_LOG);
    put(&w.root, &pool, &format!("{brief}\n"));
    let report = w.common.join("karo-reports/900-T01.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(&report, "STATE: 900 T01, built but not handed in: T02 was reverted; NOT met: the old files still stand, until T02 lands; nothing staged or committed\nFOR THE SESSION: nothing owed\n").unwrap();
    let listed = [("900 T01".to_owned(), None)];
    karo_lane::pool_hold::run::set(&w.common, &listed, ("the flow", since), (false, 2, 10))
        .unwrap();
    let mv = json!({"move": DISPATCHED, "task": "900 T01", "run": since, "pid": 4242, "agent_log": "/a/1.log", FIELD: w.tree, "marker": "run-900-T01", "report": report, "cmd": "make builder-brief T=T01 F=900 KIND=fix"});
    log::append(&w.common, "2026-12-22T01:00:02Z", moves::MOVE, &mv).unwrap();
    let launched = karo_lane_facts::launched::path(&w.common);
    std::fs::create_dir_all(launched.parent().unwrap()).unwrap();
    let start = json!({"utc": "2026-12-22T01:00:02Z", "tree": w.tree, "agent_log": "/a/1.log"});
    std::fs::write(launched, format!("{start}\n")).unwrap();
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    let tree = w.tree.display();
    let script = format!("#!/bin/sh\necho 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}'\n");
    karo_gate_core::write_executable(&shell, &script);
    karo_gate_core::write_executable(&claude, "#!/bin/sh\ncat\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let sent = || {
        let now = karo_gate_core::record::repo::utc_now();
        let mut made = ends(&w.common, &env, &now, std::path::Path::new("/no-proc"));
        made.extend(handouts(&w.common, &env, &now));
        made.retain(|l| l["move"] == DISPATCHED);
        made
    };
    // a runner cut off once the hold was written and before the end was: the next one's sweep reads the end again
    let text = std::fs::read_to_string(&report).unwrap();
    assert!(early::held(&w.common, "900 T01", Some(&text)));
    assert_eq!(sent(), Vec::<serde_json::Value>::new());
    let ended = || {
        log::read(&w.common)
            .iter()
            .filter(|l| l["move"] == ENDED)
            .count()
    };
    assert_eq!(ended(), 1);
    assert!(!karo_lane::lane_wake::owes(&w.common));
    // read once, and still held a sweep later
    assert_eq!(sent(), Vec::<serde_json::Value>::new());
    assert_eq!(ended(), 1);
    w.file_tasks(&|tree| {
        let d = tree.join(super::SPEC);
        let files = task_view::of_dir(&d);
        task_view::close(&d, task_view::holding(&files, "T02").unwrap(), &[]).unwrap();
    });
    // handed in, its box ticked on `staging` alone: held still, till promotion takes it to `develop`
    assert_eq!(sent(), Vec::<serde_json::Value>::new());
    karo_gate_core::ci::fixtures::git(
        &w.root,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let made = sent();
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["task"], "900 T01");
    assert_eq!(made[0][FIELD], json!(w.tree));
}
