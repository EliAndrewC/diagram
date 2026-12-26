// A feature's own open tasks that only look something up, let go as it closes: where the tasks about to be ticked leave nothing else open,
// each becomes a standalone task (`make task-move`'s own code) and the tick closes the feature. The GM, 2026-12-25: such a task is to be
// "standalone ... instead of blockers for closing out the feature".
//
// A task only looks something up where Research is its one type, its kind is no code's (`docs/<domain>`, or none given) and its `research`
// field says that it reads sources: `physical`, how a place was built or lived in, or `sources`. A fix of the research tools that
// was filed as Research, before that type meant new sources alone (S1578), is not one: its field says `rendering`.
//
// One that a builder's tree or a waiting hand-in holds is not let go under it: it keeps its feature open, which is said with what ends the wait, and its own tick lets the rest go.
//
// A hand-in and `ALREADY_BUILT` let them go before their ticks ([`let_go`]), since each puts its tree back whole where it is refused.
// `make tick` hands its tick [`Letting`], which asks first and moves after.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.lookup_let_go

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::lookup::{self, is_home_dir, At, Kind};
use l7r_records::features::task_file::{self, TaskFile};
use l7r_records::features::tasks::{id_key, line_id};
use l7r_records::features::{gm_box_open, TASK_CAP, TASK_FILL};

use super::task_move::{held, number, run, Settings};
use crate::tick::leaving::{Leaving, Lookups};
use crate::tick::{repo_root, spec_dir, Env, Raise};
use crate::{now_secs, utc_text};

// Whether `task` only looks something up.
fn looks_up(task: &TaskFile) -> bool {
    let kind = task.other("kind").unwrap_or_default();
    let research = task.other("research").unwrap_or_default();
    let reads = |w: &str| ["physical", "sources"].contains(&w);
    task.work_type.as_deref() == Some("Research")
        && (kind.is_empty() || kind.starts_with("docs/"))
        && research.split([' ', ',']).any(reads)
}

// The open tasks of the feature at `d`, by their keys, where every box left open but `ticking` and the GM's is of a task that only looks
// something up; none where one is not, or where somebody is at work on one, which is said.
fn only_lookups(root: &Path, d: &Path, ticking: &BTreeSet<String>) -> Result<Leaving, String> {
    let text = crate::open_tasks::whole(d)?;
    let boxes = text
        .lines()
        .filter(|l| l.starts_with("- [ ] ") && !gm_box_open(l));
    let left: Option<BTreeSet<String>> = boxes.map(|l| line_id(l).map(id_key)).collect();
    // a box with no id is no task that can move
    let Some(mut left) = left else {
        return Ok(Leaving::default());
    };
    left.retain(|id| !ticking.contains(id));
    if left.is_empty() {
        return Ok(Leaving::default());
    }
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let home = lookup::feature(At::Tree(root), &name).map_err(|why| why.to_string())?;
    let files = task_file::listed(At::Tree(root), Some(&home))?;
    let looking: BTreeSet<String> = files
        .iter()
        .filter_map(|f| f.task.as_ref().ok())
        .filter(|t| looks_up(t))
        .filter_map(|t| t.id.split_once('.').map(|(_, own)| id_key(own)))
        .collect();
    if !left.is_subset(&looking) {
        return Ok(Leaving::default());
    }
    let taken = l7r_text::layout::common_dir(root).map(|c| held(&c, &number(d)));
    let at_work: Vec<String> = taken
        .unwrap_or_default()
        .intersection(&left)
        .cloned()
        .collect();
    if at_work.is_empty() {
        return Ok(Leaving {
            going: left,
            said: String::new(),
        });
    }
    let (ids, number) = (at_work.join(", "), number(d));
    Ok(Leaving {
        going: BTreeSet::new(),
        said: format!("{name} stays open: all it has left only looks something up, and a builder has {ids} - its tick or hand-in lets the rest go; if it is set down unticked: make task-move F={number} TO=standalone\n"),
    })
}

// The open tasks of `feature` in `tree` that only look something up, made standalone where `ticking`, the tasks about to be ticked, are
// all else it has open: what the move said, or why they stay for one a builder has; none where there is nothing to let go. A hold or a run-list entry of an old id is not renamed, since
// the caller may yet be refused and put the tree back; the research switch holds the new ones.
//
// # Errors
// The feature's tasks cannot be read, a lock is held, or the move is refused.
pub fn let_go(
    tree: &Path,
    feature: &str,
    ticking: &[String],
    env: Env,
) -> Result<Option<String>, String> {
    let root = repo_root(tree);
    let Some(d) = spec_dir(&root, feature).filter(|d| !is_home_dir(d)) else {
        return Ok(None);
    };
    let stay: BTreeSet<String> = ticking.iter().map(|t| id_key(t)).collect();
    if stay.is_empty() {
        return Ok(None);
    }
    let Leaving { going, said } = only_lookups(&root, &d, &stay)?;
    if going.is_empty() {
        return Ok(Some(said).filter(|s| !s.is_empty()));
    }
    let to = root.join(lookup::home(At::Tree(&root), Kind::Standalone)?);
    let lock = |at: &Path| super::lock(&root, at, env).map_err(|refused| refused.stderr);
    let _held = (lock(&d)?, lock(&to)?);
    let settings = Settings {
        fill: TASK_FILL,
        cap: TASK_CAP,
        date: utc_text(now_secs())[..10].to_owned(),
        common: None,
        open_repairs: Vec::new(),
        stay,
        one: false,
        claim: &|_| Err("the standalone tasks have no successor".to_owned()),
    };
    run(&root, &d, &[to], &settings).map(Some)
}

// What `make tick` hands its tick: the lookups of `tree`'s features, asked for and let go.
pub struct Letting<'a> {
    pub tree: &'a Path,
    pub env: Env<'a>,
}

impl Lookups for Letting<'_> {
    fn leaving(&self, dir: &Path, task: &str) -> Raise<Leaving> {
        if is_home_dir(dir) {
            return Ok(Leaving::default());
        }
        only_lookups(&repo_root(self.tree), dir, &BTreeSet::from([id_key(task)]))
    }

    fn let_go(&self, dir: &Path, task: &str) -> Raise<String> {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let went = let_go(self.tree, &name, &[task.to_owned()], self.env)?;
        Ok(went.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests;
