// WHERE A FILING GOES ONTO `staging` AT ONCE: from the coordinator's tree or a paperwork dispatch's, at `hand-in-base` `staged`. Both
// file by `make file-staged`, which takes a plan.md only where its sole change is the new boxes' sections, so a box left uncommitted
// there beside any other plan.md change would reach `staging` without its section, and one left in a paperwork tree is in no tree that
// `make builder-brief` reads. So the lane crate's `review::at_once` asks [`at_staged`] after a filing is kept, commits what the filing
// wrote and nothing else, and files it.

use std::path::Path;

use l7r_base::builder_pool::Base;
use l7r_base::layout::{common_dir, Layout};

// Whether `root` is the coordinator's tree or a paperwork dispatch's (`make paperwork-tree`), at `hand-in-base` `staged`.
#[must_use]
pub fn at_staged(root: &Path) -> bool {
    // a path that does not resolve is no coordinator's tree
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    common_dir(root).is_some_and(|common| {
        let coordinator = canon(&Layout::from_common(&common).coordinator());
        (canon(root).is_some_and(|r| coordinator == Some(r))
            || crate::paperwork_tree::of(root).is_some())
            && l7r_lane_facts::knobs::hand_in_base(&common) == Ok(Base::Staged)
    })
}
