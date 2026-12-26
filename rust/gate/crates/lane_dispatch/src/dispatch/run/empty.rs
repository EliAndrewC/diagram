// THE BUILDERS' PLACES A SWEEP LEFT EMPTY, SAID ON THE LANE'S LOG WITH WHY: a sweep that stopped short of the count wrote nothing, so a
// place empty for minutes read as one filled (S1815). The line wakes no one, and is written only where the number of empty places
// or the reason is no longer what the last one said, so that a sweep every few seconds writes it once.
//
// The Rust builders' places alone: a light builder's stands empty whenever no light task is open, which is no fault.
// PROCESS: `POOL_TREES_KEPT_BUSY.empty_place_logged`

use std::path::Path;

use l7r_lane::lane_wake::Reading;
use l7r_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::places;
use super::several::NO_PICK;
use crate::{log, moves};

// The move: `empty` places of `builders`, and `why`; at 0 every place is filled.
pub const PLACES: &str = "run-places";

// The move at `now` where it says something new, the sweep having begun no more starts for `why`; the line written.
pub(super) fn said(common: &Path, now: &str, why: &str, keyed: bool) -> Vec<Value> {
    let trees = l7r_text::builder_pool::read(common);
    // a clone whose pool never made a Rust tree has no builder's place, as `fix_room` reads it
    if trees.iter().all(Tree::light) {
        return Vec::new();
    }
    let builders = l7r_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let filled = places::filled(&Reading::new(common.to_path_buf()), &trees);
    let empty = builders.saturating_sub(filled);
    let why = match (empty, why) {
        (0, _) => String::new(),
        (_, NO_PICK) => unpicked(common, &trees, keyed),
        _ => why.trim().to_owned(),
    };
    let lines = log::read(common);
    let last = lines.iter().rev().find(|l| l["move"] == PLACES);
    let same = last.map_or(empty == 0, |l| l["empty"] == empty && l["why"] == why);
    if same {
        return Vec::new();
    }
    let mv = json!({"move": PLACES, "empty": empty, "builders": builders, "why": why});
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}

// Why the walk picked nothing for an empty place of `trees`.
fn unpicked(common: &Path, trees: &[Tree], keyed: bool) -> String {
    let why = if crate::offer::runner_pause(common, keyed).is_some() {
        "the pool is paused"
    } else if !crate::offer::rust_room(common, trees) {
        "no tree is free and the pool may make none"
    } else {
        "no task can start: each ranked one waits, overlaps one at work, is at work or was refused (make builder-next names them)"
    };
    why.to_owned()
}

#[cfg(test)]
mod tests;
