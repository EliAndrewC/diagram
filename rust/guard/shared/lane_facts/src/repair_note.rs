// The word to a builder at work that its task was given a lane repair meanwhile. The correctness tier's dispatch writes it
// (`lane_dispatch`'s `builder/tier/told.rs`), and that builder's next Bash call prints it and takes it away (`builder_memory_hooks.rs`). It is
// one JSON file, named by the tree's holder: `{"utc", "marker", "repair", "brief"}`, `marker` the builder's own ([`crate::agent::ENV`]), so
// that a later builder of the same hold never reads it.

use std::path::{Path, PathBuf};

// The note's file for the tree `holder` holds, in the clone whose git common directory is `common`.
#[must_use]
pub fn file(common: &Path, holder: &str) -> PathBuf {
    karo_text::names::lane_dir(common)
        .join("told")
        .join(crate::tree_memory::named(holder))
}

#[cfg(test)]
mod tests {
    // Asserts REPAIR_TREE_AT_ITS_REF.told_at_next_call.
    // Would catch one holder's note read as another's.
    #[test]
    fn a_note_is_named_by_its_tree_s_holder() {
        assert_eq!(
            super::file(std::path::Path::new("/c/.git"), "529 T01"),
            std::path::Path::new("/c/.git/karo-lane/told/529-T01.json")
        );
    }
}
