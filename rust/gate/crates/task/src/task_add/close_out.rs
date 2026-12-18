// A CLOSE-OUT'S FIX ROUND HELD FROM THE RUN LIST (490 T62): `make task-add CLOSE_OUT=T<n>` (`TASK_CLOSE_OUT`), given by the saved
// close-out workflow (`.claude/workflows/close-out.js`), holds the round as it is filed, whatever stands - a run list, the pause,
// none - in `make pool-hold`'s hold, and the close-out's own brief lifts it as it takes the tree (`crate::pool_hold::go`). WHY: the
// session's own tooling filing joins the run list to be worked at once (477 T464), so the lane's runner briefed 490 T02's round
// (490 T61, 2026-12-18) before the close-out's next command did; its brief was refused `being briefed by the lane's runner` and the
// close-out stopped at step 1. A task the list never named is no pick of the runner's, so there is nothing to race.

use std::path::Path;

use l7r_shared::pool_hold;

use super::{strip, Env};

// The round `tid` of feature `number` held at `utc` under the git common directory `common` for the close-out `env` names: its
// line; none where it names none, an ordinary filing.
//
// # Errors
// The hold file's path and the write's error, where it cannot be written.
pub(super) fn held(
    common: &Path,
    (number, tid): (&str, &str),
    utc: &str,
    env: Env,
) -> Result<Option<String>, String> {
    let given = env("TASK_CLOSE_OUT").unwrap_or_default();
    let close = strip(&given);
    if close.is_empty() {
        return Ok(None);
    }
    let name = format!("{number} {tid}");
    let why = format!("{close}'s close-out fix round, briefed by the close-out itself");
    pool_hold::set(common, std::slice::from_ref(&name), &why, utc)?;
    Ok(Some(format!("task-add: {name} is held from the run list for {close}'s close-out, whose brief takes it - make builder-brief T={tid} F={number} KIND=fix CLOSE_OUT={close}\n")))
}
