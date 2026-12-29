// Step 2 of a batch's run (the opening comment of `run.rs`): each change carried onto the lane's tree, oldest first, by `make carry
// COMMIT=`, and one `carry` line, its `conflict` the paths of every change ejected.

use std::path::Path;

use serde_json::json;

use super::{conflicted, git, in_tree, outcome, short, HandIn, Lane, CARRY_REFUSED};

// One change's carry, as its `make` ended: the exit (-1 a `make` that could not start), what it said, its stderr alone, and the paths
// left unmerged.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Picked {
    code: i32,
    output: String,
    err: String,
    conflict: Vec<String>,
}

// What a carry's end asks.
#[derive(Debug, PartialEq, Eq)]
enum Came {
    Carried,
    // The lane's own stop: a `make` that could not start, or the carry's refusal before it picked anything ([`CARRY_REFUSED`]),
    // names no change, so the runner stops with the batch open
    Tree,
    // any other failure of this one change's carry is its own and ejects it
    Out,
}

impl Picked {
    fn came(&self) -> Came {
        let refused = self.code == -1 || self.output.contains(CARRY_REFUSED);
        match self.code {
            0 => Came::Carried,
            _ if self.conflict.is_empty() && refused => Came::Tree,
            _ => Came::Out,
        }
    }
}

// Each of `todo` carried onto `tree`; those carried are returned. Where a carry stops in conflict, the tree is put back where that
// carry found it, the change is ejected by [`conflicted`], and the next is carried. A carry that failed with no unmerged path (its
// verified end failed) is ejected the same way, `why` `carry`.
//
// # Errors
//
// A carry that stopped on the lane's own tree, after its line, the batch left open; a line that could not be written.
pub fn carry<'h>(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&'h HandIn],
) -> Result<Vec<&'h HandIn>, String> {
    let before = std::cell::RefCell::new(String::new());
    let pick = |h: &HandIn| {
        before.replace(git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned());
        picked(tree, &h.commit)
    };
    let out = |h: &HandIn, p: &Picked| {
        // The tree is put back before any line is written. A runner killed in between would leave the conflict's markers in the
        // tree, where the next start's build fails on them, and that start clears a stopped pick only after a `carry` line whose
        // code is not 0, which this path never writes. The reset is needed beside the abort, since the real carry resolves some
        // paths by rule before it stops
        let _ = git(tree, &["cherry-pick", "--abort"]);
        let _ = git(tree, &["reset", "-q", "--hard", &before.borrow()]);
        conflicted(l, id, tree, h, &p.conflict, &p.output)
    };
    each(l, id, todo, pick, out)
}

// `commit` carried onto `tree` by its `make carry`.
fn picked(tree: &Path, commit: &str) -> Picked {
    let arg = format!("COMMIT={commit}");
    // a make that cannot be started is a carry that stopped (exit -1), its line written as any other's
    let (code, out, err) = outcome(karo_os::spawn::output(&mut in_tree(
        tree,
        &["--no-print-directory", "carry", &arg],
        &[],
    )));
    if code == 0 {
        return Picked::default();
    }
    let unmerged = git(tree, &["diff", "--name-only", "--diff-filter=U"]).1;
    Picked {
        code,
        output: format!("{out}{err}"),
        err,
        conflict: unmerged.lines().map(str::to_owned).collect(),
    }
}

// The carries' loop and its lines: `pick` carries a change, `out` puts the tree back and ejects it.
fn each<'h>(
    l: &Lane,
    id: &str,
    todo: &[&'h HandIn],
    pick: impl Fn(&HandIn) -> Picked,
    out: impl Fn(&HandIn, &Picked) -> Result<(), String>,
) -> Result<Vec<&'h HandIn>, String> {
    let mut carried = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();
    for h in todo {
        let p = pick(h);
        match p.came() {
            Came::Carried => carried.push(*h),
            Came::Tree => {
                let line = json!({"batch": id, "code": p.code, "conflict": []});
                l.append("carry", &line)?;
                return Err(format!(
                    "lane: batch {id}: the carry of {} stopped (exit {}) on the lane's own tree, no change named - the batch stays open, resumed at the next make lane-start: {}",
                    short(&h.commit),
                    p.code,
                    p.err.trim()
                ));
            }
            Came::Out => {
                out(h, &p)?;
                conflicts.extend(p.conflict);
            }
        }
    }
    let line = json!({"batch": id, "code": 0, "conflict": conflicts});
    l.append("carry", &line)?;
    Ok(carried)
}

#[cfg(test)]
mod tests;
