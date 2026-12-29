// The land crate's doors for the lane crate's flow test, which runs the real hand-in and the real landing as `make builder-done` and
// the lane's `make land` run them. Their variables come from the caller, because a test that runs beside others cannot set the
// process's environment.

use std::path::Path;

use karo_gate_core::Reply;
use karo_text::env::Rooted;

use karo_gate_land_hand_in::hand_in;
use karo_gate_land_run::{finish, main_held, HandHold, NoHold};

// `karo-gate land --hand-in <tasks> <feature>`, `args` the two after `--hand-in` and its variables (`MSG`, `GUARD`, `ALSO`, ...) read
// from `var`.
#[must_use]
pub fn hand_in_with(args: &[String], cwd: &Path, var: &dyn Fn(&str) -> String) -> Reply {
    hand_in_held(args, cwd, var, &NoHold)
}

// [`hand_in_with`], a repair's moot answered through `hold`.
#[must_use]
pub fn hand_in_held(
    args: &[String],
    cwd: &Path,
    var: &dyn Fn(&str) -> String,
    hold: &dyn HandHold,
) -> Reply {
    hand_in::cli_held(args, cwd, var, hold)
}

// `karo-gate land <feature> "<tasks>"` as the lane's `make land` runs it in its tree. `args` and `note` are the lane's `F=`, `T=` and
// `NOTE=`, `vars` the variables its environment sets (`KARO_LANE_BATCH`, `SPECIFY_FEATURE`, ...), and `scripts` the folder of its
// tools. No TERM handler is installed and no hold is placed.
#[must_use]
pub fn land_with(
    args: &[String],
    cwd: &Path,
    note: &str,
    vars: &[(&str, &str)],
    scripts: &Path,
) -> Reply {
    let tools = |_: &Path| scripts.to_path_buf();
    let base = Rooted::with(cwd, vars);
    finish(
        main_held(args, cwd, note, (&tools, &|| {}), &base, &NoHold),
        cwd,
    )
}
