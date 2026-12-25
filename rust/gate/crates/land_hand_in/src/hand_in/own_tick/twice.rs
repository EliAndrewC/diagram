// A task id that a hand-in would put on a second task line of its feature, where its base had it on one: two writers took one id, each
// where the other's was not yet to be seen. Asked after the ticks, which take an open copy of a ticked task out (`open_copy.rs`), of the
// tree the commit is made of.

use std::path::Path;

use l7r_gate_land_base::taken_ids;

use super::super::{must, staging};

// Everything in `tree` staged, and judged against the commit `base`.
//
// # Errors
// Each such id with its fix, or a git call that failed.
// PROCESS: SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move
pub(super) fn refused(tree: &Path, base: &str) -> Result<(), String> {
    staging::all(tree)?;
    let now = must(tree, &["write-tree"])?;
    let taken = taken_ids::introduced(tree, base, now.trim())?;
    if taken.is_empty() {
        return Ok(());
    }
    Err(taken.join("\n"))
}

#[cfg(test)]
mod tests;
