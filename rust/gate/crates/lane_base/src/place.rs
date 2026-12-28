// Where an attempt ran, read from the disk once: the lane's tree and the clones its event log names, each as given and in its
// canonical form. The attribution ([`crate::attribute`]) then reads this description, and asks the disk itself only which of the
// paths a failing test names are the tree's (`attribute/named.rs`). The canonical forms are needed because an event's `clone` and
// the runner's tree can name one directory by two paths (a symlink on the way), and a red of the lane's own tree is told from
// another tree's by the directory, not the spelling.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

// The tree an attempt ran in and the clones of the events it is read against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    // The tree as the runner names it.
    pub tree: PathBuf,
    // Its canonical form.
    pub canon: PathBuf,
    // The canonical form of each clone the events name, by the name they give it; one not here is read as named.
    pub clones: BTreeMap<String, PathBuf>,
}

impl Place {
    // The place read from the disk: `tree` and each clone `events`' Phase lines name made canonical, each distinct clone once.
    #[must_use]
    pub fn read(tree: &Path, events: &[Value]) -> Self {
        let mut clones = BTreeMap::new();
        for clone in events
            .iter()
            .filter(|e| e["ev"] == "Phase")
            .filter_map(|e| e["clone"].as_str())
        {
            if !clones.contains_key(clone) {
                clones.insert(clone.to_owned(), canon(Path::new(clone)));
            }
        }
        Self {
            tree: tree.to_path_buf(),
            canon: canon(tree),
            clones,
        }
    }

    // Whether the clone an event names is this tree.
    #[must_use]
    pub fn is(&self, clone: &str) -> bool {
        self.clones
            .get(clone)
            .map_or(Path::new(clone), PathBuf::as_path)
            == self.canon
    }

    // The tree's two spellings, as given and canonical: what a path the output names is read from.
    #[must_use]
    pub fn roots(&self) -> [PathBuf; 2] {
        [self.tree.clone(), self.canon.clone()]
    }
}

// The crate that holds `path`, both from the root of `tree`: the nearest directory above it whose `Cargo.toml` is a `[package]`, which
// the workspace's manifest at `rust/` is not. None where no directory above it is one.
#[must_use]
pub fn package_of(tree: &Path, path: &str) -> Option<String> {
    Path::new(path)
        .ancestors()
        .skip(1)
        .filter(|a| !a.as_os_str().is_empty())
        .find(|a| {
            std::fs::read_to_string(tree.join(a).join("Cargo.toml"))
                .is_ok_and(|m| m.lines().any(|l| l.trim() == "[package]"))
        })
        .map(|a| a.to_string_lossy().into_owned())
}

// A path's canonical form where it has one, else itself.
fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

#[cfg(test)]
mod tests;
