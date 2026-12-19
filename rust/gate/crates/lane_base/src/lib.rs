// What every lane crate reads (494 T35, split from `l7r_gate_lane` by its module graph): the lane's log and its repairs, the runners'
// locks and the tree's, a standing hold, the names and counts on a batch's lines, a red's attribution, and the round arbiter's ruling.
// Nothing here starts, gates or lands anything, and it names no other lane crate, so an edit of a piece above it never rebuilds it.

pub mod arena;
pub mod ask;
pub mod attribute;
pub mod batch_ref;
pub mod bisect;
pub mod check_lock;
pub mod clone_of;
pub mod gate;
pub mod git;
pub mod hold;
pub mod lines;
pub mod locks;
pub mod log;
pub mod place;
pub mod probe;
pub mod repairs;
pub mod ruling;
pub mod supervised;
pub mod tier;
pub mod tree_lock;
pub mod tripwire;
pub mod waiting;
