// An ejected task's repair is dispatched by one path: the correctness tier, which filed it, starts its builder in the pool tree its brief
// takes, and the run list's sweep, its pick read before that, starts no second one and frees no tree. A second dispatch would meet the
// first in that tree and free it under the builder at work.

use l7r_base::builder_pool;
use l7r_lane::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::{World, FEATURE};
use crate::dispatch::builder::{tier, SHELL};
use crate::dispatch::run::{dispatch_all, handouts, CGROUP};
use crate::dispatch::PROGRAM;

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_ejected_task_s_repair_is_started_once_and_its_tree_stays_held() {
    let w = World::new("flow-dispatch");
    let repair = super::repair::ejected(&w);
    let by = By {
        why: "489 T60",
        who: "test",
        utc: "2026-12-18T08:54:32Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    set(&clone, LANE_DISPATCH, "runner", by).unwrap();
    let names = [("900 T02".to_owned(), None)];
    let run = ("the run", "2026-12-18T08:54:32Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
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
    let group = l7r_base::signal::Target::Group(built.sent.pid);
    l7r_base::signal::send(group, l7r_base::signal::SIGKILL);
    assert!(holds, "{made:?}");
    assert!(made.is_empty(), "{made:?}");
}

// A freed tree whose last builder still lives refuses the runner's brief of the next task. While it is tried again within its bound the
// refusal tells the session nothing, by the lane's line or the watchdog's finding, since the runner is filling the tree itself; past the
// bound each says it once.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_free_tree_the_runner_is_refused_wakes_no_one_until_its_bound() {
    use l7r_lane::lane_wake::{take_unread, CHECK_LOCK};
    let w = World::new("flow-refused-brief");
    let by = By {
        why: "497 T16",
        who: "test",
        utc: "2026-12-19T19:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    set(&clone, l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let names = [("900 T02".to_owned(), None)];
    let run = ("the run", "2026-12-19T19:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.feature = String::new();
        t.tasks = Vec::new();
        t.since = "2026-12-19T19:46:00Z".to_owned();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let lane = l7r_base::names::lane_dir(&w.common);
    std::fs::create_dir_all(&lane).unwrap();
    // promotion's runner, which starts the builders at `staged`, alive
    let lock = l7r_base::tool::flock_within(&lane.join(CHECK_LOCK), 1.0);
    let lock = lock.unwrap().unwrap();
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let refusing = "echo 'builder-tree: refused - its builder still lives'; exit 2".to_owned();
    let pick = ("900 T02".to_owned(), refusing);
    // the sweep's brief at `utc`, and whether the watchdog, asked just after it, finds the tree
    let events = w.root.join("events");
    let swept = |utc: &str| {
        let _ = dispatch_all(&w.common, &env, (utc, 60.0), &|_| Some(pick.clone()), 1);
        let live = crate::watchdog::find::Live {
            common: &w.common,
            events: &events,
            transcript: None,
        };
        let now = l7r_base::iso::parse(utc).unwrap();
        live.pick(&["900 T02".to_owned()], now, 600.0)
    };
    assert_eq!(swept("2026-12-19T19:46:10Z"), None);
    assert_eq!(swept("2026-12-19T19:48:00Z"), None);
    assert!(take_unread(&w.common).is_empty());
    let found = swept("2026-12-19T19:56:10Z").unwrap();
    let why = "last said: refused: builder-tree: refused - its builder still lives";
    assert!(found.line.contains(why), "{}", found.line);
    assert_eq!(take_unread(&w.common).len(), 1);
    assert!(l7r_base::tool::flock(&lock, "-u"));
}

// A red promotion's repair met with no room in memory: no builder starts, no session is woken, and the first sweep with room briefs it
// ahead of the ranking's own picks.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_repair_owed_with_no_room_is_briefed_first_once_there_is() {
    let w = World::new("flow-repair-room");
    let repair = super::repair::ejected(&w);
    let clone = l7r_lane::tiers::clone_of(&w.common);
    for knob in [LANE_DISPATCH, l7r_lane::tiers::RUN_DISPATCH] {
        let by = By {
            why: "519 T20",
            who: "test",
            utc: "2026-12-23T12:00:00Z",
        };
        set(&clone, knob, "runner", by).unwrap();
    }
    // each brief asked is written down, and only a repair's is given its block
    let (shell, claude, asked) = (
        w.root.join("shell"),
        w.root.join("claude"),
        w.root.join("asked"),
    );
    let script = format!(
        "#!/bin/sh\necho \"$2\" >> '{}'\ncase \"$2\" in *REPAIR=*) printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={}\\n'; exit 0;; esac\nexit 1\n",
        asked.display(),
        w.tree.display()
    );
    l7r_gate_core::write_executable(&shell, &script);
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\nexec sleep 30\n");
    let cg = w.root.join("cg");
    std::fs::create_dir_all(&cg).unwrap();
    std::fs::write(cg.join("memory.max"), format!("{}\n", 10_u64 << 30)).unwrap();
    let in_use = |mib: u64| {
        std::fs::write(cg.join("memory.stat"), format!("anon {}\n", mib << 20)).unwrap();
    };
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        CGROUP => Some(cg.to_string_lossy().into_owned()),
        _ => None,
    };
    let _ = l7r_lane::lane_wake::take_unread(&w.common);
    let sweep = || handouts(&w.common, &env, &l7r_gate_core::record::repo::utc_now());
    let fields =
        json!({"id": "check-1", "why": "check-red", "repair": repair, "line": "lane: check-1 red"});
    in_use(9000);
    assert!(tier::owe(&w.common, &env, &fields).unwrap().is_none());
    let _ = sweep();
    assert!(!asked.exists(), "briefed with no room");
    assert!(l7r_lane::lane_wake::take_unread(&w.common).is_empty());
    in_use(1000);
    let made = sweep();
    let pid = made[0]["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
    let group = l7r_base::signal::Target::Group(pid.filter(|p| *p > 1).unwrap());
    l7r_base::signal::send(group, l7r_base::signal::SIGKILL);
    let briefs = std::fs::read_to_string(&asked).unwrap();
    let of_it = |l: &&str| l.contains(&format!("REPAIR={repair}"));
    assert!(briefs.lines().next().is_some_and(|l| of_it(&l)), "{briefs}");
    assert_eq!(briefs.lines().filter(of_it).count(), 1, "{briefs}");
}
