// The landing lane (feature 461 phase 2; plan D2, D8, D15): `l7r-gate lane`. T11 holds its command line ([`lane`], `make lane`)
// and its log with the computed states of a hand-in and a batch ([`log`]); the runner (`runner.rs`, T12), the batch (`batch.rs`,
// T14, run by `runner/run.rs`), a red batch's attribution (`attribute.rs`, T15) and its repair entries (`repairs.rs`, T15), the
// red-gate tripwire by task (`tripwire.rs`, T18), the halving of a red the record cannot place (`halve.rs`, T24); the wake-up is
// `wake.rs` (`make lane-wait`, T20); the lane's tree's one lock, `tree_lock.rs` (T113); the recorded hold a hand landing places,
// which no hand-in undoes, `hold.rs` (`make lane-hold`, `make lane-release`, T152).

pub mod attribute;
pub mod batch;
pub mod bisect;
pub mod detection;
pub mod dispatch;
pub mod end;
pub mod halve;
pub mod hold;
pub mod lane;
pub mod log;
pub mod moot;
pub mod moves;
pub mod repairs;
pub mod review;
pub mod runner;
pub mod segment;
pub mod snapshot;
pub mod tiers;
pub mod tree_lock;
pub mod tripwire;
pub mod validation;
pub mod wake;
pub mod watchdog;

pub use lane::cli;

#[cfg(test)]
mod flow;
#[cfg(test)]
pub(crate) mod layout_world;
