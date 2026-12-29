// The main checkout, `/karo`, brought to `develop` each time `develop` moves: `<clone>/scripts/sync-with-main.sh follow`, run in the
// coordinator's tree. The script starts its render runner detached and returns, so promotion waits on neither the move nor the maps; the
// runner takes the lock a render holds, moves a checkout whose tracked files are clean, and says in `.render-sync.status` why one stood.
// Off the staged tiers it does nothing.
//
// PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop

use std::path::Path;
use std::process::{Command, Stdio};

// The script, from the clone's root.
const SCRIPT: &str = "scripts/sync-with-main.sh";

// The checkout of `common` set to follow `develop`. A script missing or failing stops nothing: the next promotion or sync asks again. The
// script is the coordinator's own copy, else the running build's, which finds its tree by where it runs, as [`karo_gate_land_base::tools_look::check`]'s is, never the tier's tree's.
pub fn follow(common: &Path) {
    let clone = &karo_text::layout::Layout::from_common(common).coordinator();
    let _ = Command::new("bash")
        .arg(karo_os::kept_build::script(clone, SCRIPT))
        .arg("follow")
        .current_dir(clone)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests;
