// THE CORRECTNESS TIER (494 T35, split from `l7r_gate_lane`): a snapshot of `staging` checked and `develop` moved to it
// ([`snapshot`]), a commit carried past on a ruling ([`tier_carry`]), and the knobs of the three branches with the
// switch between them ([`tiers`]).

pub mod snapshot;
pub mod tier_carry;
pub mod tiers;

use l7r_gate_lane_base::{
    ask, attribute, bisect, check_lock, git, hold, locks, log, place, repairs, ruling, tier,
    tripwire,
};
use l7r_gate_lane_dispatch::{dispatch, moot, review};
