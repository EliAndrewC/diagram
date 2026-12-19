// WHERE AN ATTEMPT RAN, READ (491 T12, plan D1's reader): the lane's tree and the clones its event log names, each as given and in
// its canonical form - the file calls the attribution (`crate::attribute`) once made itself, which now reads only this description.
// WHY the canonical forms: an event's `clone` and the runner's tree can name one directory by two paths (a symlink on the way), and
// a red of the lane's own tree is told from another tree's by the directory, not the spelling.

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

// A path's canonical form where it has one, else itself.
fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

#[cfg(test)]
mod tests;
