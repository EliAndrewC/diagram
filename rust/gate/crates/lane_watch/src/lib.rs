// What wakes the coordinating session: `make lane-wait` ([`wake`]) and the coordinator's watchdog ([`watchdog`]).

mod real;
pub mod turns;
pub mod wake;
pub mod watchdog;

use l7r_gate_lane_base::{
    ask, batch_ref, gate, git, hold, lines, locks, log, repairs, supervised, tier, waiting,
};
use l7r_gate_lane_dispatch::{dispatch, moves, offer, research};
