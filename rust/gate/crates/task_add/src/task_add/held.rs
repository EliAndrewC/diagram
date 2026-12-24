// A FILING FROM A TREE WHOSE HAND-IN KEEPS IT OFF `staging`. A builder files what it finds from its own tree, and most hand-ins carry
// the box onto `staging`. Two kinds do not. A FIX-UP hands in one commit onto its batch's ref, which reaches main only with the batch
// and is dropped with a batch that ends as superseded. A BUILD HALF, at `hand-in-base` `staged`, stays on its own tree's HEAD until
// its closing half builds on it. A box filed in either would be reported as filed while no other tree could see it, and its id would
// be lost to the next filings.
//
// So `make task-add` there is refused before the id is read, and the builder's report carries the task as a `NOT filed:` candidate for
// the session to file from the coordinator's tree. The box is not filed onto `staging` from the tree, as a released tree's is
// ([`super::released`]): it would stay in the tree's work as well, so its hand-in would carry the line a second time, and a commit
// made there would change what the fix-up's one commit or the build half's handout holds.

use std::path::Path;

use l7r_base::builder_pool::{self, Base};
use l7r_base::layout::Layout;
use l7r_queue::builder_queue::repairs::FIXUP;

use crate::{reply, Reply};

// The kind a build half's brief names. The brief (`rust/gate/crates/task_brief/src/builder_brief.rs`) and the hand-in
// (`rust/gate/crates/land_hand_in/src/hand_in/staged.rs`) spell the word for themselves, so a change of it is made in all three.
const BUILD_HALF: &str = "build-half";

// The refusal, before anything is written, of a filing in a held tree whose brief is of one of the two kinds.
pub(super) fn refusal(root: &Path, number: &str, title: &str) -> Option<Reply> {
    // a git that did not start has not said that this is no held tree, so the filing is refused
    let p = match crate::builder_tree::pool(root) {
        Ok(p) => p,
        Err(no) => return no.refusal("task-add"),
    };
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let here = canon(root);
    let t = builder_pool::read(&p.common)
        .into_iter()
        .find(|t| !t.free() && canon(&t.tree) == here)?;
    let kind = l7r_gate_task_tree::dones::kind_of(&p, &t.tree, &t.holder())?;
    let why = if kind == FIXUP {
        "a fix-up hands in ONE commit onto its batch's ref, never staging, and a batch ended as superseded drops it"
    } else if kind == BUILD_HALF
        && l7r_lane_facts::knobs::hand_in_base(&p.common) == Ok(Base::Staged)
    {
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
