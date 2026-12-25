// Whether an ejection's change is one that `develop`'s tip holds, for `eject` to fix it on top and revert nothing.

use std::path::Path;

use super::super::branches::{self, short};
use super::super::unfinished::git;
use super::Ejection;

// An eject never reverts on `staging` what `develop` holds. On any branch but `develop` itself, a change in `develop`'s history is
// fixed on top (`on_top`): this returns the cause and the one stop for that. None where `develop` lacks the change or there is no
// `develop`. A revert on `staging` of what `develop` holds would turn every snapshot of the correctness tier red in `reverts-develop`,
// and hold `develop` where it stands until a repair put the change back.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead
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
