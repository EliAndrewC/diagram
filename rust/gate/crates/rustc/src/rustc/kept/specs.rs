// A crate whose `Cargo.toml` declares that its tests read a file of `specs/` (`rustc_base`'s `specs.rs`).

use std::path::PathBuf;

use karo_gate_rustc_base::specs;

use super::{declared_reads, rel_dir, World};
use crate::Reply;

// The refusal where a manifest of `found` declares a read of `specs/`: no change there runs a test, so a kept result would stand over it.
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test
pub(in super::super) fn refused(world: &World, found: &[PathBuf]) -> Option<Reply> {
    let names: String = found
        .iter()
        .flat_map(|m| {
            let of = declared_reads(m).into_iter().filter(|r| specs::named(r));
            of.map(|r| format!("  {}: {r}\n", rel_dir(m, &world.root)))
        })
        .collect();
    (!names.is_empty()).then(|| Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: these Cargo.toml `reads` name files of specs/, whose changes run no test:\n{names}give the test a fixture, or make what it asks a check of the filing (`make file-staged`), and take the read out\n"),
        code: 1,
    })
}
