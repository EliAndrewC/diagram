// What one computation's fingerprints read of the record in the working tree, each page read and folded once: many pop-ups cite the same
// page, and reading it again for each of them took most of `make record-owed`'s processor time. It is held by the computation and passed
// down, as [`super::super::delta::Delta`] is, never kept between computations.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use l7r_gate_registry::items::Pages;

use super::super::repo::{read_universal, Fail};
use super::{page_words, refs, Modal};

// The reads of the tree at `root`.
pub struct Reads {
    pub root: PathBuf,
    // The item tags of the questions' pages, from which the Guesses references are filled.
    pub tags: Pages,
    words: HashMap<String, String>,
}

impl Reads {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            tags: Pages::default(),
            words: HashMap::new(),
        }
    }

    // The item each of `m`'s Guesses references names in the tree now.
    pub fn tagged(&mut self, m: &Modal) -> refs::Tagged {
        refs::tagged_now(
            &mut self.tags,
            &self.root,
            &refs::references(m.tag("Guesses")),
        )
    }

    // Each file's words for a fingerprint (`page_words`), empty where it is missing.
    //
    // # Errors
    //
    // Where a file cannot be read: the error says which and why.
    pub fn page_words(&mut self, files: &[String]) -> Result<Vec<String>, Fail> {
        files
            .iter()
            .map(|f| {
                if let Some(words) = self.words.get(f) {
                    return Ok(words.clone());
                }
                let text = read_universal(&self.root.join(f))?;
                let words = text.map_or_else(String::new, |t| page_words(&t));
                self.words.insert(f.clone(), words.clone());
                Ok(words)
            })
            .collect()
    }
}
