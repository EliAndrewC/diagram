// The disk floor's refusal answered by the trees dropped; the drop itself is tested in the task crate's
// `builder_tree/tests/shed.rs`. No git, no `make`.

use super::super::bare::{bare, ID};
use super::*;

const LINE: &str = "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor (KARO_DISK_FLOOR_GB, a GUESS knob; 451 T158).";

// Asserts FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red.
// Asserts GATE_ASKS_FREE_DISK.runner_frees_or_stops.
#[test]
fn a_floor_refusal_runs_again_where_trees_were_dropped_and_else_stops_the_runner() {
    let b = bare("lane-floor");
    let l = b.lane();
    on(&l, ID, (1, LINE, "at"), &[PathBuf::from("/w/b9")]).unwrap();
    let line = &b.lines()[0];
    assert_eq!(
        *line,
        json!({"utc": line["utc"], "event": "again", "batch": ID, "n": 1, "why": WHY, "dropped": ["/w/b9"], "line": LINE, "attempt": "at"})
    );
    // a lane whose environment names no build cache drops nothing
    let err = freed(&l, ID, 2, LINE, "at").unwrap_err();
    let floor = "disk floor at attempt 2 - no change's red, nothing ejected";
    assert!(err.contains(floor), "{err}");
    assert_eq!(b.events(), ["again", "owed"]);
    assert_eq!(b.lines()[1][crate::lines::STOPPED], true);
}
