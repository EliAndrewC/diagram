// WHETHER AN OPEN TOOLING FIX HOLDS A TICK (494 T75): the round arbiter's fix holds every tick of its ruling's feature until it is
// made, except where its own task is being worked - a builder's tree holds it, or it is prioritized (`make prioritize`) - when it
// holds the ruling's task, the fix's own and the feature's closing alone. One reading for the tick (the gate's `reviews`,
// `closing::landing`) and the builders' queue (`repairs::set_aside`), which offers the work whose tick the fix does not refuse.
//
// WHY: the hold keeps a recommended fix from being lost. One a builder has, or that is next to be handed out, is not lost, and its
// feature cannot close without it; on 2026-12-19 490 T94's hand-in waited about 50 minutes on the fix of a ruling on 490 T92.
//
// A fix's task is the open one its pending row names, or whose line cites its ruling (`checks::arbiter::cited`). An open box is
// asked for because the priority keeps a name long after its task is ticked: one ticked without settling the fix has lost it, and
// the whole feature is held again.
// GUARD_EDIT_OK: feature 494 T75 - the tick's and the queue's hold narrowed while the fix's task is worked, held as before otherwise

use std::collections::BTreeMap;
use std::path::Path;

use l7r_check_rounds::checks::arbiter::{cited, ruled_tasks, spec_dirs};
use l7r_records::features::moved::resolve;
use l7r_records::features::tasks::{id_key, line_id, open_text};

use crate::pool_hold::run;

// A task: its feature's number and its id.
pub type Named = (String, String);

// A fix open in a feature: the tree whose files are read, the feature's number, its `arbiter.jsonl`'s rows and the ruling's trigger.
#[derive(Clone, Copy)]
pub struct Fix<'a> {
    pub root: &'a Path,
    pub home: &'a str,
    pub rows: &'a str,
    pub trigger: &'a str,
}

impl Fix<'_> {
    // Whether the task line `line` cites the ruling: its task builds the fix.
    fn cited_by(&self, line: &str) -> bool {
        cited(line).iter().any(|c| c == self.trigger)
    }
}

// Feature `feature`'s open task lines in `root`'s tree, by [`id_key`].
fn open_lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let text = match spec_dirs(root, &format!("{feature}-")).as_slice() {
        [one] => open_text(one).unwrap_or_default(),
        _ => String::new(),
    };
    text.lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(|l| Some((id_key(line_id(l)?), l.to_owned())))
        .collect()
}

// A task as the map of moved tasks under `root` places it now, `feature` its number or its directory's name.
fn now(root: &Path, feature: &str, id: &str) -> Named {
    let (f, t) = resolve(root, feature.split('-').next().unwrap_or_default(), id);
    (f, id_key(&t))
}

// The tasks the builders' trees hold and the prioritized ones.
fn in_hand(root: &Path, common: &Path) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    for t in l7r_base::builder_pool::read(common) {
        for held in &t.tasks {
            let (f, id) = l7r_base::names::own(&t.feature, held);
            out.push(now(root, f, id));
        }
    }
    let mut first = run::read(common).map(|r| r.priority).unwrap_or_default();
    first.extend(run::standing_priority(common));
    out.extend(
        first
            .iter()
            .filter_map(|n| n.split_once(' '))
            .map(|(f, id)| now(root, f, id)),
    );
    out
}

// Whether the task of `fix` is being worked (the module's doc), `pending` the task its pending row names.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
#[must_use]
pub fn worked(fix: Fix, common: &Path, pending: Option<&Named>) -> bool {
    let pending = pending.map(|(f, id)| now(fix.root, f, id));
    let mut read: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    in_hand(fix.root, common).into_iter().any(|task| {
        let lines = read
            .entry(task.0.clone())
            .or_insert_with(|| open_lines(fix.root, &task.0));
        lines
            .get(&task.1)
            .is_some_and(|line| pending.as_ref() == Some(&task) || fix.cited_by(line))
    })
}

// Whether one of `ticks`, tasks of the fix's feature, is the ruling's own or the fix's: held however the fix is worked, the fix's so
// that its hand-in carries the fix it was filed to make.
#[must_use]
pub fn concerns(fix: Fix, ticks: &[String]) -> bool {
    let ruled = ruled_tasks(fix.root, fix.home, fix.rows, fix.trigger);
    let lines = open_lines(fix.root, fix.home);
    ticks
        .iter()
        .map(|t| id_key(t))
        .any(|t| ruled.contains(&t) || lines.get(&t).is_some_and(|line| fix.cited_by(line)))
}

#[cfg(test)]
mod tests;
