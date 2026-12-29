// The Rust crates' checks (`karo-gate rust`), in a crate of their own, so that the program that runs a crate's tests is rebuilt only
// when what it builds from changes. Their program is `karo-rust`, which `scripts/gates/karo-gate.sh` runs for the `rust` verb.

pub mod rustc;

use karo_gate_core::{checks, plan, Reply};
use karo_gate_tree::{stamp, top};

#[cfg(test)]
use karo_gate_core::write_executable;
