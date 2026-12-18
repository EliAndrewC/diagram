// What wakes the session (494 T35, split from `l7r_gate_lane`): `make lane-wait` ([`wake`]) and the coordinator's watchdog
// ([`watchdog`]).

pub mod wake;
pub mod watchdog;

use l7r_gate_lane_base::{
    ask, batch_ref, git, hold, lines, locks, log, repairs, supervised, tier, waiting,
};
use l7r_gate_lane_dispatch::{dispatch, moves, offer};
