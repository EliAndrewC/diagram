// The mark that gives a build the slot reserved for the critical path (`karo_gate_rustc`'s `slot/critical.rs`). The correctness
// tier's checks and the landing gate carry it on the `make`s they run. Nothing else a runner starts may carry or inherit it,
// neither a builder it dispatches nor its own tool's build, or the reserved slot would be shared with ordinary work.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use karo_gate_rustc_base::BUILD_CRITICAL;

use crate::ask::{in_tree, STRIPPED};

// The command's own entry for `k`, its name and value: `None` where it is not named, a `None` value where it is removed.
fn named<'a>(c: &'a Command, k: &str) -> Option<(&'a OsStr, Option<&'a OsStr>)> {
    c.get_envs().find(|(n, _)| *n == k)
}

#[test]
fn the_tiers_and_the_gates_makes_alone_are_marked_critical_and_nothing_else_inherits_it() {
    let key = OsStr::new(BUILD_CRITICAL);
    let tier = crate::snapshot::command(Path::new("/nowhere"), "rust-changed");
    assert_eq!(
        named(&tier, BUILD_CRITICAL),
        Some((key, Some(OsStr::new("1"))))
    );
    // The landing gate's `make` carries the mark.
    let gate = in_tree(
        Path::new("/nowhere"),
        &["--no-print-directory", "land"],
        &[],
    );
    assert_eq!(
        named(&gate, BUILD_CRITICAL),
        Some((key, Some(OsStr::new("1"))))
    );
    // A builder the runner dispatches, its tool's build and its own spawn all take it off.
    assert!(STRIPPED.contains(&BUILD_CRITICAL));
}
