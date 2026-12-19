// STEP 2 OF A BATCH'S RUN (`run.rs`'s doc; out of it by 491 T08): each change carried onto the lane's tree, oldest first, by `make
// carry COMMIT=`; one `carry` line, its `conflict` the paths of every change ejected.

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
    // THE LANE'S OWN STOP (461 T25 Decision 4): a make that could not start, or the carry's refusal of a tree holding unfinished work
    // before it picked anything, names no change - the runner stops with the batch open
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

// Each of `todo` carried onto `tree`; those carried, returned. A CARRY THAT STOPS IN CONFLICT (461 T25, D7's table): the tree put back
// where that carry found it, then the change ejected by [`conflicted`] and the next carried; a carry that failed with no unmerged path
// (its verified end failed) is ejected the same way, `why` `carry`.
//
// # Errors
//
// A carry that stopped on the lane's own tree, after its line, the batch left open; a line that could not be written.
pub(super) fn carry<'h>(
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
        // the tree put back BEFORE any line is written: a runner killed after it leaves no conflict markers for the next start's
        // build (T55 resets only after a carry line with a code not 0, which this path never writes); the reset, not the abort
        // alone, since the real carry resolves some paths by rule before it stops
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
    let (code, out, err) =
        outcome(in_tree(tree, &["--no-print-directory", "carry", &arg], &[]).output());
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
