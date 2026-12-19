// WHY AN UNLISTED TASK CANNOT START (461 T94), moved out of `policy.rs` and said by the hold that holds (489 T31): a ruling naming
// it, its parked stage, or a wait, read by the set-down hook's one reading (`set_down_hooks::waits_on`).
//
// A TASK LEFT OPEN HOLDS ITS REST BY NO WAIT (489 T31): a task whose placed hand-in says `Leaves open: T06 -> T27` ticks only once
// T27 closes ([`super::on_main::left`]), so T27's `after T06` (or `(waits: T06 lands)`) would hold each on the other for good. Such
// a task is left out of the boxes its rest's waits are read against, through a chain of rests too (`T40 -> T41 -> T42`: T42 waits
// on neither). Any other task still waits on it. WHY: on 2026-12-18 489 T27, its line opening `step 2d's rest after T06`, was
// passed over for about an hour, its one reason naming all three holds.
// GUARD_EDIT_OK: feature 489 T31 - fixing a guard that holds correct work: a left-open task's rest waited on the task itself

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::on_main::Left;
use crate::guards::set_down_hooks;

// One feature's open boxes with what may hold them.
pub(super) struct Holds<'a> {
    clone: &'a Path,
    // The git common directory, through the layout resolver, the coordinator's worktree's too (463 T006).
    pub(super) common: PathBuf,
    // The feature's key and its directory's name.
    key: &'a str,
    name: &'a str,
    open: &'a [(String, String)],
    // The tasks a ruling holds by name.
    ruled: Vec<String>,
    // The tasks left open, by name ([`super::Ground::left`]).
    left: &'a BTreeMap<String, Left>,
}

impl<'a> Holds<'a> {
    // The holds on the open boxes `open` of the feature keyed `key`, its directory `name`, over the ground `g`.
    pub(super) fn of(
        g: &'a super::Ground<'_>,
        key: &'a str,
        name: &'a str,
        open: &'a [(String, String)],
    ) -> Self {
        Self {
            clone: g.clone,
            common: crate::builder_queue::common_of(g.clone),
            key,
            name,
            open,
            ruled: set_down_hooks::holds::named(g.clone, name),
            left: &g.left,
        }
    }

    // Why the task `id`, its line `title`, cannot start, in one clause; none where it can. A wait's read error holds nothing, as the
    // idle check's reading does: a pick the session sees, never one hidden.
    pub(super) fn on(
        &self,
        (id, title): (&str, &str),
        lands: &mut set_down_hooks::Lands,
    ) -> Option<String> {
        if let Some(why) = ruled_or_parked(self.clone, &self.common, &self.ruled, (id, title)) {
            return Some(why);
        }
        let me = format!("{} {id}", self.key);
        let boxes: Vec<(String, String)> = self
            .open
            .iter()
            .filter(|(o, _)| !rests(self.left, &format!("{} {o}", self.key)).contains(&me))
            .cloned()
            .collect();
        set_down_hooks::waits_on(self.clone, self.name, &boxes, (id, title), lands)
            .ok()
            .flatten()
            .map(|on| format!("it waits on {on}"))
    }
}

// Why the task `id`, its line `title`, is held whatever it waits on: a ruling of `ruled` names it, or its stage is parked.
pub(super) fn ruled_or_parked(
    clone: &Path,
    common: &Path,
    ruled: &[String],
    (id, title): (&str, &str),
) -> Option<String> {
    if ruled.iter().any(|t| t == id) {
        return Some("a ruling holds it by name".to_owned());
    }
    l7r_records::parked::held_task(clone, common, title)
        .map(|stage| format!("its stage {stage} is parked"))
}

// Every task `name` (`489 T06`) is left open to by `left`, its rests' own rests too, each as `<key> <task>`.
pub(super) fn rests(left: &BTreeMap<String, Left>, name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut todo = vec![name.to_owned()];
    while let Some(n) = todo.pop() {
        let Some(l) = left.get(&n) else {
            continue;
        };
        for r in &l.rest {
            let (key, task) = r.split_once(':').unwrap_or((&l.key, r));
            let rest = format!("{key} {task}");
            if out.insert(rest.clone()) {
                todo.push(rest);
            }
        }
    }
    out
}
