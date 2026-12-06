//! A BUILDER'S OWN BASE (feature 461 T134, plan D18's "The start base"; `l7r-gate land --merge-main <onto>`, run in a clean
//! tool-owned tree by `make builder-tree` at `start-base` = `develop`): where `origin/main` holds commits `<onto>` - `develop`'s tip -
//! lacks, `origin/main` is merged onto it in the tree by the taking's own rules ([`super::merge`]: the carry's resolutions, the
//! review record's form, the union files by their rows, the verified end) and the merge committed. NO BRANCH MOVES: the commit is
//! the tree's base alone, which the handout keeps at `refs/l7r/base/<feature>-<tasks>`; `develop` moves only by the correctness
//! tier (D16), so "on `develop`" keeps meaning "ran green there". Where `<onto>` already holds `origin/main` the tree is detached
//! at `<onto>` and nothing is made.
//!
//! A MERGE THE RULES CANNOT FINISH is aborted, the tree back at `<onto>`, and FILED AS NOTHING: the handout is refused naming the
//! files. The record is silent on it; the easier route - the handout's own take of main into `staging`, run just before, files
//! the `integrate` repair (why `main`) where the same conflict stands there, and where only `develop`'s tip conflicts the
//! correctness tier's next take carries `develop` past it.

use std::path::Path;

use l7r_gate_core::Reply;

use super::super::branches::{self, short, MAIN};
use super::super::unfinished::{git, lines, refusals};

/// What the base's merge came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Based {
    /// `<onto>` already holds `origin/main`: the tree detached at it, nothing made.
    Held { base: String },
    /// `origin/main` merged onto `<onto>`: `base` the merge commit, `resolved` each conflicting file with the rule that resolved it.
    Merged { base: String, resolved: Vec<String> },
    /// The rules could not finish the merge: aborted, the tree at `<onto>`, nothing filed.
    Conflict { files: Vec<String> },
}

/// `origin/main` merged onto the commit `onto` names in the clean tool-owned tree `tree` (the module's doc).
///
/// # Errors
///
/// A tree that is not clean, `onto` or `origin/main` naming no commit, or a merge whose end did not verify - each a line saying
/// which, no branch moved.
pub fn merge_main(tree: &Path, onto: &str) -> Result<Based, String> {
    merge_onto(tree, MAIN, onto)
}

/// [`merge_main`] with the merged side named too, any commit name: the lane's wait merges a moved pair of tips by sha this way
/// (468 T258, `l7r_gate_lane`'s `wake::pair`), a trial in a scratch tree whose commit nothing keeps.
///
/// # Errors
///
/// As [`merge_main`]'s, `main` in place of `origin/main`.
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

/// `l7r-gate land --merge-main <onto>`, in `tree`: the base's sha alone on stdout and exit 0 (held or merged, what was done on
/// stderr); exit 3 a conflict, the files named; 2 refused.
pub(in crate::land) fn cli(tree: &Path, onto: &str) -> Reply {
    let (stdout, stderr, code) = match merge_main(tree, onto) {
        Ok(Based::Held { base }) => (
            format!("{base}\n"),
            format!("merge-main: {onto} {} already holds {MAIN} - the base is {onto}'s tip\n", short(&base)),
            0,
        ),
        Ok(Based::Merged { base, resolved }) => {
            let both = if resolved.is_empty() {
                String::new()
            } else {
                format!("; resolved {}", resolved.join(", "))
            };
            (
                format!("{base}\n"),
                format!("merge-main: {MAIN} merged onto {onto} as {} - verified, no branch moved{both}\n", short(&base)),
                0,
            )
        }
        Ok(Based::Conflict { files }) => (
            String::new(),
            format!(
                "merge-main: {MAIN} NOT merged onto {onto} - the merge stops in {} - aborted, the tree back at {onto}\n",
                files.join(", ")
            ),
            3,
        ),
        Err(why) => (String::new(), format!("merge-main: refused - {why}\n"), 2),
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
