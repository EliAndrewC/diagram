//! A SETTINGS RECORD MISSING FROM A TREE OF THIS PROJECT (feature 477 T174, T176): one build reads another tree's records - the hook's
//! gate reads the coordinator's step-back switch, the lane's runner its switch record (`Layout::switch_home`) - and each reads a path
//! its own sources fixed. When the tree's layout moves a record past the build's (484 T13 moved `dev/` to `docs/settings/`), the build
//! finds no file and read it as never set: the hook refused every dispatch with "the feature's hour is up" while the step-back stood
//! suspended (T174), and the runner batched staged hand-ins as `origin` ones with no word (T176, lane-321 onward, 2026-12-08).
//!
//! Every tree of this project tracks its records, so a record missing from one is never "unset": its layout moved it past the
//! build reading it, or it was deleted. [`missing`] says which file, where, and from which build, for each reader to refuse with or
//! lead its answer with. A tree of this project is one holding [`PROJECT_MARK`], the manifest these tools are built from; a test's
//! scratch world holds none, and a record missing there still reads as unset.
//!
//! One fix for both tasks: the one fact either lacked was that the file was gone, not off. The step-back, before it says so, asks
//! the judged tree's own build where one is already built (review f388, `reviews checkpoint`'s `own_build_suspends`), never building
//! one in a dispatch hook; the runner is one process for every tree, and says the cause alone.
// GUARD_EDIT_OK: feature 477 T174 - a new operation, the missing-record check the tiers' reading and the step-back's share

use std::path::Path;

/// The file that marks a tree of this project: the workspace manifest every build of its tools is made from.
pub const PROJECT_MARK: &str = "rust/Cargo.toml";

/// Why `root`'s record `rel` cannot be read as unset: `root` is a tree of this project and the record is not in it. `None` where it
/// is there, or `root` is no tree of this project.
#[must_use]
pub fn missing(root: &Path, rel: &str) -> Option<String> {
    if root.join(rel).exists() || !root.join(PROJECT_MARK).is_file() {
        return None;
    }
    let build = std::env::current_exe().unwrap_or_default();
    Some(format!(
        "{} is missing, though every tree of this project tracks it: the tree's layout moved it past this build's ({}), or it was \
         deleted (git -C {} checkout HEAD -- {rel})",
        root.join(rel).display(),
        build.display(),
        root.display()
    ))
}

#[cfg(test)]
mod tests;
