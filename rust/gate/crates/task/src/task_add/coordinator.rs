//! WHERE A FILING GOES ONTO `staging` AT ONCE (477 T542): the coordinator's tree at `hand-in-base` `staged`. There `make task-add`
//! wrote its box and plan stub uncommitted, for a later `make file-staged`, which commits a plan.md only where its sole change is the
//! new boxes' sections (`land`'s `file_staged/sections.rs`) - so beside any other plan.md change the box reached `staging` and the
//! stub stayed behind, the box's builder wrote its section with no stub, and the stub came after it, beside it: about 4 hand merges
//! on 2026-12-14 (T511, T61, T527 and an archive stub). The lane crate's `review::at_once` asks [`at_staged`] after a kept filing and
//! commits what the filing wrote alone (the tier review carry's `own::commit`, 477 T132) and files it.

use std::path::Path;

use l7r_shared::builder_pool::Base;
use l7r_shared::layout::{common_dir, Layout};

/// Whether `root` is the coordinator's tree (the layout's, by the pool's registry) at `hand-in-base` `staged`.
#[must_use]
pub fn at_staged(root: &Path) -> bool {
    // a path that does not resolve is no coordinator's tree
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    common_dir(root).is_some_and(|common| {
        canon(root).is_some_and(|r| canon(&Layout::from_common(&common).coordinator()) == Some(r))
            && l7r_shared::tiers::hand_in_base(&common) == Ok(Base::Staged)
    })
}
