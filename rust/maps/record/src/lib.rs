// The research record's own files, read and written by the map project's guards in their own process and by its research crates: the
// blocked sites, the sources consulted, what was tried for each source, the amounts of money passed over, a page's words, and the units a
// check is owed on.
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

pub mod attempts;
pub mod backfill_parts;
pub mod blocked;
pub mod consulted;
pub mod pages;
pub mod units;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
