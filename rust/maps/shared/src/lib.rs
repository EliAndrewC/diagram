// What several of the map project's programs read alike, one reader a rule: the parked stages (`parked`), the research switch (`switches`),
// the answers an open research box may carry (`research_boxes`) and the mark of a running queue of page sessions (`page_queue`).
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

pub mod page_queue;
pub mod parked;
pub mod research_boxes;
pub mod switches;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
