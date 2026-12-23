// THE MAP CRATES LEFT OUT WHILE THE MAP WORK IS OFF (477 T697, `l7r_lane::map_work`): a run's crates, builder-checks' built-on
// compile and a tree's pre-warm take `rust/mode_a` and `rust/phases` out where the clone's record reads `map-work` `off`, so a
// process change builds, tests, lints and covers no map code; a run that left one out says so, naming the switch.

use std::path::{Path, PathBuf};

use l7r_lane::map_work;

// Is `manifest`, a crate's `Cargo.toml` under `root`, a map crate left out by the switch read `off`?
pub(super) fn left_out(root: &Path, off: bool, manifest: &Path) -> bool {
    off && map_work::is_map_crate(&super::kept::rel_dir(manifest, root))
}

// `found` without the map crates where the map work is off at `root`, and the line saying which were left out (empty where none was).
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

// A run left no crate to `cmd`: `said`, the line of those left out, then that line (477 T718: out of `rustc.rs`, at 1,002 lines).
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
