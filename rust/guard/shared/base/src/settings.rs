// A settings record that is missing from a tree of this project. One build reads another tree's records: the hook's gate reads the
// switch that suspends the coordinator's step-back, the lane's runner its switch record (`Layout::switch_home`). Each reads a path
// that its own sources fix, so where a tree's layout has moved a record, a build made before the move finds no file. Read as never
// set, that is a wrong answer with nothing said: the step-back, which refuses dispatches once a feature's hour is up, goes on
// refusing though it was suspended, and the runner works from a setting's built-in value, not the one set.
//
// Every tree of this project tracks its records, so a record missing from one is never "unset": its layout moved it past the build
// reading it, or it was deleted. [`missing`] says which file, where, and from which build, for each reader to refuse with or lead
// its answer with. A tree of this project is one holding [`PROJECT_MARK`], the manifest these tools are built from; a test's
// scratch world holds none, and a record missing there still reads as unset.
//
// Before the step-back refuses because its switch is missing, it asks the judged tree's own build where one is already built
// (`own_build_suspends` in the gate's `reviews/checkpoint.rs`); it never builds one in a dispatch hook. The runner is one process
// for every tree, and says the cause alone.

use std::path::Path;

// The file that marks a tree of this project: the workspace manifest every build of its tools is made from.
pub const PROJECT_MARK: &str = "rust/Cargo.toml";

// Why `root`'s record `rel` cannot be read as unset: `root` is a tree of this project and the record is not in it. `None` where it
// is there, or `root` is no tree of this project.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
#[must_use]
pub fn missing(root: &Path, rel: &str) -> Option<String> {
    if root.join(rel).exists() || !root.join(PROJECT_MARK).is_file() {
        return None;
    }
    let build = std::env::current_exe().unwrap_or_default();
    let tree = root.display();
    Some(format!(
        "{} is missing: deleted (git -C {tree} checkout HEAD -- {rel}), or moved by the tree's layout, this build ({}) being older than \
         the move (build develop's tools again: bash {tree}/scripts/hooks/lib/tool-source.sh wait \
         \"$(dirname \"$(git -C {tree} rev-parse --path-format=absolute --git-common-dir)\")\")",
        root.join(rel).display(),
        build.display()
    ))
}

#[cfg(test)]
mod tests;
