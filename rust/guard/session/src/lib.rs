// The guards on the session's own conduct: the coordinator, its dispatches (briefs, models, shared prompts, workflows) and the
// reviews. The guards on builders and on the questions are in the crates `builders` and `questions`. `l7r_guard` holds every
// guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
