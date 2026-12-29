// A FILING FROM A TREE WHOSE HAND-IN KEEPS IT OFF `staging`. A builder files what it finds from its own tree, and its hand-in carries
// the box onto `staging`. One kind's does not: a FIX-UP hands in one commit onto its batch's ref, which reaches main only with the
// batch and is dropped with a batch that ends as superseded. A box filed in it would be reported as filed while no other tree could
// see it, and its id would be lost to the next filings.
//
// So `make task-add` there is refused before the id is read, and the builder's report carries the task as a `NOT filed:` candidate for
// the session to file from the coordinator's tree. The box is not filed onto `staging` from the tree, as a released tree's is
// ([`super::released`]): it would stay in the tree's work as well, so its hand-in would carry the line a second time, and a commit
// made there would change what the fix-up's one commit holds.

use std::path::Path;

use karo_queue::builder_queue::repairs::FIXUP;
use karo_text::builder_pool;
use karo_text::layout::Layout;

use crate::{reply, Reply};

// The refusal, before anything is written, of a filing in a held tree whose brief is a fix-up's.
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
    let kind = karo_gate_task_tree::dones::kind_of(&p, &t.tree, &t.holder())?;
    if kind != FIXUP {
        return None;
    }
    let why = "a fix-up hands in ONE commit onto its batch's ref, never staging, and a batch ended as superseded drops it";
    Some(reply(
        String::new(),
        format!(
            "task-add: refused - nothing written, no id taken: {} is held by {}, briefed as {kind}: {why}, so an id filed here reaches no other tree (464 T173). Put it in your report's CANDIDATES as `NOT filed: <this line>`, then its title; the session files it from the coordinator's tree {}: make task-add F={number} KIND=<kind>/<domain> TITLE=\"{}\"\n",
            root.display(),
            t.holder(),
            Layout::from_common(&p.common).coordinator().display(),
            title.replace('"', "'")
        ),
        2,
    ))
}
