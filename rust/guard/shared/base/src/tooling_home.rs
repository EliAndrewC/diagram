// GUARD_EDIT_OK: feature 496 T20 - removing an operation: the old home's fallback, its links and the move by exchange
// THE TOOLING'S HOME, `.tooling/` (feature 496 T17, plan D7; spec FR-009, FR-010): where the mirror's shared state stands - the number
// ledgers and their locks, the source archive, the caches - and where each tree keeps our templates, `affects.json` and its pointer at
// the active feature. Every reader and writer of one of those names asks [`path`], so two takers of a number meet at one file. The
// state stood in `.specify/` until 496 T19 moved it; T20 ended that path, so a name that stands nowhere is made here.

use std::path::{Path, PathBuf};

pub const HOME: &str = ".tooling";

// Where `name` of `root`'s tooling state stands.
#[must_use]
pub fn path(root: &Path, name: &str) -> PathBuf {
    root.join(HOME).join(name)
}

// Where `root`'s pointer at its active feature, `feature.json`, stands.
#[must_use]
pub fn pointer(root: &Path) -> PathBuf {
    path(root, "feature.json")
}

// `text` written as `root`'s pointer.
//
// # Errors
// A home or the pointer that cannot be written.
pub fn point(root: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(root.join(HOME))?;
    std::fs::write(pointer(root), text)
}

#[cfg(test)]
mod tests;
