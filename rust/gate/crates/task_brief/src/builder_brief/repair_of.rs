// The lane's repair entry a brief serves and its one builder.

use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_queue::builder_queue::repairs::{self, Repair};
use karo_queue::handout::idle;
use karo_text::builder_pool::Tree;

use super::Ask;
use crate::builder_tree::Env;
use crate::run_held;

// THE LANE'S REPAIR ENTRY `REPAIR=` names: none where it names none; refused where no open entry has that id (an answered or
// superseded one included: its fresh builder was dispatched), or where the entry is not this brief's - its feature, its tasks and
// its kind as `make builder-next` printed them.
pub(super) fn repair_of(
    a: &Ask,
    key: &str,
    tasks: &[String],
    common: &Path,
) -> Result<Option<Repair>, String> {
    if a.repair.is_empty() {
        return Ok(None);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == a.repair) else {
        return Err(format!("builder-brief: refused - REPAIR={} is no open repair entry of the lane: answered, superseded or never ejected. make builder-next names the open ones\n", a.repair));
    };
    // an integrate entry is a fix's brief: `brief_kind`, as its offer's command names it
    if r.key != key || r.tasks != tasks || r.brief_kind() != a.kind {
        return Err(format!("builder-brief: refused - REPAIR={} is {} of kind {}, not this brief's: brief it as filed\n  {}\n", r.id, r.name(), r.kind, r.command()));
    }
    Ok(Some(r))
}

// The field of a `brief` line of the pool's log marking the lane's runner's own brief.
pub(super) const RUNNER: &str = "runner";

// ONE REPAIR, ONE BUILDER: where the session and the lane's runner each brief one repair into one tree, two builders resolve its
// conflict. So a hand brief of repair `r` the lane's runner owns (`repairs::runner_owned_why`: its builder started or due, or its
// lint head start running) is refused, and so is one whose held tree the runner's own brief holds, since the runner logs that its
// builder has started only some time after its brief, and a hand brief made between the two would pass the first test.
// `REPAIR_HAND_OK="<why>"` is the escape of both, said in the note this returns. The runner's own brief (`env.lane_agent`, its
// marker set by the lane's `dispatch::builder::brief`) of a repair whose pool tree is held where the last brief of it was no
// runner's is refused: that builder is the session's. The runner's brief of a tree its own brief holds (a restart) passes. So does
// the brief of the builder the runner launched into that very tree ([`run_held::works_here`]): its task was ejected while it worked,
// and it is the repair's one builder already. Refused, its finished work would wait for a second one. So does the runner's brief of a tree
// that its run list's builder was briefed into on the task and has left, ended ([`idle::left::left_by_run_list`]): that hold is no hand brief's.
// A tree the runner's brief holds with no builder left in it ([`idle::stopped::left`]) refuses no one: that builder died or never started,
// and the run list's sweep, whose brief is an ordinary one, is what starts the next. The runner's ownership is still asked after it.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
pub(super) fn one_builder(r: &Repair, common: &Path, env: &Env) -> Result<String, String> {
    let held = held_by(r, common);
    if env.lane_agent {
        let Some((t, runner)) = held else {
            return Ok(String::new());
        };
        let left = || idle::left::left_by_run_list(common, &env.proc, &t);
        if runner || run_held::works_here(common, &env.proc, &t.tree) || left() {
            return Ok(String::new());
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by a hand brief in {} ({}): its builder is the session's, so the runner starts none (r213, 2026-12-04)\n", r.id, t.tree.display(), t.holder()));
    }
    let gone = |t: &Tree| idle::stopped::left(common, &env.proc, now(env), &t.tree);
    if let Some((t, _)) = held.filter(|(t, runner)| *runner && !gone(t)) {
        if karo_base::escape::enough(&env.repair_hand) {
            return Ok(format!(
                "builder-brief: REPAIR={} is held by the lane's runner's brief; briefed by hand on REPAIR_HAND_OK: {}\n",
                r.id, env.repair_hand
            ));
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by the lane's runner's brief in {} ({}): its builder is started, so a hand brief would start a second one in its tree (r385, 2026-12-08). Only where that builder is gone: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id, t.tree.display(), t.holder()));
    }
    let owned = repairs::runner_owned_why(common);
    let Some((_, why)) = owned.iter().find(|(o, _)| *o == r.id) else {
        return Ok(String::new());
    };
    if karo_base::escape::enough(&env.repair_hand) {
        return Ok(format!(
            "builder-brief: REPAIR={} is the lane's runner's; briefed by hand on REPAIR_HAND_OK: {}\n",
            r.id, env.repair_hand
        ));
    }
    Err(format!("builder-brief: refused - REPAIR={} is the lane's runner's: {why}. A hand brief would start a second builder for it (r213, 2026-12-04). Only where the runner cannot start it: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id))
}

// The brief's own time, `env.now`, which its log lines carry too; the clock's where it does not parse.
fn now(env: &Env) -> SystemTime {
    karo_os::iso::parse(&env.now).map_or_else(SystemTime::now, |s| {
        SystemTime::UNIX_EPOCH + Duration::from_secs_f64(s.max(0.0))
    })
}

// The pool tree held for repair `r` under `common` and whether the last brief of `r` in the pool's log
// was the lane's runner's ([`RUNNER`]); none where no tree is held for it.
fn held_by(r: &Repair, common: &Path) -> Option<(Tree, bool)> {
    let pool = karo_text::builder_pool::read(common);
    let t = pool
        .into_iter()
        .find(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))?;
    let log = std::fs::read_to_string(common.join(karo_text::names::POOL_LOG)).unwrap_or_default();
    let runner = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|l| l["event"] == "brief" && l["repair"] == r.id.as_str())
        .next_back()
        .is_some_and(|l| l[RUNNER] == true);
    Some((t, runner))
}

// A TASK OF AN OPEN REPAIR IS BRIEFED WITH IT: a brief naming no `REPAIR=` of a task in `bundle` (of feature `key`) that an open
// repair entry of the lane names - not a batch's fix-up, whose tasks are its batch's - is refused, the entry's own command said:
// why, or none. Otherwise the brief names no repair, and the task's tick is refused for the ejection the repair still answers. A
// task another feature's entry names is matched by its own feature (`<feature>:T<n>`).
// PROCESS: EJECTED_COMMITS_ONE_REPAIR.briefed_as_its_repair
pub(crate) fn unbriefed(key: &str, bundle: &[String], common: &Path) -> Option<String> {
    let own = |feature: &str, t: &str| {
        t.split_once(':')
            .map_or((feature.to_owned(), t.to_owned()), |(f, id)| {
                (f.to_owned(), id.to_owned())
            })
    };
    let asked: Vec<(String, String)> = bundle.iter().map(|t| own(key, t)).collect();
    repairs::open(common)
        .into_iter()
        .filter(|r| r.kind != repairs::FIXUP)
        .find_map(|r| {
            let task = r.tasks.iter().find(|t| asked.contains(&own(&r.key, t)))?;
            Some(format!("builder-brief: refused - {} {task} is a task of the lane's open repair {}: brief it with its REPAIR=, or its tick is refused for the ejection the repair answers (499 T77). Brief the entry as filed, a task beside it in a brief of its own:\n  {}\n", r.key, r.name(), r.command()))
        })
}
