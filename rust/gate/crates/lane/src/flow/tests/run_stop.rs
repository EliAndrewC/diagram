// 494 T49: a run-list builder the session stops (`make run-stop`) goes from its launch to its process ended, its task held, its clean
// tree's release asked, and its end read by the next sweep as the session's stop: no one woken, no resume, no restart review.

use std::path::Path;

use l7r_gate_core::record::repo::utc_now;
use l7r_lane::lane_wake::launched;
use l7r_lane::pool_hold;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};
use serde_json::Value;

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::{next, sweep, DISPATCHED, ENDED};
use crate::dispatch::PROGRAM;
use crate::log;

#[test]
fn a_run_list_builder_is_stopped_held_and_never_briefed_again() {
    let w = World::new("flow-run-stop");
    let now = utc_now();
    let by = By {
        why: "the flow of 494 T49",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T01".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the flow", &now), (false, 2, 10)).unwrap();
    let stub = w.root.join("claude-stand-in");
    l7r_gate_core::write_executable(&stub, "#!/bin/sh\nexec sleep 30\n");
    // a shell that answers the release itself and keeps its command
    let (shell, ran) = (w.root.join("shell"), w.root.join("ran"));
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in make\\ builder-tree-release*) echo \"$2\" >> '{}'; exit 0;; esac\nexec sh -c \"$2\"\n",
        ran.display()
    );
    l7r_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        "T" => Some("T01".to_owned()),
        "F" => Some("900".to_owned()),
        "REASON" => Some("the GM set it aside".to_owned()),
        _ => None,
    };
    let cmd = format!("printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={}\\nREPORT to <git common dir>/l7r-reports/900-T01.md\\n'", w.tree.display());
    let made = next(&w.common, &env, &now, Some(("900 T01".to_owned(), cmd)));
    let pid = u32::try_from(made.last().unwrap()["pid"].as_u64().unwrap()).unwrap();
    let args = ["run-stop".to_owned()];
    let r = crate::lane::cli(&args, &w.coordinator, Path::new("/no/exe"), &env);
    let live = launched::working(&launched::path(&w.common), Path::new("/proc"), &w.tree);
    // the test's own started builder's group (fix.md, 468 T190), whatever the asserts say
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(pid),
        l7r_base::signal::SIGKILL,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(live.is_none(), "{live:?}");
    assert_eq!(
        std::fs::read_to_string(&ran).unwrap(),
        "make builder-tree-release T=T01 F=900\n"
    );
    // the tree still its task's here (the stand-in freed nothing): the stop and the hold alone keep it from a resume
    let _ = sweep(&w.common, &env, &utc_now(), Path::new("/proc"));
    let moved = |m: &str| -> Vec<Value> {
        let lines = log::read(&w.common).to_vec();
        lines.into_iter().filter(|l| l["move"] == m).collect()
    };
    assert_eq!(moved(DISPATCHED).len(), 1);
    assert!(moved("restart-review").is_empty());
    assert_eq!(moved(ENDED)[0]["stopped"], "the GM set it aside");
    let woke = l7r_lane::lane_wake::take_unread_split(&w.common);
    assert!(woke.iter().all(|(_, info)| *info), "{woke:?}");
    assert_eq!(pool_hold::read(&w.common)[0].name, "900 T01");
}
