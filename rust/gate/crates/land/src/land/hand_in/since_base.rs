//! EVERY COMMIT SINCE THE TREE'S BASE (468 T83; 468 T82's report, 2026-12-02): a carry done in a pool tree by hand - `make
//! carry`'s cherry-pick commit - and any commit on it stood under the builder's uncommitted work, and the hand-in's scratch commit
//! took only that work, its parent the tree's HEAD, so the carried commit never reached the done commit. Before anything else of a
//! fresh hand-in, the commits since the base the registry records for the tree (`builder_pool::started`, written at every handout)
//! are folded into the work - `git reset --soft` to that base, their changes left staged - so the scratch commit's diff is every
//! commit and the work together. Nothing is folded where the registry records no start, where the tree's HEAD does not descend
//! from the recorded base, or for a build half at `staged`, whose base is its own tree's HEAD (`staged::base`). A refusal before the
//! scratch commit puts the commits back ([`unfold`]), so "nothing done" still holds.

use std::path::Path;

use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_pool::{self, Base};

use super::{git, must, staged};

/// The commits since `tree`'s recorded base folded into its uncommitted work under the knob `knob`; the HEAD they stood on, for
/// [`unfold`], or none where nothing was folded.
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
    must(tree, &["reset", "-q", "--soft", &at.base])?;
    Ok(Some(head))
}

/// The commits [`fold`] folded put back: the tree's HEAD at `head` again, the work as it stood uncommitted on it.
pub(super) fn unfold(tree: &Path, head: Option<&str>) -> Result<(), String> {
    if let Some(head) = head {
        must(tree, &["reset", "-q", "--soft", head])?;
    }
    Ok(())
}
