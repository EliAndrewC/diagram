//! GIT'S LARGE-TREE SETTINGS ON THE CLONE (462 T594): set in the clone's own config, which every pool tree, a linked worktree of it,
//! reads too - so each handout, warm or cold, leaves the clone and every tree with them, and a clone made before this has them at its
//! next handout. Each is written only where the clone does not already say so, so a handout rewrites no config it need not.
//!
//! Measured 2026-11-29 (`GIT_TRACE2_EVENT` and repeated calls, a 21,668-file pool tree at load 22-45 on 22 cores): `git status
//! --porcelain` 62-70 ms a call without the untracked cache, 30-32 ms with it (CPU 124-132 ms against 91-95); the no-commit apply's
//! questions of the index and of named paths unchanged by either (13 and 25-29 ms a call), since none of them reads untracked
//! files. `core.fsmonitor` is NOT set: this container's git (2.53) says "fsmonitor--daemon not supported on this platform", so it
//! would do nothing here, and where a git did support it every pool tree would run a watcher of its own.

use std::path::Path;

use crate::git;

/// Each setting, and the value it is set to: `feature.manyFiles` (an index version 4 for a new index, its hash skipped on write,
/// the untracked cache) and the untracked cache named on its own, as the task line names both.
pub(super) const SETTINGS: [(&str, &str); 2] = [
    ("feature.manyFiles", "true"),
    ("core.untrackedCache", "true"),
];

/// Every setting of [`SETTINGS`] the clone's config does not already hold, written there; a write that fails is left (a handout
/// never fails on a speed setting), the next handout trying again.
pub(super) fn set(clone: &Path) {
    for (key, value) in SETTINGS {
        if owed(
            crate::git_out(clone, &["config", "--local", "--get", key]),
            value,
        ) {
            let _ = git(clone, &["config", "--local", key, value]);
        }
    }
}

/// Is `value` owed a write, by the `git config --get` run that read the setting: where git did not start (its tries spent,
/// `l7r_shared::spawn`) it is left to the next handout, as a failed write is - 462 T649: it read as unset and was written again.
pub(super) fn owed(read: std::io::Result<std::process::Output>, value: &str) -> bool {
    read.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() != value)
}
