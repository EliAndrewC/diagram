// THE CHANGE `develop` HOLDS (477 T644), split from `eject_revert.rs` at the 1,000-line bar: whether an ejection's change is one
// `develop`'s tip holds, so `eject` fixes it on top and reverts nothing.

use std::path::Path;

use super::super::branches::{self, short};
use super::super::unfinished::git;
use super::Ejection;

// AN EJECT NEVER REVERTS ON `staging` WHAT `develop` HOLDS (477 T644, the module's doc): on any branch but `develop` itself, a
// change `develop`'s tip holds is fixed on top (`on_top`) - its cause and its one stop - and none where `develop` lacks it or
// there is no `develop`. WHY: twice on 2026-12-16 (lane-537's 78ebfef2f3 of 485 T141, lane-554's c777b03d6a of 477 T620) the
// landing tier's revert on `staging` of a change `develop` had taken held every correctness-tier snapshot red in `reverts-develop`
// until a repair (r565, r576) put it back; 61 of the 136 ejects reverting on `staging` from 2026-12-01 to 12-16 were the landing
// tier's, every one of a change `develop` held, 5 of them read as such a hold since that check (477 T481).
pub(super) fn develop_holds(
    tree: &Path,
    e: &Ejection,
) -> Result<Option<(&'static str, Vec<String>)>, String> {
    if e.branch == branches::DEVELOP {
        return Ok(None);
    }
    let Some(d) = branches::tip(tree, branches::DEVELOP)? else {
        return Ok(None);
    };
    if git(tree, &["merge-base", "--is-ancestor", &e.change, &d])?.0 != 0 {
        return Ok(None);
    }
    let stop = format!(
        "{} (develop holds it - an eject never reverts on staging what develop holds)",
        short(&e.change)
    );
    Ok(Some(("develop holds the change", vec![stop])))
}
