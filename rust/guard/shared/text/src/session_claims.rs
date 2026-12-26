// The session claim map: a directory in the main checkout holding one file a session, named by the session's id, its text the tree
// the session works in. The clone-sync guard writes it; the session, the stall watchdog and the pages runner read it, all by the
// paths here. `scripts/hooks/lib/failed-open-log.sh`, which runs where no binary does, spells the same two paths, held by a test.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// The map, under the main checkout: where every claim is written.
pub const DIR: &str = ".tooling/session-claims";

// Where the map stood until 503 T53. A session alive at the move has its claim only here until its next write, so a file absent
// from [`DIR`] is read here.
pub const OLD_DIR: &str = ".clones/.session-clones";

// The directory a claim is written in.
#[must_use]
pub fn dir(main: &Path) -> PathBuf {
    main.join(DIR)
}

// The file `name` of the map to read: the map's own, or the old place's where the map has none. Where neither stands, the map's.
#[must_use]
pub fn file(main: &Path, name: &str) -> PathBuf {
    let new = dir(main).join(name);
    let old = main.join(OLD_DIR).join(name);
    if !new.exists() && old.exists() {
        old
    } else {
        new
    }
}

// Every entry of the map, and each of the old place's that the map holds none of that name for.
#[must_use]
pub fn files(main: &Path) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    [dir(main), main.join(OLD_DIR)]
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| seen.insert(e.file_name()))
        .map(|e| e.path())
        .collect()
}

#[cfg(test)]
mod tests;
