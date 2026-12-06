//! EVERY COMMIT SINCE THE TREE'S BASE (468 T83; 468 T82's report, 2026-12-02): a carry done in a pool tree by hand - `make
//! carry`'s cherry-pick commit - and any commit on it stood under the builder's uncommitted work, and the hand-in's scratch commit
//! took only that work, its parent the tree's HEAD, so the carried commit never reached the done commit. Before anything else of a
//! fresh hand-in, the commits since the base the registry records for the tree (`builder_pool::started`, written at every handout)
//! are folded into the work - `git reset --soft` to that base, their changes left staged - so the scratch commit's diff is every
//! commit and the work together. Nothing is folded where the registry records no start, where the tree's HEAD does not descend
//! from the recorded base, or for a build half at `staged`, whose base is its own tree's HEAD (`staged::base`). A refusal before the
//! scratch commit puts the commits back ([`unfold`]), so "nothing done" still holds.
//!
//! A HEAD MOVED ONTO ANOTHER'S WORK folds only to that work ([`fold`], 468 T242).

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_pool::{self, Base};
use l7r_shared::builder_queue::task_refs;

use super::{git, lines, must, staged};

/// The commits since `tree`'s recorded base folded into its uncommitted work under the knob `knob`; the HEAD they stood on, for
/// [`unfold`], or none where nothing was folded.
///
/// A HEAD MOVED ONTO ANOTHER'S WORK (468 T242; 468 T241's builder moved b1 onto 468 T240's 26b0d2c702 on 2026-12-05, and its
/// hand-in met T240's changes as its own, stopping on conflicts in 3 files): the fold stops at the newest commit since the base
/// that `staging` or another task's hand-in ref holds ([`others`]) - the builder's delta is taken from there, and that work stays
/// its own task's to land.
pub(super) fn fold(f: &Found, tree: &Path, knob: Base) -> Result<Option<String>, String> {
    let Some(at) = builder_pool::started(f.common(), tree) else {
        return Ok(None);
    };
    if knob == Base::Staged && !staged::onto(f, knob) {
        return Ok(None);
    }
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let (rc, _) = git(tree, &["merge-base", "--is-ancestor", &at.base, &head])?;
    if rc != 0 {
        return Ok(None);
    }
    let to = others_newest(f, tree, &at.base, &head)?.unwrap_or(at.base);
    if to == head {
        return Ok(None);
    }
    must(tree, &["reset", "-q", "--soft", &to])?;
    Ok(Some(head))
}

/// The commits `staging` and every hand-in ref not of `f`'s own tasks keep (`task_refs::read`, which passes over a branch checked
/// out, the tree's own among them).
fn others(f: &Found, tree: &Path) -> Result<Vec<String>, String> {
    let own: Vec<String> = f
        .tasks()
        .iter()
        .map(|t| {
            let (feature, task) = l7r_shared::lane_log::own(f.feature(), t);
            format!("{feature}-{task}")
        })
        .collect();
    let mut kept: Vec<String> = task_refs::read(tree)?
        .into_iter()
        .filter(|r| !own.contains(&r.name))
        .map(|r| r.commit)
        .collect();
    let (rc, staging) = git(tree, &["rev-parse", "-q", "--verify", "refs/heads/staging"])?;
    if rc == 0 {
        kept.push(staging.trim().to_owned());
    }
    kept.sort();
    kept.dedup();
    Ok(kept)
}

/// The newest commit of `base..head` that [`others`]' refs hold, none where they hold none: the first, newest first, that is not
/// among the commits of `base..head` none of them holds.
fn others_newest(f: &Found, tree: &Path, base: &str, head: &str) -> Result<Option<String>, String> {
    let kept = others(f, tree)?;
    if kept.is_empty() {
        return Ok(None);
    }
    let not_base = format!("^{base}");
    let since = lines(&must(tree, &["rev-list", "--topo-order", head, &not_base])?);
    let nots: Vec<String> = kept.iter().map(|k| format!("^{k}")).collect();
    let mut args = vec!["rev-list", head, not_base.as_str()];
    args.extend(nots.iter().map(String::as_str));
    let alone: BTreeSet<String> = lines(&must(tree, &args)?).into_iter().collect();
    Ok(since.into_iter().find(|c| !alone.contains(c)))
}

/// The commits [`fold`] folded put back: the tree's HEAD at `head` again, the work as it stood uncommitted on it.
pub(super) fn unfold(tree: &Path, head: Option<&str>) -> Result<(), String> {
    if let Some(head) = head {
        must(tree, &["reset", "-q", "--soft", head])?;
    }
    Ok(())
}
