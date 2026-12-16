// WHAT A FILING WROTE (477 T132, 484 T62): its own box and section, each the exact text put into its file. The tier review's carry
// (`lane`'s `review/own.rs`) commits these alone on the coordinator's tree's HEAD (lane-345's tier review, finding f417). Since 477
// T588 a filing makes no archive move and no roll-over - the writer onto `staging` makes them after its merge - so `moved` is empty
// from a filing; the carry still lays any it is handed.

use std::path::PathBuf;

// One record the archive step changed: its path, its text before and after the step, None where it was or is no file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub path: PathBuf,
    pub before: Option<String>,
    pub after: Option<String>,
}

// What a filing wrote: each text it put into a file (its box, its section; none for a refused filing) and each record an archive step
// changed (none from a filing since 477 T588).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Wrote {
    pub inserted: Vec<(PathBuf, String)>,
    pub moved: Vec<Moved>,
}
