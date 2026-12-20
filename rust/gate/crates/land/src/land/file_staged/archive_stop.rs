// A FILING'S MERGE STOPPED ON AN ARCHIVE (477 T451): where the merge of the clone's HEAD onto `staging` stops on a path under
// `specs/<feature>/archive/`, the stop names the archive's route - `git merge --abort` where a merge is begun in the clone, then
// `make archive-split F=<feature>` - never "merge it by hand". WHY: the session's hand merges of 477's archive on 2026-12-12
// renumbered parts and left an `index.json` that was not JSON in a merge base, and with a fast-forward filing stopped the
// correctness runner twice; the coordinator guard refuses such a write in a merge (`coordinator_hooks/archive_merge.rs`).

use std::path::Path;

use super::STAGING;

// The feature number of the first of `stops` (each a path, then what stopped it) that lies under a feature's `archive/`.
pub(super) fn feature(stops: &[String]) -> Option<String> {
    stops.iter().find_map(|s| {
        let path = s.split_whitespace().next().unwrap_or_default();
        // a feature's archive, either layout (498 T03)
        let (dir, file) = l7r_gate_core::spec_dir::feature_of(path)?;
        let under = file.strip_prefix("archive/").is_some_and(|r| !r.is_empty());
        under.then(|| dir.split('-').next().unwrap_or_default().to_owned())
    })
}

// What a stop on `stops` tells the session to do in `clone`, to its end: the archive's route where an archive path stopped it, else
// the hand merge; each then the filing again.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`
pub(super) fn route(stops: &[String], clone: &Path) -> String {
    let c = clone.display();
    feature(stops).map_or_else(
        || {
            format!(
                "merge it by hand in the clone (git -C {c} merge --no-edit {STAGING}, resolve, git -C {c} commit), then make \
                 file-staged again (staging takes that merge with its own tip first, 477 T433)"
            )
        },
        |f| {
            format!(
                "an archive is never merged by hand: where a merge is begun in the clone, git -C {c} merge --abort, then make \
                 archive-split F={f} there (it writes the parts and index.json whole) and commit, then make \
                 file-staged again"
            )
        },
    )
}
