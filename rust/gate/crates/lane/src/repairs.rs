//! THE REPAIR ENTRIES, their writer `l7r_shared::lane_log::write`'s since 461 T131 and re-exported here (feature 461 T15, plan D7; data-model.md, "A repair entry"): `l7r-lane/repairs.jsonl` in the git common
//! directory, one JSON line an ejected change - or, for a whole batch ejected as unplaced, one line for every change of it - which
//! `make queue` and `make builder-next` hand to a fresh builder before `queue.txt`'s entries (T16, `builder_queue/repairs.rs`). The
//! lane is its one writer (the runner, under `l7r-lane/lane.lock`), so the next id is read and written without a lock of its own.
//!
//! THE LINE, data-model.md's: `utc`, `repair` (`r<n>`, n one past the file's highest), `feature` (the spec directory's name,
//! `461-landing-lane`, as the example writes it - not the done ref's `461`), `tasks`, `kind` (`fix`, or `integrate` for a green set whose push failed twice, 461 T19, or a change whose carry stopped in conflict, T25),
//! `ejected`, `batch`, `why`, `units` and `attempt` (the attempt file's path). `ejected` is ALWAYS A LIST of the ejected done commits'
//! full shas, one for a change placed by the record, every change of the batch for an `unplaced` one (data-model.md's example showed
//! one sha as a string; a list is the one form both cases share, so T16 reads one shape - the data model's example amended to match).
//!
//! FILED ONCE: an entry of the same batch and the same `ejected` set is not written again - its id is returned - so a runner killed
//! between the entry and its `eject` lines files no second repair when the batch is resumed. Why the entry is written before the
//! `eject` lines: a kill between them leaves an entry the lane log does not yet name, which the resume answers with the same id; the
//! other order would leave an ejection naming a repair no file holds.

pub use l7r_shared::lane_log::write::{
    amend, file, file_with, repairs as read, repairs_path as path, Entry, REPAIRS as FILE,
};

#[cfg(test)]
mod tests;
