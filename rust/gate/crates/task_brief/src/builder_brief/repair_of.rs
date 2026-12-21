// The lane's repair entry a brief serves (461 T16) and its one builder (468 T153), moved out of `builder_brief.rs` by 485 T03
// to keep that file under the 1,000-line bar.

use std::path::{Path, PathBuf};

use l7r_queue::builder_queue::repairs::{self, Repair};

use super::Ask;
use crate::builder_tree::Env;

// THE LANE'S REPAIR ENTRY `REPAIR=` names (461 T16): none where it names none; refused where no open entry has that id (an
// answered or superseded one included: its fresh builder was dispatched), or where the entry is not this brief's - its feature,
// its tasks and its kind as `make builder-next` printed them.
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
    // an integrate entry is a fix's brief (461 T95): `brief_kind`, as its offer's command names it
    if r.key != key || r.tasks != tasks || r.brief_kind() != a.kind {
        return Err(format!("builder-brief: refused - REPAIR={} is {} of kind {}, not this brief's: brief it as filed\n  {}\n", r.id, r.name(), r.kind, r.command()));
    }
    Ok(Some(r))
}

// The field of a `brief` line of the pool's log marking the lane's runner's own brief (468 T153).
pub(super) const RUNNER: &str = "runner";

// ONE REPAIR, ONE BUILDER (468 T153; r213 on 2026-12-04, r197/r198 on 12-03: the session and the lane's runner each briefed one
// repair into one tree, and both builders resolved its conflict): a hand brief of repair `r` the lane's runner owns
// (`repairs::runner_owned_why`: its builder started or due, or its lint head start running) is refused, `REPAIR_HAND_OK="<why>"` its escape, said in the note this
// returns; the runner's own brief (`env.lane_agent`, its marker set by the lane's `dispatch::builder::brief`) of a repair whose
// pool tree is held where the last brief of it was no runner's is refused - that builder is the session's. The runner's brief
// of a tree its own brief holds (a restart, 468 T100) passes. 477 T207 (r385, 2026-12-08): a hand brief of a repair whose held
// tree the runner's own brief holds is refused too, `REPAIR_HAND_OK` its escape - the runner writes its moved `owed` line only
// after its brief (r385: briefed 17:40:47Z, owed 17:42:09Z), and the hand brief at 17:41:19Z between them passed.
pub(super) fn one_builder(r: &Repair, common: &Path, env: &Env) -> Result<String, String> {
    let held = held_by(r, common);
    if env.lane_agent {
        let Some((tree, holder, runner)) = held else {
            return Ok(String::new());
        };
        if runner {
            return Ok(String::new());
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by a hand brief in {} ({holder}): its builder is the session's, so the runner starts none (r213, 2026-12-04)\n", r.id, tree.display()));
    }
    if let Some((tree, holder, true)) = held {
        if l7r_base::escape::enough(&env.repair_hand) {
            return Ok(format!(
                "builder-brief: REPAIR={} is held by the lane's runner's brief; briefed by hand on REPAIR_HAND_OK: {}\n",
                r.id, env.repair_hand
            ));
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by the lane's runner's brief in {} ({holder}): its builder is started, so a hand brief would start a second one in its tree (r385, 2026-12-08). Only where that builder is gone: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id, tree.display()));
    }
    let owned = repairs::runner_owned_why(common);
    let Some((_, why)) = owned.iter().find(|(o, _)| *o == r.id) else {
        return Ok(String::new());
    };
    if l7r_base::escape::enough(&env.repair_hand) {
        return Ok(format!(
            "builder-brief: REPAIR={} is the lane's runner's; briefed by hand on REPAIR_HAND_OK: {}\n",
            r.id, env.repair_hand
        ));
    }
    Err(format!("builder-brief: refused - REPAIR={} is the lane's runner's: {why}. A hand brief would start a second builder for it (r213, 2026-12-04). Only where the runner cannot start it: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id))
}

// The pool tree held for repair `r` under `common` - its path, its holder and whether the last brief of `r` in the pool's log
// was the lane's runner's ([`RUNNER`]); none where no tree is held for it.
fn held_by(r: &Repair, common: &Path) -> Option<(PathBuf, String, bool)> {
    let pool = l7r_base::builder_pool::read(common);
    let t = pool
        .iter()
        .find(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))?;
    let log = std::fs::read_to_string(common.join(l7r_base::names::POOL_LOG)).unwrap_or_default();
    let runner = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|l| l["event"] == "brief" && l["repair"] == r.id.as_str())
        .next_back()
        .is_some_and(|l| l[RUNNER] == true);
    Some((t.tree.clone(), t.holder(), runner))
}

// A TASK OF AN OPEN REPAIR IS BRIEFED WITH IT (499 T77): a brief naming no `REPAIR=` of a task in `bundle` (of feature `key`) that an
// open repair entry of the lane names - not a batch's fix-up, whose tasks are its batch's - is refused, the entry's own command
// said: why, or none. A task another feature's entry names is matched by its own feature (`<feature>:T<n>`). WHY: on 2026-12-21 at
// 01:57:44Z 497 T26's tree (b1) was briefed by hand as `T=T26,490:T49,499:T55` with no `REPAIR=r673`, so the brief named no
// repair and its tick was refused for the ejection r673 still answered.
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
