// 489 T98: a run-list task stopped past the runner's own restarts goes from its review to the session's word and back to work - its
// reviewer asked, its STOP waking the session, the override recorded by the command that line names, and the task briefed again in
// the tree it held all along.

use std::path::Path;

use l7r_shared::tiers::{set, By, RUN_DISPATCH};
use serde_json::{json, Value};

use super::World;
use crate::dispatch::run::{sweep, DISPATCHED, ENDED, RESUMES};
use crate::{log, moves};

const RUN: &str = "2026-12-18T08:00:00Z";

#[test]
fn a_task_stopped_past_its_restarts_is_reviewed_overruled_and_briefed_again_in_its_tree() {
    let w = World::new("flow-restart");
    let by = By {
        why: "the flow of 489 T98",
        who: "test",
        utc: RUN,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T01".to_owned(), None)];
    l7r_shared::pool_hold::run::set(&w.common, &listed, ("the flow", RUN), (false, 2, 10)).unwrap();
    let tree = w.tree.to_string_lossy();
    let cmd = format!("printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}\\nREPORT to <git common dir>/l7r-reports/900-T01.md\\n'");
    for n in 0..=RESUMES {
        let out = format!("/l/{n}.log");
        let sent = json!({"move": DISPATCHED, "task": "900 T01", "run": RUN, "pid": 4242, "agent_log": out, "builder": tree, "marker": "run-900-T01", "report": "", "cmd": cmd});
        log::append(&w.common, RUN, moves::MOVE, &sent).unwrap();
        if n < RESUMES {
            let end = json!({"move": ENDED, "task": "900 T01", "agent_log": out, "owes": true});
            log::append(&w.common, RUN, moves::MOVE, &end).unwrap();
        }
    }
    let stub = w.root.join("claude-stand-in");
    let script = "#!/bin/sh\ncase \"$*\" in *'--agent restart-review'*) echo 'VERDICT: STOP'; echo 'WHY: nothing moved.';; *) cat;; esac\n";
    l7r_gate_core::write_executable(&stub, script);
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == crate::dispatch::PROGRAM).then(|| program.clone());
    let step = |now: &str| sweep(&w.common, &env, now, Path::new("/no/proc"));
    let moved = |m: &str| -> Vec<Value> {
        let lines = log::read(&w.common).to_vec();
        lines.into_iter().filter(|l| l["move"] == m).collect()
    };
    // the third stop asks a review and restarts nothing
    let _ = step("2026-12-18T09:00:00Z");
    let asked = moved("restart-review");
    assert_eq!((asked.len(), moved(DISPATCHED).len()), (1, RESUMES + 1));
    let out = asked[0]["agent_log"].as_str().unwrap().to_owned();
    let replied = || std::fs::read_to_string(&out).is_ok_and(|t| t.contains("WHY:"));
    assert!((0..750).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        replied()
    }));
    // its STOP wakes the session, the tree held
    let _ = step("2026-12-18T09:05:00Z");
    let woke = l7r_shared::lane_wake::take_unread(&w.common);
    let command = "make restart-override T=T01 F=900";
    assert!(woke.iter().any(|l| l.contains(command)), "{woke:?}");
    assert_eq!(moved(DISPATCHED).len(), RESUMES + 1);
    // the command that line names, its reason recorded; the next sweep briefs the task again where it stood
    let said = |k: &str| match k {
        "T" => Some("T01".to_owned()),
        "F" => Some("900".to_owned()),
        "REASON" => Some("the outage stopped it".to_owned()),
        _ => None,
    };
    let args = ["restart-override".to_owned()];
    let r = crate::lane::cli(&args, &w.coordinator, Path::new("/no/exe"), &said);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let args = ["restart-reviews".to_owned()];
    let r = crate::lane::cli(&args, &w.coordinator, Path::new("/no/exe"), &said);
    assert!(
        r.stdout.contains("1 STOP") && r.stdout.contains("1 overridden"),
        "{}",
        r.stdout
    );
    let _ = step("2026-12-18T09:10:00Z");
    let sent = moved(DISPATCHED);
    assert_eq!(sent.len(), RESUMES + 2);
    assert_eq!(sent[RESUMES + 1]["builder"], tree.as_ref());
}
