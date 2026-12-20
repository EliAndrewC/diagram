// The land crate's doors for the lane crate's flow test (486 T01, T02; plan D1): the hand-in and the landing run as `make
// builder-done` and the lane's `make land` run them, their variables read from the caller, never the process's environment, which
// a parallel test cannot set. Out of `land.rs` at the 1,000-line bar (486 T02).

use std::path::Path;

use l7r_base::env::Rooted;
use l7r_gate_core::Reply;

use l7r_gate_land_hand_in::hand_in;
use l7r_gate_land_run::{finish, main_held, NoHold};

// `l7r-gate land --hand-in <tasks> <feature>` (`args` the two after `--hand-in`), its variables (`MSG`, `GUARD`, `ALSO`, ...) read
// from `var`, never the process's: the door the lane crate's flow test runs the real hand-in through, as `make builder-done` runs
// it (486 T01, plan D1; the `hand_in` module is private).
#[must_use]
pub fn hand_in_with(args: &[String], cwd: &Path, var: &dyn Fn(&str) -> String) -> Reply {
    hand_in::cli_held(args, cwd, var, &NoHold)
}

// `l7r-gate land <feature> "<tasks>"` as the lane's `make land` runs it in its tree (`args` and `note` the lane's `F=`, `T=` and
// `NOTE=`), the variables its environment sets (`L7R_LANE_BATCH`, `SPECIFY_FEATURE`, ...) read from `vars`, never the process's, and
// its tools under `scripts`: the door the lane crate's flow test runs the real landing through (486 T02, plan D1), no TERM handler
// installed and no hold placed.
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
