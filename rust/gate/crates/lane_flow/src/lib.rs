// The flow test of the landing lane ([`flow`]), and nothing else: it stands on the lane's command line and on every crate whose
// real steps it runs, so a crate below it compiles its own tests without these, and a case edited here compiles these alone.

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod flow;

#[cfg(test)]
use karo_gate_lane::{hold, lane};
#[cfg(test)]
use karo_gate_lane_base::{locks, log, repairs, supervised, tier};
#[cfg(test)]
use karo_gate_lane_batch::{lock_wait, run};
#[cfg(test)]
use karo_gate_lane_dispatch::{dispatch, moot, moves, review};
#[cfg(test)]
use karo_gate_lane_tier::{snapshot, tiers};
#[cfg(test)]
use karo_gate_lane_watch::watchdog;
