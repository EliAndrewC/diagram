//! A BUNDLE FROM A TREE BEHIND `develop` (477 T550): `make check-bundle` refuses when a file it bundles differs from `develop`'s tip
//! where `develop` moved it since this tree's base. WHY: on 2026-12-14 two 0359 bundles were built before the coordinator's tree took
//! 480 T10's edits, and their quote-check and record-format answers, judged on the old text, had to be redone.
//!
//! A DECISION: a file is behind only where BOTH hold - `develop` changed it since the merge base of `HEAD` and `develop`, and the
//! working tree's copy is not `develop`'s - so a tree that took `develop`'s words some other way (a cherry-pick, a copy) bundles, and
//! a tree's own edits to a file `develop` never touched are its work, not staleness. It refuses rather than syncs: a merge in a
//! session's tree is that session's act. No `develop` branch, or no common base, and nothing is asked.

use std::path::Path;

use l7r_shared::py_text::split;

use super::super::remove_tree;
use crate::record::repo::{git, Fail};

/// The branch the record's checks are answered against.
const DEVELOP: &str = "refs/heads/develop";

/// The manifest's origins that name files in the tree (a path, or a glob such as the intro bundle's `0094-*.html`), not a command or
/// a phrase.
fn paths(rows: &[(String, String, String)]) -> Vec<&str> {
    let mut out: Vec<&str> = rows
        .iter()
        .map(|(_, o, _)| o.as_str())
        .filter(|o| !o.is_empty() && !o.starts_with('/') && !o.contains(char::is_whitespace))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `git diff --name-only <revs> -- <paths>`, one name a line.
fn names(root: &Path, revs: &[&str], paths: &[&str]) -> Vec<String> {
    let mut args = vec!["diff", "--name-only"];
    args.extend(revs);
    args.push("--");
    args.extend(paths);
    split(&git(root, &args))
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The bundled files this tree lacks `develop`'s tip for, sorted.
#[must_use]
pub fn stale(root: &Path, rows: &[(String, String, String)]) -> Vec<String> {
    let wanted = paths(rows);
    let dev = git(root, &["rev-parse", "--verify", "-q", DEVELOP]);
    let dev = dev.trim();
    // `merge-base HEAD ""` fails, so no develop is no base
    let base = git(root, &["merge-base", "HEAD", dev]);
    if wanted.is_empty() || base.trim().is_empty() {
        return Vec::new();
    }
    let moved = names(root, &[base.trim(), dev], &wanted);
    let differ = names(root, &[dev], &wanted);
    moved.into_iter().filter(|n| differ.contains(n)).collect()
}

/// Refused, the bundle at `out` removed, where the tree lacks `develop`'s tip for a file it bundles.
///
/// # Errors
///
/// The refusal, naming the files and the command that takes `develop`; or where the bundle cannot be removed.
pub fn refuse(root: &Path, out: &Path, rows: &[(String, String, String)]) -> Result<(), Fail> {
    let files = stale(root, rows);
    if files.is_empty() {
        return Ok(());
    }
    remove_tree(out)?;
    Err(format!(
        "check-bundle: REFUSED - this tree lacks develop's tip for {} file{} it bundles: {} - a check would judge text develop has moved past. Take develop first (git -C {} merge develop), then make check-bundle again.",
        files.len(),
        if files.len() == 1 { "" } else { "s" },
        files.join(", "),
        root.display()
    ))
}
