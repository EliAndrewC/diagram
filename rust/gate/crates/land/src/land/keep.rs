//! THE CONFLICT-KEPT FORM OF THE STAGED SETTING'S INTEGRATE REPAIRS (feature 464 T03; 461 plan D18, D21 step 5; 461 T95's
//! conflict-kept form), `l7r-gate land --keep merge|revert <sha>`, run in a handed-out builder tree standing clean at `staging`'s tip
//! (the task crate's handout, `builder_tree`'s `keep=`, which cannot build on this crate: the door is the gate binary's, as the
//! no-commit carry's is):
//!
//! - `merge <main>` - a `why` `main` conflict (the taking of main could not finish its merge): `origin/main`'s tip as the entry names
//!   it merged in UNCOMMITTED (`git merge --no-commit --no-ff`, the union driver failing as the taking runs it), then THE TAKING'S
//!   RULES FIRST ([`take_main::resolve`]): every conflict they resolve is staged and, where all are, nothing is left; where any stops,
//!   the merge is left in progress with the paths unmerged for the builder - git's `MERGE_HEAD` stands, so the builder's resolved
//!   tree is the merge its hand-in commits (parents `staging`'s tip and that tip of main).
//! - `revert <change>` - a `why` `revert` entry (a revert that cannot be made): `git revert --no-commit` of the change, THE RECORD
//!   put back as the tip has it ([`eject_revert::one`], [`eject_revert::kept`]: the revert covers the code, not the record, as the
//!   ejection's own revert does), and the stopping paths left unmerged.
//!
//! - `resolve <sha>` (468 T51) - a repair's ejected change whose no-commit apply (`keep=pick`) stopped in conflict in the tree: each
//!   unmerged path a carry's rule resolves resolved and staged, the rest left unmerged ([`carry::apply::resolve_kept`]); the tree is not
//!   clean by design, so it is asked of none.
//!
//! Exit 0 applied with nothing left, 3 applied with the paths left unmerged (named on stdout, one a line), 2 refused (the tree put
//! back at its tip). A DECISION of T03: the whole resolution or none, as the carry's no-commit form leaves a conflict (`carry::apply`):
//! the rules' partial work is not undone, but what stops is left as git left it.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;

use super::branches::short;
use super::carry::ledger::NO_UNION;
use super::unfinished::{git, lines, refusals};
use super::{carry, eject_revert, take_main};

/// What a keep came to: the paths left unmerged (none where all was applied), and what was resolved by a rule.
type Kept = (Vec<String>, Vec<String>);

fn unmerged(tree: &Path) -> Result<Vec<String>, String> {
    Ok(lines(
        &git(tree, &["diff", "--name-only", "--diff-filter=U"])?.1,
    ))
}

/// `main` merged into `tree`'s HEAD uncommitted, the taking's rules first (the module's doc).
pub(super) fn merge(tree: &Path, main: &str) -> Result<Kept, String> {
    let (rc, out) = git(
        tree,
        &["-c", NO_UNION, "merge", "--no-commit", "--no-ff", main],
    )?;
    if rc == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    if unmerged(tree)?.is_empty() {
        git(tree, &["merge", "--abort"])?;
        return Err(format!(
            "git merge --no-commit {} did not start: {}",
            short(main),
            lines(&out).join(" | ")
        ));
    }
    match take_main::resolve(tree, main)? {
        Ok(resolved) => Ok((Vec::new(), resolved)),
        Err(_) => Ok((unmerged(tree)?, Vec::new())),
    }
}

/// `change` reverted in `tree` uncommitted, the record put back as HEAD has it (the module's doc).
fn revert(tree: &Path, change: &str) -> Result<Kept, String> {
    let tip = git(tree, &["rev-parse", "HEAD"])?.1.trim().to_owned();
    let left = match eject_revert::one(tree, &tip, change, &[])? {
        Ok(()) => Vec::new(),
        Err(stops) => stops,
    };
    eject_revert::kept(tree, &tip, &[])?;
    Ok((left, Vec::new()))
}

/// `l7r-gate land --keep <form> <sha>` in `tree` (the module's doc).
pub(super) fn cli(tree: &Path, form: &str, sha: &str) -> Reply {
    let out = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    if form == "resolve" {
        return told(
            tree,
            sha,
            carry::apply::resolve_kept(tree, sha).map(|(done, left)| (left, done)),
            "applied",
        );
    }
    let clean = refusals(tree).and_then(|stops| {
        let dirty = git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1;
        Ok([stops, lines(&dirty)].concat())
    });
    match clean {
        Ok(stops) if stops.is_empty() => {}
        Ok(stops) => {
            return out(
                String::new(),
                format!(
                    "keep: refused - {} is not clean, a repair's conflict is kept only in a clean handed-out tree: {}\n",
                    tree.display(),
                    stops.join("; ")
                ),
                2,
            )
        }
        Err(why) => return out(String::new(), format!("keep: refused - {why}\n"), 2),
    }
    let (kept, what) = match form {
        "merge" => (merge(tree, sha), "merged"),
        "revert" => (revert(tree, sha), "reverted"),
        _ => {
            return out(
                String::new(),
                "usage: l7r-gate land --keep merge|revert|resolve <sha>\n".to_owned(),
                2,
            )
        }
    };
    told(tree, sha, kept, what)
}

/// What a keep came to, said: exit 0 nothing left, 3 the paths left unmerged on stdout, 2 refused with the tree put back.
fn told(tree: &Path, sha: &str, kept: Result<Kept, String>, what: &str) -> Reply {
    let out = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    let ruled = |resolved: &[String]| {
        if resolved.is_empty() {
            String::new()
        } else {
            format!("; resolved {}", resolved.join(", "))
        }
    };
    match kept {
        Ok((left, resolved)) if left.is_empty() => out(
            String::new(),
            format!(
                "keep: {} {what} uncommitted, nothing left unmerged{}\n",
                short(sha),
                ruled(&resolved)
            ),
            0,
        ),
        Ok((left, resolved)) => out(
            left.iter().fold(String::new(), |mut o, p| {
                let _ = writeln!(o, "{p}");
                o
            }),
            format!(
                "keep: {} {what} uncommitted, IN CONFLICT - left unmerged: {}{}\n",
                short(sha),
                left.join(" "),
                ruled(&resolved)
            ),
            3,
        ),
        Err(why) => {
            let _ = git(tree, &["reset", "-q", "--hard"]);
            out(String::new(), format!("keep: refused - {why}\n"), 2)
        }
    }
}

#[cfg(test)]
mod tests;
