// THE CHECKS' OWN REWRITES, SAID TO THE KEPT OUTPUT (489 T86, `scripts/gates/last-run.sh`): a builder's slow check keeps its output for
// the code it checked, and a check formats that code first. So where the stand-in make names a file in [`STATE`], a rewrite of the
// checks' own is made inside [`own`]: the code must still be what the file says, and the file then says what the rewrite left. A
// tree anything else moved between, a builder's edit, no longer answers to the file, and that output is not kept.

use std::process::Command;

use super::World;

// The variable naming the file, set by `last-run.sh` alone.
pub(super) const STATE: &str = "L7R_LAST_RUN_STATE";

// What `last-run.sh --state` says of the tree's code, empty where it cannot.
pub(super) fn state(world: &World) -> String {
    let script = world.root.join("scripts/gates/last-run.sh");
    let said = Command::new("bash")
        .arg(script)
        .arg("--state")
        .current_dir(&*world.root)
        .output();
    said.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// `rewrite`, a rewrite of the tree by the checks themselves, done and said (the module's header); outside a stand-in's run, only done.
pub(super) fn own<T>(world: &World, rewrite: impl FnOnce() -> T) -> T {
    let Some(file) = world.root.opt(STATE) else {
        return rewrite();
    };
    let before = std::fs::read_to_string(&file).unwrap_or_default();
    let stood = !before.trim().is_empty() && state(world) == before.trim();
    let done = rewrite();
    let now = if stood { state(world) } else { String::new() };
    let _ = std::fs::write(&file, now);
    done
}
