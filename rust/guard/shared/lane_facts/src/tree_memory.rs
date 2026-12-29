// The warning that a builder's tree has passed the memory one builder may take (the setting `builder-mem-gib` of `make tiers`): the
// memory sampler writes it (`measure_sampler`'s `over.rs`), and the builder's next Bash call prints it and takes it away
// (`builder_memory_hooks.rs`). It is one JSON file a crossing, named by the tree's holder, so that a builder reads its own alone:
// `{"utc", "gib", "cap", "pid", "args", "args_gib"}`, the last three the largest process's, left out where none was read.

use std::path::{Path, PathBuf};

// The setting: the GiB a builder's tree may take, 0 for no cap.
pub const CAP_GIB: &str = "builder-mem-gib";

// PROCESS: BUILDER_MEMORY_WARNED.cap_is_a_setting
// The setting's default, read where the record does not read. Its measurements: `docs/process/audits/builder-memory-cap.md`.
pub const CAP_GIB_UNREAD: usize = 3;

// Where the warnings stand, in the clone whose git common directory is `common`.
#[must_use]
pub fn dir(common: &Path) -> PathBuf {
    common.join("karo-events/samples/over-memory")
}

// PROCESS: BUILDER_MEMORY_WARNED.own_builder_alone
// The warning's file for the tree `holder` holds (`501 T24`, as `builder_pool::Tree::holder` names it).
#[must_use]
pub fn file(common: &Path, holder: &str) -> PathBuf {
    dir(common).join(named(holder))
}

// The name of a file kept for the tree `holder` holds.
pub(crate) fn named(holder: &str) -> String {
    let name: String = holder
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("{name}.json")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{file, CAP_GIB, CAP_GIB_UNREAD};

    // Asserts BUILDER_MEMORY_WARNED.own_builder_alone.
    #[test]
    fn a_warning_is_named_by_its_tree_s_holder() {
        assert_eq!(
            file(Path::new("/c/.git"), "500 T97,501:T91"),
            Path::new("/c/.git/karo-events/samples/over-memory/500-T97-501-T91.json")
        );
    }

    // Asserts BUILDER_MEMORY_WARNED.cap_is_a_setting.
    // Would catch the default moved in one place alone.
    #[test]
    fn the_default_is_the_built_in_row_s() {
        let rows: serde_json::Value =
            serde_json::from_str(include_str!("knobs/built_in.json")).unwrap();
        assert_eq!(rows[CAP_GIB]["default"], CAP_GIB_UNREAD.to_string());
    }
}
