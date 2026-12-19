// THE CARRY'S ONE PICK (477 T591, out of `carry.rs`'s `carry`): a commit cherry-picked onto the tree's HEAD and committed with its
// own message and authorship - a clean pick dropped of the task lines the base holds first ([`super::taken::picked`], 464 T137), a
// conflict resolved by the carry's rules ([`super::resolve_all`]) and continued, an empty one skipped - or why it stopped, the pick
// left standing for its caller. `make carry` reports it ([`super::carry`]); `make file-staged` replays the clone's own commits
// onto `staging`'s tip by it (`file_staged.rs`'s `replayed`), so the clone's filing is never a merge.

use std::path::Path;

use super::{git, ledger, lines, resolve_all, skipped_empty, taken, Form, CONTINUE, NO_DRIVER};

// A task filing the tip holds already, which the filing's replay skips whole (477 T619).
pub(in crate::land) use super::taken::filed::{held as filing_held, open_plan_at};

// What one pick came to.
pub(in crate::land) enum Picked {
    // Committed (or skipped empty): the paths a rule resolved or a dropped line changed, and the paths that conflicted, none on a
    // clean pick.
    Done {
        kept: Vec<String>,
        conflicted: Vec<String>,
    },
    // Stopped, the pick left standing: what stopped it, and the paths that conflicted.
    Stopped {
        why: Stop,
        conflicted: Vec<String>,
    },
}

// Why a pick stopped.
pub(in crate::land) enum Stop {
    // The pick refused to start (a local edit in its way): git's words.
    Refused(String),
    // A conflict no rule resolves: each path with why.
    Unresolved(Vec<String>),
    // Its continue failed: git's words.
    Continue(String),
}

// Whether a pick drops the task lines the base holds ([`super::taken`], 464 T137): the carry's does; the filing's replay does not,
// so a task id on a second task line still stops the filing by name (`taken_ids`, 464 T131), never a clone's task lost to a
// hand-in's of the same id.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::land) enum Lines {
    Dropped,
    Kept,
}

// `sha` picked onto `root`'s HEAD (the module's doc), `lines_of` whether a task line the base holds is dropped.
pub(in crate::land) fn pick(root: &Path, sha: &str, lines_of: Lines) -> Result<Picked, String> {
    if lines_of == Lines::Dropped {
        if let Some(kept) = taken::picked(root, sha)? {
            return Ok(Picked::Done {
                kept,
                conflicted: Vec::new(),
            });
        }
    }
    let (rc, out) = git(
        root,
        &[
            "-c",
            "core.editor=true",
            "-c",
            NO_DRIVER,
            "-c",
            ledger::NO_UNION,
            "cherry-pick",
            sha,
        ],
    )?;
    if rc == 0 {
        return Ok(Picked::Done {
            kept: Vec::new(),
            conflicted: Vec::new(),
        });
    }
    let conflicted = lines(&git(root, &["diff", "--name-only", "--diff-filter=U"])?.1);
    // a pick whose every change HEAD holds already, skipped (the kept lines' pick meets it here, never in [`taken::picked`])
    if conflicted.is_empty() && skipped_empty(root)? {
        return Ok(Picked::Done {
            kept: Vec::new(),
            conflicted,
        });
    }
    if conflicted.is_empty() {
        // nothing to resolve and nothing standing: the pick refused to start (an EMPTY pick was skipped above)
        return Ok(Picked::Stopped {
            why: Stop::Refused(lines(&out).join(" | ")),
            conflicted,
        });
    }
    let mut kept = match resolve_all(root, &conflicted, sha, Form::Commit)? {
        Ok(paths) => paths,
        Err(stops) => {
            return Ok(Picked::Stopped {
                why: Stop::Unresolved(stops),
                conflicted,
            })
        }
    };
    // a task line the base holds is not filed again by the resolved pick either (464 T137)
    if lines_of == Lines::Dropped {
        kept.extend(taken::again(root, sha)?);
    }
    let (rc, out) = git(root, &CONTINUE.split(' ').collect::<Vec<_>>())?;
    if rc != 0 && !skipped_empty(root)? {
        return Ok(Picked::Stopped {
            why: Stop::Continue(lines(&out).join(" | ")),
            conflicted,
        });
    }
    Ok(Picked::Done { kept, conflicted })
}
