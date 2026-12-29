// The conflict-kept form of an integrate repair. `karo-gate land --keep merge|revert <sha>` runs in a builder tree that stands clean
// at `staging`'s tip and leaves the conflict there for the builder to resolve. The tree's handout (`keep=` in
// `rust/gate/crates/task_tree/src/builder_tree/keep.rs`) reaches it through the gate binary, since that crate cannot build on this one.
//
// - `merge <main>`, for a taking of main that could not finish its merge: the named tip of `origin/main` is merged in uncommitted,
//   the union driver failing as it does in the taking. The taking's own rules go first ([`take_main::resolve`]). Where they resolve
//   every conflict, all is staged and nothing is left. Where any conflict stops them, the merge stays in progress with the unresolved
//   paths unmerged, and what a rule had staged before the stop, such as an archive's index, is not undone. git's `MERGE_HEAD` then
//   stands, so the hand-in commits the builder's resolved tree as that merge.
// - `revert <change>`, for a revert that cannot be made: the change is reverted uncommitted, and the record is put back as the tip has
//   it ([`eject_revert::one`], [`eject_revert::kept`]), since a revert covers the code and not the record. The paths it stops on
//   are left unmerged.
// - `resolve <sha>`, for a repair's ejected change whose uncommitted apply (`keep=pick`) stopped in conflict: each unmerged path that
//   a rule of the carry resolves is resolved and staged, and the rest are left ([`carry::apply::resolve_kept`]). Its tree holds a
//   conflict by design, so this form does not ask for a clean one.
//
// Exit 0: applied, nothing left. Exit 3: applied, with the unmerged paths on stdout, one a line. Exit 2: refused, and the tree is put
// back at its tip where the apply had begun.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;

use super::branches::short;
use super::carry::ledger::NO_UNION;
use super::unfinished::{git, lines, refusals};
use super::{carry, eject_revert, take_main};

// What a keep came to: the paths left unmerged, none where all was applied, and what a rule resolved.
type Kept = (Vec<String>, Vec<String>);

fn unmerged(tree: &Path) -> Result<Vec<String>, String> {
    Ok(lines(
        &git(tree, &["diff", "--name-only", "--diff-filter=U"])?.1,
    ))
}

// Merges `main` into `tree`'s HEAD uncommitted, the taking's rules first (see the top of this file).
pub fn merge(tree: &Path, main: &str) -> Result<Kept, String> {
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

// Reverts `change` in `tree` uncommitted, with the record put back as HEAD has it (see the top of this file).
fn revert(tree: &Path, change: &str) -> Result<Kept, String> {
    let tip = git(tree, &["rev-parse", "HEAD"])?.1.trim().to_owned();
    let left = match eject_revert::one(tree, &tip, change, &[])? {
        Ok(()) => Vec::new(),
        Err(stops) => stops,
    };
    eject_revert::kept(tree, &tip, &[])?;
    Ok((left, Vec::new()))
}

// `karo-gate land --keep <form> <sha>` run in `tree` (see the top of this file).
#[must_use]
pub fn cli(tree: &Path, form: &str, sha: &str) -> Reply {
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
                "usage: karo-gate land --keep merge|revert|resolve <sha>\n".to_owned(),
                2,
            )
        }
    };
    told(tree, sha, kept, what)
}

// The reply for what a keep came to. A keep that failed part way is refused, with the tree put back.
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
