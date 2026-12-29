// The shared tools looked at as `develop` moves: `bash <clone>/scripts/hooks/lib/tool-source.sh check <clone>`, its `tools_check`, which
// starts, detached and where it is owed, the refresh of `develop`'s tools; it does nothing off the staged tiers. The correctness tier
// calls it (`tools` in `rust/gate/crates/lane_tier/src/snapshot.rs`). A move of `staging` starts no build: a tree there that needs a tool
// builds it, and the tool store hands it on.

use std::path::Path;
use std::process::{Command, Stdio};

// The script, from the clone's root.
const SCRIPT: &str = "scripts/hooks/lib/tool-source.sh";

// The look started in the clone of `common`, waited on only for the script's own return (it detaches the builds). A script missing or
// failing stops nothing, since the next gate call starts the look. The script is the clone's own copy, never a tier's tree's, which the
// next snapshot would check out under a running bash; in a project with none of our scripts, the running build's, which starts what that
// project's own programs are owed. "The clone" is the layout resolver's switch home, the tree whose
// `.settings/switches.toml` `tools_check` reads, never the main checkout.
pub fn check(common: &Path) {
    let clone = &karo_text::layout::Layout::from_common(common).switch_home();
    let _ = Command::new("bash")
        .arg(karo_os::kept_build::script(clone, SCRIPT))
        .arg("check")
        .arg(clone)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests;
