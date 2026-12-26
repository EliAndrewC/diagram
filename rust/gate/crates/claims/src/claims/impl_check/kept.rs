// The claims of a clean checkout, kept for the next commit that would read the same. A filing asks the closing check of the commit
// `staging` would take and again of each commit tried for `develop`, and those tried differ under `specs/` alone. A reading is some
// 1.6 billion instructions, 0.3 to 0.5 s of a filing (2026-12-26).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use super::{citing, history, Cites};

thread_local! {
    // The last claims read, by the ids of what they were read from ([`read_from`]). Those ids name every byte, so nothing makes it stale.
    // PROCESS: NONE
    static LAST: RefCell<Option<(String, Rc<Cites>)>> = const { RefCell::new(None) };
}

// [`citing`] at `root`, a clean checkout of its HEAD.
pub(super) fn cites(root: &Path) -> Result<Rc<Cites>, String> {
    let from = read_from(root);
    if let Some((at, kept)) = LAST.with_borrow(Clone::clone) {
        if from.as_ref() == Some(&at) {
            return Ok(kept);
        }
    }
    let found = Rc::new(citing(root)?);
    if let Some(from) = from {
        LAST.set(Some((from, Rc::clone(&found))));
    }
    Ok(found)
}

// The id of everything at the top of `root`'s HEAD but `specs/`, which no claim is read from. None where git gives none, and in a landing,
// whose reading goes through the index's history too (`claims/landing.rs`).
fn read_from(root: &Path) -> Option<String> {
    if l7r_gate_core::build::landing() {
        return None;
    }
    let said = history::asked(root, &["ls-tree", "HEAD"])?;
    let rows = said.lines().filter(|l| !l.ends_with("\tspecs"));
    Some(rows.collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests;
