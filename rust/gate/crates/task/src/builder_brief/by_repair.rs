//! A LANE REPAIR BRIEFED BY `REPAIR=` ALONE (477 T108; the round arbiter's ruling ask:r329-unbriefable): with no `T=`, the brief's
//! task, feature and kind (where `KIND=` is not given) are the open entry's, as `repairs::Repair::command` prints a repair held
//! under `main`. WHY: r329, an integrate repair naming no feature whose ejected change was the `main` repair r326's hand-in, was
//! printed `T=r326 F= KIND=fix REPAIR=r329` - refused by the usage line - and `T=r326 F=477` was refused as not its brief, so no
//! route briefed it. `F=` is not read here: the Makefile gives it `SPECIFY_FEATURE` where it is left out.

use std::path::Path;

use l7r_shared::builder_queue::repairs;

use crate::builder_tree;

/// The brief's arguments, a `REPAIR=` with no `T=` filled from its open entry (the task, the feature, and the kind where none is
/// given); `args` as they are otherwise. Refused where no open entry has that id, or no pool is found.
pub(super) fn filled(args: &[String], cwd: &Path) -> Result<Vec<String>, String> {
    let arg = |i: usize| args.get(i).map_or("", |s| s.trim());
    let id = arg(9);
    if !arg(0).is_empty() || id.is_empty() {
        return Ok(args.to_vec());
    }
    let common = builder_tree::places(cwd)
        .map_err(|no| format!("builder-brief: {no}\n"))?
        .0;
    let Some(r) = repairs::open(&common).into_iter().find(|r| r.id == id) else {
        return Err(format!("builder-brief: refused - REPAIR={id} is no open repair entry of the lane: answered, superseded or never ejected. make builder-next names the open ones\n"));
    };
    let mut out = args.to_vec();
    out.resize(out.len().max(10), String::new());
    out[0] = r.tasks.join(",");
    out[1].clone_from(&r.key);
    if out[2].is_empty() {
        r.brief_kind().clone_into(&mut out[2]);
    }
    Ok(out)
}
