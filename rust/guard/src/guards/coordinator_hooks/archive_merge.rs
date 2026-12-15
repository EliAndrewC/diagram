//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` THE HAND MERGE OF AN ARCHIVE (477 T451): while a merge is in progress in the
//! coordinator's tree (`MERGE_HEAD` in its own git directory), a write under `specs/<feature>/archive/` is refused, the escape
//! and its permit passing none, and the refusal names the route: `git merge --abort`, then `make archive-split F=<feature>`.
//! WHY: the session's hand merges of 477's archive on 2026-12-12 renumbered parts and left an `index.json` that was not JSON in a
//! merge base, and with a fast-forward filing stopped the correctness runner twice; the split writes the parts and the index whole.

use std::path::Path;

use crate::shared::layout::own_git_dir;

/// The feature directory a clone path `rel` (as `held_edit` names it) is the archive of or lies in: `specs/<feature>/archive`
/// itself (477 T562: a git write naming the directory writes every part under it) or `specs/<feature>/archive/<...>`.
fn feature_of(rel: &str) -> Option<&str> {
    match rel.split('/').collect::<Vec<_>>()[..] {
        ["specs", dir, "archive", ..] => Some(dir),
        _ => None,
    }
}

/// The refusal of a write of `rel` while `clone` is merging, or None where `rel` is no archive file or no merge is in progress.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn refusal(rel: &str, clone: &Path) -> Option<String> {
    let dir = feature_of(rel)?;
    if !own_git_dir(clone).join("MERGE_HEAD").exists() {
        return None;
    }
    let feature = dir.split('-').next().unwrap_or(dir);
    Some(format!(
        "BLOCKED: {rel} - a merge is in progress in the coordinator's tree, and an archive is never merged by hand (no escape \
         passes it).\n\
         Instead:  git merge --abort, then make archive-split F={feature} (it writes the parts and index.json whole)\n"
    ))
}

/// The first of the files `paths` names that a merge in progress in `clone` holds ([`refusal`]): its clone path and refusal.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn held(paths: &[String], clone: &Path) -> Option<(String, String)> {
    paths.iter().find_map(|p| {
        let (_, rel) = super::held_edit(p, clone)?;
        refusal(&rel, clone).map(|text| (rel, text))
    })
}
