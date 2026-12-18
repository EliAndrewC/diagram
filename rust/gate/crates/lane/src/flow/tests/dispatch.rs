// 489 T60: an ejected task's repair is dispatched by one path - the correctness tier, which filed it, starts its builder in the
// pool tree its brief takes, and the run list's sweep, its pick read before that, starts no second one and frees no tree: the
// tree stays held by the builder at work in it. On 2026-12-18 r621's two dispatches met in b2 and the second freed it.

use l7r_shared::builder_pool;
use l7r_shared::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::{World, FEATURE};
use crate::dispatch::builder::{tier, SHELL};
use crate::dispatch::run::dispatch_all;
use crate::dispatch::PROGRAM;

#[test]
fn an_ejected_task_s_repair_is_started_once_and_its_tree_stays_held() {
    let w = World::new("flow-dispatch");
    let repair = super::repair::ejected(&w);
    let by = By {
        why: "489 T60",
        who: "test",
        utc: "2026-12-18T08:54:32Z",
    };
    let clone = l7r_shared::tiers::clone_of(&w.common);
    set(&clone, LANE_DISPATCH, "runner", by).unwrap();
    let names = [("900 T02".to_owned(), None)];
    let run = ("the run", "2026-12-18T08:54:32Z");
    l7r_shared::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    // the brief's stand-in holds the tree for the repair's task, its release frees it, as `make builder-tree-release` does
    let registry = w.common.join(builder_pool::FILE);
    let (held, freed) = (w.root.join("held.json"), w.root.join("freed.json"));
    let mut trees = builder_pool::read_all(&w.common);
    trees.retain(|t| t.tree != w.tree);
    builder_pool::write(&w.common, &trees).unwrap();
    std::fs::copy(&registry, &freed).unwrap();
    trees.push(builder_pool::Tree {
        tree: w.tree.clone(),
        feature: FEATURE.to_owned(),
        tasks: vec!["T01".to_owned()],
        since: "2026-12-18T15:10:18Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    std::fs::copy(&registry, &held).unwrap();
    std::fs::copy(&freed, &registry).unwrap();
    let shell = w.root.join("shell");
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\ncase \"$2\" in make\\ builder-tree-release*) cp '{}' '{}'; exit 0;; esac\ncp '{}' '{}'\nprintf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={}\\n'\n",
            freed.display(),
            registry.display(),
            held.display(),
            registry.display(),
            w.tree.display()
        ),
    );
    let claude = w.root.join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\nexec sleep 30\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    // the sweep's pick, read while the repair was open and no builder of it started
    let cmd = tier::brief_of(&w.common, &repair).unwrap();
    let pick = (format!("900 T01 (repair {repair})"), cmd);
    let fields =
        json!({"id": "check-1", "why": "check-red", "repair": repair, "line": "lane: check-1 red"});
    let built = tier::owe(&w.common, &env, &fields).unwrap().unwrap();
    let now = ("2026-12-18T15:10:10Z", 60.0);
    let made = dispatch_all(&w.common, &env, now, &|_| Some(pick.clone()), 2);
    let holds = builder_pool::read(&w.common)
        .iter()
        .any(|t| t.tree == w.tree && t.tasks == ["T01"]);
    let group = l7r_shared::signal::Target::Group(built.sent.pid);
    l7r_shared::signal::send(group, l7r_shared::signal::SIGKILL);
    assert!(holds, "{made:?}");
    assert!(made.is_empty(), "{made:?}");
}
