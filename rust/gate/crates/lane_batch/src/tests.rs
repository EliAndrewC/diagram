// The step's end-to-end tests (`karo_gate_lane_snapshot`) run here as well, their files read where they stand: what they drive is this
// crate's run, and a crate's lines count as covered only by its own tests. The step is that crate's library, built on this one's, so
// the run is named by the library's path too (`karo_gate_lane_batch::run`, not `crate::run`). The end-to-end tests of a row no change
// wrote are this crate's own, run here alone. All of them stand here on the git in memory (`held.rs`): the real one is asked by the
// step's crate, so that no question is put to it twice.
#[path = "../../lane_snapshot/src/run"]
mod whole_run {
    use karo_gate_lane_batch::run::*;
    use karo_gate_lane_snapshot::run::{resume, step};

    #[path = "../../../lane_batch/src/tests/held.rs"]
    mod ground;
    mod tests;
    #[path = "../../../lane_batch/src/tests/unowned.rs"]
    mod unowned;
}
