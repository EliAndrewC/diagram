// The Rust crates' checks (`l7r-gate rust`), in a crate of their own, so that the program that runs a crate's tests is rebuilt only
// when what it builds from changes. Their program is `l7r-rust`, which `scripts/gates/l7r-gate.sh` runs for the `rust` verb.

pub mod rustc;

use l7r_gate_core::{checks, plan, Reply};
use l7r_gate_tree::{stamp, top};

#[cfg(test)]
use l7r_gate_core::write_executable;
