// The repair entries, `karo-lane/repairs.jsonl` in the git common directory, re-exported from their one writer,
// `karo_lane::lane_log::write`. One JSON line a repair: of an ejected change, of a group ejected together, or of a fault no change
// is ejected for. `make queue` and `make builder-next` hand them to a fresh builder ahead of the queue's own entries.
//
// A line holds `utc`; `repair` (`r<n>`, n one past the file's highest); `feature` (the spec directory's whole name, such as
// `461-landing-lane`, not the bare number a done ref has); `tasks`; `kind`, `fix`, or `integrate` where the work is made on top
// of the branch (a carry, push, revert or merge that could not be made, or a red that is no one change's); `ejected`, always a
// list of full shas, even of one or of none, so that every reader reads one shape; `batch`, `why` and `units`; and `attempt`, the
// attempt file's path.
//
// An entry of the same batch and the same `ejected` set is not written again: its id is returned. The entry is written before the
// `eject` lines that name it. A runner killed between the two leaves an entry the log does not name yet, and the resumed batch
// gets the same id for it; in the other order it would leave an ejection naming a repair that no file holds.

pub use karo_lane::lane_log::write::{
    amend, file, file_with, repairs as read, repairs_path as path, Entry, REPAIRS as FILE,
};

#[cfg(test)]
mod tests;
