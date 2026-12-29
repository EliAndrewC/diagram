// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`
// `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`, the hand merge of an archive: while a merge is in progress in the coordinator's
// tree (`MERGE_HEAD` in its own git directory), a write under a feature's `archive/` is refused, no escape or permit passing it,
// and the refusal names the route: `git merge --abort`, then `make archive-split F=<feature>`. An archive merged by hand can end
// with its parts renumbered and an `index.json` that is not JSON, which stops the correctness runner; the split writes the parts
// and the index whole.

use std::path::Path;

use karo_text::layout::own_git_dir;

// The feature directory a clone path `rel` (as `held_edit` names it) is the archive of or lies in: `specs/open/features/<feature>/archive`
// itself, since a git write naming the directory writes every part under it, or `specs/open/features/<feature>/archive/<...>`.
fn feature_of(rel: &str) -> Option<&str> {
    let (dir, file) = karo_records::features::spec_dir::feature_of(rel)?;
    (file.split('/').next() == Some("archive")).then_some(dir)
}

// The refusal of a write of `rel` while `clone` is merging, or None where `rel` is no archive file or no merge is in progress.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`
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

// The first of the files `paths` names that a merge in progress in `clone` holds ([`refusal`]): its clone path and refusal.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`
pub(super) fn held(paths: &[String], clone: &Path) -> Option<(String, String)> {
    paths.iter().find_map(|p| {
        let (_, rel) = super::held_edit(p, clone)?;
        refusal(&rel, clone).map(|text| (rel, text))
    })
}
