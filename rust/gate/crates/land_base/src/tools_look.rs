// The shared tools looked at as a branch moves: `bash <clone>/scripts/hooks/lib/tool-source.sh check <clone>`, its `tools_check`, which
// starts, detached and where it is owed, the build of `staging`'s new tip into the tool store and the kept builds and the refresh of
// `develop`'s; it does nothing off the staged tiers.
//
// Were the look started by the next gate call alone, it would come late or not at all, and a tree standing at the new tip would build
// its own `l7r-gate` for minutes. `staging`'s one mover, [`super::branches::advance`], starts it here; the correctness tier does for
// `develop` (`tools` in `rust/gate/crates/lane_tier/src/snapshot.rs`).

use std::path::Path;
use std::process::{Command, Stdio};

use super::branches::STAGING;

// The script, from the clone's root.
const SCRIPT: &str = "scripts/hooks/lib/tool-source.sh";
// In a test build, the file under the common directory that says the fixture's script is a stand-in to be run ([`runs_here`]).
pub const STAND_IN: &str = "tools-look-stand-in";

// The look started in the clone of `common`, waited on only for the script's own return (it detaches the builds). A script missing or
// failing stops nothing, since the next gate call starts the look. The script is the clone's own copy, never a tier's tree's, which the
// next snapshot would check out under a running bash. "The clone" is the layout resolver's switch home, the tree whose
// `docs/settings/switches.json` `tools_check` reads, never the main checkout.
pub fn check(common: &Path) {
    let clone = &l7r_base::layout::Layout::from_common(common).switch_home();
    let _ = Command::new("bash")
        .arg(clone.join(SCRIPT))
        .arg("check")
        .arg(clone)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

// After a swap of `name` in `root`'s repository: [`check`] where it is `staging` and this process [`runs_here`]. Never fails the swap.
pub fn after_swap(root: &Path, name: &str) {
    if name != STAGING {
        return;
    }
    let exe = std::env::current_exe().unwrap_or_default();
    if let Some(common) = l7r_base::layout::common_dir(root).filter(|c| runs_here(&exe, c)) {
        check(&common);
    }
}

// Whether `exe` starts the look: the gate or an area's program of it (`l7r-gate-land`), so a test binary that moves a fixture's
// `staging` never sets the machine's own tools building - but where that fixture says its script is a stand-in.
fn runs_here(exe: &Path, common: &Path) -> bool {
    let stand_in = cfg!(any(test, feature = "testkit")) && common.join(STAND_IN).exists();
    let name = exe.file_name().unwrap_or_default().to_string_lossy();
    stand_in || name == "l7r-gate" || name.starts_with("l7r-gate-")
}

#[cfg(test)]
mod tests;
