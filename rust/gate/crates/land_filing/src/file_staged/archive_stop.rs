// Where the replay of the clone's commits onto `staging` stops on a path under `specs/open/features/<feature>/archive/`, the stop names the archive's
// own route: `git merge --abort` where a merge is begun in the clone, then `make archive-split F=<feature>`. An archive merged by hand can
// come out with parts renumbered and an `index.json` that is not JSON, which then stops the correctness runner; the coordinator guard
// refuses such a write in a merge (`coordinator_hooks/archive_merge.rs`).

use std::path::Path;

use super::STAGING;

// The feature number of the first of `stops` (each a path, then what stopped it) that lies under a feature's `archive/`.
pub fn feature(stops: &[String]) -> Option<String> {
    stops.iter().find_map(|s| {
        let path = s.split_whitespace().next().unwrap_or_default();
        // a feature's archive, in either layout of `specs/`
        let (dir, file) = karo_gate_core::spec_dir::feature_of(path)?;
        let under = file.strip_prefix("archive/").is_some_and(|r| !r.is_empty());
        under.then(|| dir.split('-').next().unwrap_or_default().to_owned())
    })
}

// What a stop on `stops` tells the session to do in `clone`, to its end: the archive's route where an archive path stopped it, else
// the hand merge; each then the filing again.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.archive_merge`
pub fn route(stops: &[String], clone: &Path) -> String {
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
