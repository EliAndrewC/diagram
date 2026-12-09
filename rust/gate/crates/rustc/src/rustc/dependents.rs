//! THE CRATES BUILT ON A CHANGED CRATE, COMPILED (477 T281; ruling `ask:staging-tip-does-not-compile`, process-fault): `l7r-gate
//! rust check --dependents --crate <dirs>`, `make builder-checks`' step after the tests. 477 T265 changed a function of
//! `rust/guard/shared` that `rust/gate/crates/task` calls; its builder's checks tested the changed crate alone, so the E0308 reached
//! staging and `l7r-gate` stopped building in every tree synced there.
//!
//! The crates are every crate under `rust/` that builds on a named one by path, directly or through another (`kept.rs`'s `depended`,
//! across the families: the guard's and the gate's alike), less those named, which their own tests build. Each is compiled, never
//! tested - `cargo check --all-targets`, so a caller in its tests is reached too - its result kept by the run's key of its sources and
//! the crates it builds from (`kept_reads`), so only a crate whose own code or a dependency's moved is checked again. None is no
//! work: a `--crate` list left empty would name every crate.

use std::fmt::Write as _;
use std::path::Path;

use super::{crates, kept, World};
use crate::Reply;

/// The flag naming the crates built on the named ones in their place: a `check` run's alone (`parse`).
pub(super) const FLAG: &str = "--dependents";

/// The words of a crate's check (`check`).
pub(super) const WORDS: [&str; 3] = ["check", "--all-targets", "--quiet"];

/// The directories, from the tree's root, of every crate building on one of `named` and not itself named.
pub(super) fn of(root: &Path, named: &[String]) -> Vec<String> {
    let all = crates(root, &[]);
    let changed = crates(root, named);
    all.iter()
        .filter(|m| !changed.contains(m))
        .filter(|m| {
            kept::depended(root, m, &all)
                .iter()
                .any(|d| changed.contains(d))
        })
        .map(|m| kept::rel_dir(m, root).trim_end_matches('/').to_owned())
        .collect()
}

/// A `--dependents` run: `then` asked with the named crates' dependents in their place, its reply opened by the line naming them;
/// none where the flag is not given.
pub(super) fn routed(
    world: &World,
    args: &[String],
    then: fn(&World, &[String]) -> Reply,
) -> Option<Reply> {
    args.iter().any(|a| a == FLAG).then_some(())?;
    let mut named = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--crate" {
            named.extend(
                words
                    .next()
                    .into_iter()
                    .flat_map(|v| v.split_whitespace())
                    .map(str::to_owned),
            );
        }
    }
    let shown = named.join(" ");
    let found = of(&world.root, &named);
    if found.is_empty() {
        return Some(Reply {
            stdout: format!(
                "rust-checks: check - no crate builds on {shown}, nothing to check (477 T281)\n"
            ),
            stderr: String::new(),
            code: 0,
        });
    }
    let mut said = String::new();
    let _ = writeln!(
        said,
        "rust-checks: check over the {} crate(s) built on {shown} (477 T281): {}",
        found.len(),
        found.join(" ")
    );
    let mut reply = then(
        world,
        &[args[0].clone(), "--crate".to_owned(), found.join(" ")],
    );
    reply.stdout.insert_str(0, &said);
    Some(reply)
}
