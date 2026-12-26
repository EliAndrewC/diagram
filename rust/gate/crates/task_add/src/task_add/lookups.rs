// A feature's own open tasks that only look something up, let go as it closes: where the tasks about to be ticked leave nothing else open,
// each becomes a standalone task (`make task-move`'s own code) and the tick closes the feature. The GM, 2026-12-25: such a task is to be
// "standalone ... instead of blockers for closing out the feature".
//
// A task only looks something up where Research is its one type, its kind is no code's (`docs/<domain>`, or none given) and its `research`
// field says that it reads sources: `physical`, how a place was built or lived in, or `sources`. A fix of the research tools that
// was filed as Research, before that type meant new sources alone (S1578), is not one: its field says `rendering`.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.lookup_let_go

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::lookup::{self, is_home_dir, At, Kind};
use l7r_records::features::task_file::{self, TaskFile};
use l7r_records::features::tasks::{id_key, line_id};
use l7r_records::features::{gm_box_open, TASK_CAP, TASK_FILL};

use super::task_move::{run, Settings};
use crate::tick::{repo_root, spec_dir, Env};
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

// Whether every box left open in `feature`, but `ticking` and the GM's, is of a task that only looks something up, and there is one.
fn only_lookups(root: &Path, d: &Path, ticking: &BTreeSet<String>) -> Result<bool, String> {
    let text = crate::open_tasks::whole(d)?;
    let boxes = text
        .lines()
        .filter(|l| l.starts_with("- [ ] ") && !gm_box_open(l));
    let left: Option<Vec<String>> = boxes.map(|l| line_id(l).map(id_key)).collect();
    // a box with no id is no task that can move
    let Some(mut left) = left else {
        return Ok(false);
    };
    left.retain(|id| !ticking.contains(id));
    if left.is_empty() {
        return Ok(false);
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
    Ok(left.iter().all(|id| looking.contains(id)))
}

// The open tasks of `feature` in `tree` that only look something up, made standalone where `ticking`, the tasks about to be ticked, are
// all else it has open: what the move said, none where nothing was let go. A hold or a run-list entry of an old id is not renamed, since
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
    if stay.is_empty() || !only_lookups(&root, &d, &stay)? {
        return Ok(None);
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

#[cfg(test)]
mod tests;
