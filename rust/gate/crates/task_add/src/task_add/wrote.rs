// WHAT A FILING WROTE: each file it made or changed, with its whole text before and after. The lane's `review/own.rs`, which commits a
// filing for the tier review's carry or in the coordinator's tree, commits that change alone on that tree's HEAD, and leaves another
// writer's edits of the same files.

use std::path::PathBuf;

// One file a filing made or changed: its path and its text before and after, None where it was or is no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub path: PathBuf,
    pub before: Option<String>,
    pub after: Option<String>,
}

// What a filing wrote: each file, which is a task's own, filed or with a note put in it. A refused filing's change may still stand
// here, so a caller reads the reply's code first.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Wrote {
    pub moved: Vec<Moved>,
}
