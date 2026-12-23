// WHY AN UNLISTED TASK CANNOT START, said by what holds it: a ruling naming it, its parked stage, or a wait, read by the set-down
// hook's one reading (`readings::waits_on`).
//
// A TASK LEFT OPEN HOLDS ITS REST BY NO WAIT: a task whose placed hand-in says `Leaves open: T06 -> T27` ticks only once T27
// closes ([`super::on_main::left`]), so T27's `after T06` (or `(waits: T06 lands)`) would hold each on the other for good. Such a
// task is left out of the boxes its rest's waits are read against, through a chain of rests too (`T40 -> T41 -> T42`: T42 waits
// on neither). Any other task still waits on it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::on_main::Left;
use crate::builder_queue::readings;

// One feature's open boxes with what may hold them.
pub(super) struct Holds<'a> {
    clone: &'a Path,
    // The git common directory, through the layout resolver, so it is right for the coordinator's worktree too.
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
            ruled: readings::holds::named(g.clone, name),
            left: &g.left,
        }
    }

    // Why the task `id`, its line `title`, cannot start, in one clause; none where it can. A wait's read error holds nothing, as the
    // idle check's reading does: a pick the session sees, never one hidden.
    pub(super) fn on(
        &self,
        (id, title): (&str, &str),
        lands: &mut readings::Lands,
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
        readings::waits_on(self.clone, self.name, &boxes, (id, title), lands)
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
    l7r_tree_walk::parked::held_task(clone, common, title)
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
