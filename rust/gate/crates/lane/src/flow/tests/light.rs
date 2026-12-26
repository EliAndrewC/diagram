// A light task listed beside a full Rust set is the runner's next pick, in a light tree made for it, and is held back by the light count
// alone; at a light count of 0 the full Rust set ends the walk. These cases ask the runner's pick alone, no outcome of git's, so they
// stand on the described repository (`l7r_gate_task_tree::told`), which a test beside it holds to git.

use std::path::PathBuf;

use l7r_queue::builder_queue::Verdict;
use l7r_text::builder_pool::{self, Tree};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_task_tree::told::{self, Told};
use l7r_lane::tiers;
use l7r_lane_facts::knobs;

use super::{DEVELOP, FEATURE, PLAN, SPEC, SPEC_MD, STAGING, TASKS, TASKS_MD};

// The flow's world described: its feature with `lines` added to its tasks on `staging` and `develop`, 900 T01 holding a pool tree.
pub(super) struct World {
    _told: Told,
    pub root: PathBuf,
    pub common: PathBuf,
}

pub(super) fn world(tag: &str, more: &[&str]) -> World {
    let (told, coordinator) = told::layout_world(tag);
    let common = l7r_text::layout::common_dir(&coordinator).unwrap();
    let root = common.parent().unwrap().to_path_buf();
    put(&coordinator, &format!("{SPEC}/tasks.md"), TASKS_MD);
    l7r_gate_core::ci::fixtures::tasks(&coordinator, SPEC, &TASKS);
    l7r_gate_core::ci::fixtures::tasks(&coordinator, SPEC, more);
    put(&coordinator, &format!("{SPEC}/plan.md"), PLAN);
    put(&coordinator, &format!("{SPEC}/spec.md"), SPEC_MD);
    git(&coordinator, &["add", "-A"]);
    git(&coordinator, &["commit", "-qm", "the flow's start"]);
    for r in [STAGING, DEVELOP] {
        git(&coordinator, &["update-ref", r, "HEAD"]);
    }
    let by = tiers::By {
        why: "the flow test hands in onto staging",
        who: "t",
        utc: "2026-12-13T00:00:00Z",
    };
    let clone = knobs::clone_of(&common);
    tiers::set(&clone, knobs::HAND_IN_BASE, "staged", by).unwrap();
    // one Rust builder's place, which T01 holds
    tiers::set(&clone, tiers::BUILDER_COUNT, "1", by).unwrap();
    let tree = root.join(l7r_text::layout::WORKTREES).join("t01");
    let at = tree.to_string_lossy().into_owned();
    git(
        &coordinator,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let mut trees = builder_pool::read_all(&common);
    trees.push(Tree {
        tree,
        feature: FEATURE.to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
    World {
        _told: told,
        root,
        common,
    }
}

#[test]
fn a_light_task_listed_beside_a_full_rust_set_is_the_runner_s_next_pick() {
    let w = world(
        "flow-light",
        &[
            "T08 [kind: local/tooling] more code",
            "T09 [kind: docs/tooling] a guide",
        ],
    );
    let names = [("900 T08".to_owned(), None), ("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    // 900 T01 holds the pool's one Rust tree
    let picked = |lights: usize| {
        let v =
            l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, lights, false)?;
        let Verdict::Idle(i) = v else { return None };
        Some((i.pick.tasks, i.tree))
    };
    assert_eq!(picked(0), None);
    let light = |n: &str| w.root.join(l7r_text::layout::WORKTREES).join(n);
    assert_eq!(picked(2), Some((vec!["T09".to_owned()], light("light1"))));
    // two light builders at work: its own count, not the Rust one, holds it back
    let mut trees = builder_pool::read_all(&w.common);
    trees.extend(["light1", "light2"].map(|n| Tree {
        tree: light(n),
        feature: FEATURE.to_owned(),
        tasks: vec![format!("T1{}", &n[5..])],
        since: "2026-12-19T18:00:00Z".to_owned(),
    }));
    builder_pool::write(&w.common, &trees).unwrap();
    assert_eq!(picked(2), None);
    assert_eq!(picked(3).map(|(_, tree)| tree), Some(light("light3")));
}

// A light task turned back at its hand-in is the runner's next pick for a RUST tree, no longer for a light one.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_light_task_turned_back_is_offered_to_the_rust_builders() {
    let w = world("flow-light-back", &["T09 [kind: docs/tooling] a guide"]);
    let names = [("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let picked =
        || match l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false) {
            Some(Verdict::Idle(i)) => Some((i.pick.tasks, builder_pool::is_light(&i.tree))),
            _ => None,
        };
    assert_eq!(picked(), Some((vec!["T09".to_owned()], true)));
    let line = "{\"event\": \"light-back\", \"feature\": \"900\", \"tasks\": [\"T09\"], \"commit\": \"x\", \"ref\": \"y\"}\n";
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let was = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, was + line).unwrap();
    // 900 T01 holds the pool's one Rust tree: nothing to offer until it is freed
    assert_eq!(picked(), None);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tasks == ["T01"]) {
        t.feature.clear();
        t.tasks.clear();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    assert_eq!(picked(), Some((vec!["T09".to_owned()], false)));
}

// The same task moved since it was turned back: the log names it as it was, and it is still a Rust builder's.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_light_task_turned_back_and_then_moved_is_not_offered_to_a_light_builder() {
    let w = world(
        "flow-light-back-moved",
        &["T09 [kind: docs/tooling] a guide"],
    );
    let clone = l7r_lane_facts::knobs::clone_of(&w.common);
    let map = "900 T08\t900 T09\t2026-12-25\n";
    l7r_gate_core::ci::fixtures::put(&clone, "specs/task-map.tsv", map);
    let names = [("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let offered = || {
        let said = l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false);
        matches!(said, Some(Verdict::Idle(_)))
    };
    assert!(offered());
    let line = "{\"event\": \"light-back\", \"feature\": \"900\", \"tasks\": [\"T08\"], \"commit\": \"x\", \"ref\": \"y\"}\n";
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let was = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, was + line).unwrap();
    // 900 T01 holds the pool's one Rust tree, so nothing is offered
    assert!(!offered());
}

// A light builder's deletion that goes red is ejected as any change is, and counted apart: one `deletion-red` line with the reason its
// message gave, which outlives the revert. A red change that said no such thing adds none.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_deletion_ejected_is_counted_with_the_reason_it_gave() {
    use super::STAGING;
    use l7r_gate_core::ci::fixtures::{git, put};
    use l7r_gate_land_carry::eject_revert::{eject, Ejection, DELETION_RED};

    let w = super::World::new("flow-light-deletion");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let commit = |message: &str| {
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", message]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    put(&lane, "notes/old.sh", "echo old\n");
    put(&lane, "notes/kept.sh", "echo kept\n");
    commit("900 T03: the scripts");
    let said = "Deletion safe: notes/old.sh - git grep finds no caller";
    std::fs::remove_file(lane.join("notes/old.sh")).unwrap();
    let deletion = commit(&format!("900 T01: an old script\n\n{said}"));
    put(&lane, "notes/kept.sh", "echo other\n");
    let other = commit("900 T02: other");
    for (change, task) in [(&deletion, "T01"), (&other, "T02")] {
        let e = Ejection {
            branch: STAGING.to_owned(),
            change: change.clone(),
            feature: "900-flow".to_owned(),
            tasks: vec![task.to_owned()],
            snapshot: w.tip(STAGING),
            batch: "check-1".to_owned(),
            why: "red".to_owned(),
            units: vec!["hooks-changed".to_owned()],
            ..Ejection::default()
        };
        eject(&lane, "2026-12-25T19:00:00Z", &e).unwrap();
    }
    let log = w.common.join("l7r-lane/lane.jsonl");
    let reds = l7r_lane::lane_log::lines_with(&log, &[DELETION_RED]);
    assert_eq!(reds.len(), 1, "{reds:?}");
    assert_eq!(reds[0]["change"], deletion.as_str());
    assert_eq!(reds[0]["said"], said);
    assert_eq!(reds[0]["why"], "red");
    assert_eq!(
        git(&lane, &["show", &format!("{STAGING}:notes/old.sh")]),
        "echo old"
    );
}

// A light builder with nothing to hand in ends with the runner's own step in its report: the session is not woken, and the task is the
// Rust builders' at once, whatever its STATE says: its light tree is freed, and it is neither held off as one that stopped early nor
// offered to a light tree again.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_light_builder_s_step_for_the_runner_gives_its_task_to_the_rust_builders() {
    use crate::dispatch::run::{ended, DISPATCHED};
    let w = world("flow-light-step", &["T09 [kind: docs/tooling] a guide"]);
    let names = [("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tasks == ["T01"]) {
        t.feature.clear();
        t.tasks.clear();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let light =
        || match l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false) {
            Some(Verdict::Idle(i)) => Some(builder_pool::is_light(&i.tree)),
            _ => None,
        };
    assert_eq!(light(), Some(true));
    let report = w.common.join("l7r-reports/900-T09.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    // its light tree held for it, as its brief left it
    let tree = w.root.join(".worktrees/light1");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: tree.clone(),
        feature: "900".to_owned(),
        tasks: vec!["T09".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    // a STATE in the builder's own words
    let said = "STATE: 900 T09; STOP POINT NOT met: nothing built, it needs code\nFOR THE SESSION: RUNNER: a Rust builder takes it\n";
    std::fs::write(&report, said).unwrap();
    let mv = serde_json::json!({"move": DISPATCHED, "task": "900 T09", "run": "u", "pid": 4_294_967_000_u64, "agent_log": "/a/9.log", "marker": "run-900-T09", "builder": tree, "report": report});
    crate::log::append(&w.common, "2026-12-19T18:00:00Z", crate::moves::MOVE, &mv).unwrap();
    let now = l7r_gate_core::record::repo::utc_now();
    let proc = w.root.join("no-proc");
    assert_eq!(ended(&w.common, &|_| None, &now, &proc).len(), 2);
    assert!(!l7r_lane::lane_wake::owes(&w.common));
    let freed = builder_pool::read_all(&w.common);
    assert!(freed.iter().any(|t| t.tree == tree && t.free()));
    assert_eq!(light(), Some(false));
}

// With the Rust set full, the runner's pick for a light tree is named with its plain brief, which its own set's ranking passes; a pick
// below a task the runner holds back, its brief refused, carries the ground its brief is asked for.
#[test]
fn the_runner_s_pick_below_a_refused_one_is_briefed_on_its_ground() {
    let w = world(
        "flow-light-ground",
        &[
            "T08 [kind: local/tooling] more code",
            "T09 [kind: docs/tooling] a guide",
            "T10 [kind: docs/tooling] a second guide",
        ],
    );
    let names = ["900 T08", "900 T09", "900 T10"].map(|n| (n.to_owned(), None));
    let run = ("the run", "2026-12-20T08:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let briefed = |back: &[String]| {
        let held = |p: &l7r_queue::handout::Pick| crate::dispatch::run::holds(back, p);
        let v = l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &held, 2, false);
        let run = l7r_lane::pool_hold::run::read(&w.common).unwrap();
        crate::dispatch::run::of_verdict(v, &run)
    };
    let brief = |t: &str, ok: &str| {
        let cmd = format!("make builder-brief T={t} F=900 KIND=fix{ok}");
        Some((format!("900 {t}"), cmd))
    };
    assert_eq!(briefed(&[]), brief("T09", ""));
    let ok = " SCHED_OK=\"900 T10 past 900 T09: refused by the handout\"";
    assert_eq!(briefed(&["900 T09".to_owned()]), brief("T10", ok));
}
