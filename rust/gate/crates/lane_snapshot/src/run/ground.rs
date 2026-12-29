// The ground of the end-to-end tests' world (`tests/world.rs`) in this crate: a scratch directory and the real git.

use std::any::Any;

use karo_gate_core::ci::fixtures::scratch;
use karo_os::tempdir::TempDir;

// The world's directory, and what its git is answered by: nothing, so `git` and `make` are started.
pub(super) fn ground(tag: &str) -> (TempDir, Box<dyn Any>) {
    (scratch(tag), Box::new(()))
}
