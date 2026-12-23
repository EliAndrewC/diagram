// The tooling's home, `.tooling/`: where the mirror's shared state stands - the number ledgers and their locks, the source archive, the
// caches - and where each tree keeps our templates, `affects.json` and its pointer at the active feature. The Rust code asks [`path`]
// for these names, so two takers of a number meet at one file.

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
