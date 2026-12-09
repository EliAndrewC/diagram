//! WHAT A FILING WROTE (477 T132, 484 T62): its own box and section, each the exact text put into its file, and what its first step, the
//! tick's archive (484 T59: ticked boxes to tasks-done.md, finished plan sections to plan-done.md, the fold into `archive/`
//! parts), changed, each record's whole text before and after it. The tier review's carry (`lane`'s `review/own.rs`) commits these
//! alone on the coordinator's tree's HEAD; before 484 T62 it was handed the box and section alone, so the archive's moves stayed
//! uncommitted in that tree (lane-345's tier review, finding f417).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One record the archive step changed: its path, its text before and after the step, None where it was or is no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub path: PathBuf,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// What a filing wrote: each text it put into a file (its box, its section; none for a refused filing) and each record its archive
/// step changed (kept on a refusal too, as the step's own work is).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Wrote {
    pub inserted: Vec<(PathBuf, String)>,
    pub moved: Vec<Moved>,
}

/// The text of each record the archive step may write in feature directory `d`: tasks.md, plan.md and the archive's own records
/// (`l7r_shared::speckit::archive::WRITTEN`, the parts' directory walked) and the open plan's `plan/` parts a roll-over writes before the
/// section (477 T328) and the open tasks' `tasks/` parts one writes before the box (477 T330), by path.
pub(super) fn records(d: &Path) -> BTreeMap<PathBuf, String> {
    let mut texts = BTreeMap::new();
    let mut paths: Vec<PathBuf> = ["tasks.md", "plan.md"]
        .into_iter()
        .chain(l7r_shared::speckit::archive::WRITTEN)
        .chain([
            l7r_shared::speckit::archive::plan_parts::DIR,
            l7r_shared::speckit::archive::tasks_parts::DIR,
        ])
        .map(|f| d.join(f))
        .collect();
    while let Some(path) = paths.pop() {
        if let Ok(entries) = std::fs::read_dir(&path) {
            paths.extend(entries.flatten().map(|e| e.path()));
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            texts.insert(path, text);
        }
    }
    texts
}

/// Each record whose text differs between `before` and `after` ([`records`] each side of the step), in path order.
pub(super) fn moved(
    mut before: BTreeMap<PathBuf, String>,
    after: BTreeMap<PathBuf, String>,
) -> Vec<Moved> {
    let mut moved: Vec<Moved> = after
        .into_iter()
        .filter_map(|(path, now)| {
            let was = before.remove(&path);
            (was.as_ref() != Some(&now)).then_some(Moved {
                path,
                before: was,
                after: Some(now),
            })
        })
        .collect();
    moved.extend(before.into_iter().map(|(path, was)| Moved {
        path,
        before: Some(was),
        after: None,
    }));
    moved.sort_by(|a, b| a.path.cmp(&b.path));
    moved
}
