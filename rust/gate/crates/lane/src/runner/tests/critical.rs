// The critical slot's mark (477 T676, `l7r_gate_rustc`'s `slot/critical.rs`): the correctness tier's checks - the promotion, the
// GM's "Can we reserve a builder slot for the promotion queue?" - carry it on the `make`s they run, and nothing else a runner
// starts carries or inherits it: not the landing gate's makes (its plan review, the GM's words naming the promotion alone), not a
// builder it dispatches, not its tool build.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use l7r_gate_rustc::rustc::BUILD_CRITICAL;

use super::super::run::{in_tree, STRIPPED};

// The command's own entry for `k`, its name and value: `None` not named, a `None` value removed.
fn named<'a>(c: &'a Command, k: &str) -> Option<(&'a OsStr, Option<&'a OsStr>)> {
    c.get_envs().find(|(n, _)| *n == k)
}

#[test]
fn the_tiers_makes_alone_are_marked_critical_and_nothing_else_inherits_it() {
    let key = OsStr::new(BUILD_CRITICAL);
    let tier = crate::snapshot::command(Path::new("/nowhere"), "rust-changed");
    assert_eq!(
        named(&tier, BUILD_CRITICAL),
        Some((key, Some(OsStr::new("1"))))
    );
    // the landing gate's make takes the counted slots as before: the mark removed, never inherited
    let gate = in_tree(
        Path::new("/nowhere"),
        &["--no-print-directory", "land"],
        &[],
    );
    assert_eq!(named(&gate, BUILD_CRITICAL), Some((key, None)));
    // a builder the runner dispatches, its tool build's query and its own spawn strip it
    assert!(STRIPPED.contains(&BUILD_CRITICAL));
}
