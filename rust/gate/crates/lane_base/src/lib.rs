// What every lane crate reads: the lane's log and its repairs, the runners' locks and the tree's, a standing hold, the names and
// counts on a batch's lines, what a red run is red in, and the round arbiter's ruling. Nothing here starts, gates or lands
// anything, and nothing here names another lane crate, so an edit of one of those never rebuilds this one.

pub mod ask;
pub mod attribute;
pub mod batch_ref;
pub mod bisect;
pub mod check_lock;
pub mod clone_of;
pub mod drive;
pub mod gate;
pub mod git;
pub mod hold;
pub mod lines;
pub mod locks;
pub mod log;
pub mod place;
pub mod probe;
pub mod program;
pub mod repairs;
pub mod ruling;
pub mod supervised;
pub mod tier;
pub mod tree_lock;
pub mod tripwire;
pub mod waiting;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
