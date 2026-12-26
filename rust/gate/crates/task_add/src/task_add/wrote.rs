// WHAT A FILING WROTE: the exact text it put into each file. The lane's `review/own.rs`, which commits a filing for the tier
// review's carry or in the coordinator's tree, commits this alone on that tree's HEAD, and leaves another writer's edits of the
// same files.

use std::path::PathBuf;

// One file a filing made or changed whole, and not by an insertion: its path and its text before and after, None where it was or is
// no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub path: PathBuf,
    pub before: Option<String>,
    pub after: Option<String>,
}

// What a filing wrote: each whole file, which is a task's own, filed or with a note put in it, and each text put into a
// file, which no filing does any more (F498.T44 takes `inserted` out). A refused filing's text may still stand here, so a caller reads the reply's code first.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Wrote {
    pub inserted: Vec<(PathBuf, String)>,
    pub moved: Vec<Moved>,
}
