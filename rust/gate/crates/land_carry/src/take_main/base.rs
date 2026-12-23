// Merges main onto a commit and moves no branch ([`merge_onto`], in a clean tool-owned tree). Where `main` holds commits that `<onto>`
// lacks, it is merged by the taking's own rules ([`super::merge`]) and committed; where `<onto>` already holds `main`, the tree is
// detached at `<onto>` and nothing is made. The lane's batch asks it where a snapshot of `develop` is brought onto main (`lane_batch`'s
// `snapshot_base/onto.rs`).
//
// A merge the rules cannot finish is aborted, the tree back at `<onto>`, and nothing is filed: the caller says what it stops.

use std::path::Path;

use super::super::branches::{self, short};
use super::super::unfinished::{git, lines, refusals};

// What the base's merge came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Based {
    // `<onto>` already holds `main`: the tree detached at it, nothing made.
    Held { base: String },
    // `main` merged onto `<onto>`: `base` the merge commit, `resolved` each conflicting file with the rule that resolved it.
    Merged { base: String, resolved: Vec<String> },
    // The rules could not finish the merge: aborted, the tree at `<onto>`, nothing filed.
    Conflict { files: Vec<String> },
}

// Merges `main`, any commit name, onto the commit `onto` names in the clean tool-owned tree `tree`.
//
// # Errors
//
// A tree that is not clean, `onto` or `main` naming no commit, a checkout git refuses, or a merge whose end did not verify: each a line
// saying which, no branch moved.
pub fn merge_onto(tree: &Path, main: &str, onto: &str) -> Result<Based, String> {
    let stops = refusals(tree)?;
    let dirty = git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1;
    if !stops.is_empty() || !dirty.trim().is_empty() {
        return Err(format!(
            "{} is not clean - a base is merged only in a clean tool-owned tree: {}",
            tree.display(),
            [stops, lines(&dirty)].concat().join("; ")
        ));
    }
    let main = branches::tip(tree, main)?.ok_or_else(|| format!("{main} names no commit"))?;
    let old = branches::tip(tree, onto)?.ok_or_else(|| format!("{onto} names no commit"))?;
    if git(tree, &["merge-base", "--is-ancestor", &main, &old])?.0 == 0 {
        let (rc, out) = git(tree, &["checkout", "-q", "-f", "--detach", &old])?;
        if rc != 0 {
            return Err(format!(
                "git checkout --detach {} failed in {}: {}",
                short(&old),
                tree.display(),
                out.trim()
            ));
        }
        return Ok(Based::Held { base: old });
    }
    Ok(match super::merge(tree, &main, &old, "develop")? {
        Ok((base, resolved)) => Based::Merged { base, resolved },
        Err(files) => Based::Conflict { files },
    })
}

#[cfg(test)]
mod tests;
