//! A FILING FROM A TREE WHOSE HAND-IN KEEPS IT OFF `staging` (feature 464 T173). A builder files what it finds from its own tree
//! (451 T289) and its hand-in carries the box - onto `staging` for a fix, a closing half or a measurement. Two kinds' hand-ins do not:
//! a FIX-UP hands in ONE commit onto its batch's ref (`refs/l7r/batch/<id>`, `land/hand_in/fixup.rs`), which reaches main only with
//! the batch and is dropped with a batch ended as superseded (464 T175); a BUILD HALF at `hand-in-base` `staged` is kept off
//! `staging` on its own tree's HEAD (`land/hand_in/staged.rs`) until its closing half builds on it. On 2026-12-01 464 T163's build
//! half reported "filed as T164" and repair r84's fix-up "filed as T165": neither reached `staging`, `develop` or main, the
//! reservation file held both ids, the lane filed T166 onward, and each was refiled by hand (T171, T172).
//!
//! So `make task-add` in a held pool tree whose last brief names either kind is refused before the id is read - nothing written,
//! no id reserved - naming the filing from the coordinator's tree, which the builder's report carries as a `NOT filed:` candidate
//! (its format's own line) for the session to file. Chosen over filing the box onto `staging` from the tree (as a released tree's is, [`super::released`]):
//! the box would stay in the tree's work too, so its hand-in would carry a second copy of the line, and a commit made in the tree would
//! change what a fix-up's ONE commit or a build half's handout holds.

use std::path::Path;

use l7r_shared::builder_pool::{self, Base};
use l7r_shared::builder_queue::repairs::FIXUP;
use l7r_shared::layout::Layout;

use crate::{reply, Reply};

/// The kind a build half's brief names (`builder_brief.rs`; `land/hand_in/staged.rs` reads the same word).
const BUILD_HALF: &str = "build-half";

/// The refusal, before anything is written, where `root` is a held pool tree briefed as a fix-up, or as a build half at `staged`.
pub(super) fn refusal(root: &Path, number: &str, title: &str) -> Option<Reply> {
    // a git that did not start is no answer that this is no held tree (462 T640)
    let p = match crate::builder_tree::pool(root) {
        Ok(p) => p,
        Err(no) => return no.refusal("task-add"),
    };
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let here = canon(root);
    let t = builder_pool::read(&p.common)
        .into_iter()
        .find(|t| !t.free() && canon(&t.tree) == here)?;
    let kind = crate::builder_done::kind_of(&p, &t.tree, &t.holder())?;
    let why = if kind == FIXUP {
        "a fix-up hands in ONE commit onto its batch's ref, never staging, and a batch ended as superseded drops it"
    } else if kind == BUILD_HALF && l7r_shared::tiers::hand_in_base(&p.common) == Ok(Base::Staged) {
        "a build half's hand-in is kept off staging, on its own tree's HEAD, until its closing half builds on it"
    } else {
        return None;
    };
    Some(reply(
        String::new(),
        format!(
            "task-add: refused - nothing written, no id taken: {} is held by {}, briefed as {kind}: {why}, so an id filed here reaches no other tree (464 T173). Put it in your report's CANDIDATES as `NOT filed: <this line>`, then its title; the session files it from the coordinator's tree {}: make task-add F={number} TITLE=\"{}\"\n",
            root.display(),
            t.holder(),
            Layout::from_common(&p.common).coordinator().display(),
            title.replace('"', "'")
        ),
        2,
    ))
}
