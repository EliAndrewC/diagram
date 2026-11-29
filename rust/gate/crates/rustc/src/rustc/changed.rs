//! THE CORRECTNESS TIER'S CRATES (feature 461 T188; the GM 2026-11-29: "That feels like something that could come later in develop
//! to main unless we have good reason to believe we're likely to have frequent downstream problems based on real precedent").
//! `make rust-changed` is `make rust-test RUST_OWN=develop`, `l7r-gate rust test --own develop`: the tests of the crates whose OWN
//! inputs changed since the merge base of the revision and HEAD, not of every crate built on them. check-32 (2026-11-29), one change to
//! `rust/guard/shared`, built and tested 34 crates (583 s of builds, 359 s of tests summed, 12.6 min wall), and that night's seven
//! rust-test reds at the tier were all repository-wide tests reading the tree (reviews' `agent_sync`, checks' `file_scale`), none a
//! dependent broken by a crate it builds on. The dependents, and every crate, run at the develop-to-main promotion (`make done`).
//!
//! A crate's own inputs: a file its directory holds most nearly (the gate's `crates/*` sit inside the binary's), a workspace manifest
//! every build reads (`WORKSPACE`), a path its tests declare they read (`[package.metadata.l7r] reads`, the append-only records left
//! out) - the precedent's reds were all of this kind - and a file its own Rust files compile in (`include_str!`). Not a file of a crate
//! it builds from: that is the dependent's test the GM put at develop-to-main. A picked crate's run keeps its green as any whole run.
//!
//! The delta is `git diff --no-renames` against the merge base, the work tree included, and the untracked files: both sides of a rename
//! count, and an edit not yet committed counts where the mode is run by hand. Only `test` takes it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::kept::{declared_reads, git_z, rel_dir, under, Kept, RECORDS, WORKSPACE};
use super::World;

/// The command-line flag; its value is the revision whose merge base with HEAD the delta is taken from.
pub(super) const FLAG: &str = "--own";

/// The revision the arguments name, none where `--own` is absent (`parse` has refused an empty one).
pub(super) fn of(args: &[String]) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == FLAG)
        .map(|w| w[1].trim().to_owned())
        .filter(|r| !r.is_empty())
}

/// The files changed since the merge base of `rev` and HEAD, or why there is none to take them from.
pub(super) fn delta(root: &Path, rev: &str) -> Result<BTreeSet<String>, String> {
    let base = crate::plan::git_line(root, &["merge-base", rev, "HEAD"]);
    if base.is_empty() {
        return Err(format!(
            "rust-checks: test RUST_OWN={rev} has no merge base with HEAD - name a commit or branch of this clone (the correctness tier's is develop)\n"
        ));
    }
    let mut files: BTreeSet<String> =
        git_z(root, &["diff", "--name-only", "--no-renames", "-z", &base])
            .into_iter()
            .collect();
    files.extend(git_z(
        root,
        &["ls-files", "-z", "--others", "--exclude-standard"],
    ));
    Ok(files)
}

/// Do `files` hold one of the crate's own inputs (this module's head)?
pub(super) fn owns(kept: &Kept, root: &Path, manifest: &Path, files: &BTreeSet<String>) -> bool {
    let mine = rel_dir(manifest, root);
    let dirs: Vec<String> = kept.all.iter().map(|m| rel_dir(m, root)).collect();
    // a path is the crate's whose directory holds it most nearly, as the kept key reads it (`kept::inputs`)
    let is_mine = |p: &str| {
        dirs.iter()
            .filter(|d| p.starts_with(d.as_str()))
            .max_by_key(|d| d.len())
            .is_some_and(|d| *d == mine)
    };
    let declared = declared_reads(manifest);
    let compiled_in: BTreeSet<&str> = kept
        .includes
        .iter()
        .filter(|(from, _)| is_mine(from))
        .flat_map(|(_, inc)| inc.iter().map(String::as_str))
        .collect();
    files.iter().any(|p| {
        is_mine(p)
            || WORKSPACE.contains(&p.as_str())
            || compiled_in.contains(p.as_str())
            || (declared.iter().any(|d| under(p, d)) && !RECORDS.iter().any(|r| p.starts_with(r)))
    })
}

/// The crates of `found` a `--own` run tests, and its line saying which; `found` whole where the run names no revision.
pub(super) fn pick(
    world: &World,
    kept: Option<&Kept>,
    found: Vec<PathBuf>,
) -> Result<(Vec<PathBuf>, String), String> {
    let Some(rev) = world.own.as_deref() else {
        return Ok((found, String::new()));
    };
    let Some(kept) = kept.filter(|k| !k.ids.is_empty()) else {
        return Err(format!(
            "rust-checks: test RUST_OWN={rev} needs a repository - outside one no delta can be taken\n"
        ));
    };
    let files = delta(&world.root, rev)?;
    let of = found.len();
    let picked: Vec<PathBuf> = found
        .into_iter()
        .filter(|m| owns(kept, &world.root, m, &files))
        .collect();
    let names: Vec<String> = picked.iter().map(|m| super::shown(world, m)).collect();
    let line = format!(
        "rust-checks: test RUST_OWN={rev}: {} of {of} crate(s) whose own files changed since its merge base{}{}; the crates built on them run at the develop-to-main promotion (461 T188)\n",
        picked.len(),
        if names.is_empty() { "" } else { " - " },
        names.join(", ")
    );
    Ok((picked, line))
}
