// Git's large-tree settings on the clone: set in the clone's own config, which every pool tree, a linked worktree of it, reads too, so
// each handout, warm or cold, leaves the clone and every tree with them. Each is written only where the clone does not already say so.
//
// The untracked cache halves a `git status` of a pool tree, from about 65 ms to about 31. The no-commit apply's own questions, of the
// index and of named paths, gain nothing, since none reads untracked files. `core.fsmonitor` is not set: this container's git does not
// support it, and where a git did, every pool tree would run a watcher of its own.

use std::path::Path;

use crate::git;

// Each setting, and the value it is set to: `feature.manyFiles` (an index version 4 for a new index, its hash skipped on write, the
// untracked cache), the untracked cache by its own name, which the first already turns on: redundant, and kept explicit; and the hash
// written after all. By that hash alone a `git status` sees that the index was changed since it read it. Without it, the status writes
// its old copy back over a commit made meanwhile, and the next filing finds an earlier version of a file staged (S2024).
pub(super) const SETTINGS: [(&str, &str); 3] = [
    ("feature.manyFiles", "true"),
    ("core.untrackedCache", "true"),
    ("index.skipHash", "false"),
];

// Every setting of [`SETTINGS`] the clone's config does not already hold, written there; a write that fails is left to the next handout,
// since a handout never fails on a speed setting.
pub fn set(clone: &Path) {
    for (key, value) in SETTINGS {
        if owed(
            crate::git_out(clone, &["config", "--local", "--get", key]),
            value,
        ) {
            let _ = git(clone, &["config", "--local", key, value]);
        }
    }
}

// Is `value` owed a write, by the `git config --get` run that read the setting. Where git did not start (its tries spent,
// `karo_os::spawn`) nothing is known of the setting, so it is left to the next handout, as a failed write is.
pub fn owed(read: std::io::Result<std::process::Output>, value: &str) -> bool {
    read.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() != value)
}
