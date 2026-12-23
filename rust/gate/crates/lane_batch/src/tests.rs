// The step's end-to-end tests (`l7r_gate_lane_snapshot`) run here as well, their files read where they stand: what they drive is this
// crate's run, and a crate's lines count as covered only by its own tests. The step is that crate's library, built on this one's, so
// the run is named by the library's path too (`l7r_gate_lane_batch::run`, not `crate::run`).
#[path = "../../lane_snapshot/src/run"]
mod whole_run {
    use l7r_gate_lane_batch::run::*;
    use l7r_gate_lane_snapshot::run::{resume, snapshot, step};

    mod tests;
}
