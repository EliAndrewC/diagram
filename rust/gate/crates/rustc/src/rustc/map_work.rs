// THE MAP CRATES LEFT OUT WHILE THE MAP WORK IS OFF (`l7r_lane::map_work`): where the clone's record reads `map-work` `off`, a run's
// crates and the compile of the crates built on a change leave `rust/building_maps` and `rust/phases` out, so that a
// process change builds, tests, lints and covers no map code. A run that left one out says so, naming the switch.

use std::path::{Path, PathBuf};

use l7r_lane::map_work;

// Is `manifest`, a crate's `Cargo.toml` under `root`, a map crate left out by the switch read `off`?
pub(super) fn left_out(root: &Path, off: bool, manifest: &Path) -> bool {
    off && map_work::is_map_crate(&super::kept::rel_dir(manifest, root))
}

// `found` without the map crates where the map work is off at `root`, and the line saying which were left out (empty where none was).
//
// PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out
// PROCESS: HELD_CODE_LEFT_UNCHECKED.held_code_left_out
pub(super) fn kept(root: &Path, found: Vec<PathBuf>) -> (Vec<PathBuf>, String) {
    let off = map_work::off_at(root);
    let (out, kept): (Vec<PathBuf>, Vec<PathBuf>) =
        found.into_iter().partition(|m| left_out(root, off, m));
    if out.is_empty() {
        return (kept, String::new());
    }
    let names: Vec<String> = out
        .iter()
        .map(|m| {
            super::kept::rel_dir(m, root)
                .trim_end_matches('/')
                .to_owned()
        })
        .collect();
    let line = map_work::skipped(&format!("the Rust checks of {}", names.join(", ")));
    (kept, format!("rust-checks: {line}\n"))
}

// The reply of a run left with no crate to `cmd`: `said`, the line of those left out, then that there is nothing to do.
pub(super) fn nothing(said: &str, cmd: &str) -> crate::Reply {
    crate::Reply {
        stdout: format!(
            "{said}rust-checks: no Rust crate under {}/ - nothing to {cmd}\n",
            l7r_gate_rustc_base::CRATES
        ),
        stderr: String::new(),
        code: 0,
    }
}
