//! THE SESSION'S UNCOMMITTED EDITS CARRIED ONTO THE TIP (468 T139; lane-144, 2026-12-03 15:22Z): the headless tier-cycle's
//! `COMMITTED=1` filing moved `staging`, but the session held uncommitted lines in a tasks.md and a plan.md the tip had changed too,
//! so the clone's plain checkout of the tip stopped and the clone stayed behind `staging` until the session committed by hand.
//! Where each such file's change - HEAD's text to the tree's - lays onto the tip's text (`lay`), the file is put back to HEAD's
//! text, the tip checked out, and the laid text written: the clone at the tip, the edits still uncommitted. A file staged, gone
//! from the tree, the tip or HEAD, or one that does not lay leaves everything as it stands, and the caller says so. An error once a
//! file was put back to HEAD's text (a write, or the checkout's start) writes each file's own text back, as far as it can, before it
//! is returned (review f206) - the laid text once the checkout moved the clone, the error then saying it moved (review f207).

use std::path::Path;

use super::super::lay::lay;
use super::super::take_main::common_dir;
use super::super::unfinished::{git, lines};

/// The clone at `tree` moved from `head` to `to`, its uncommitted edits of the files both changed carried (the module's doc):
/// whether it moved.
///
/// # Errors
///
/// A git call that cannot be started, or a file that cannot be read or written once the move began.
pub(super) fn carried(tree: &Path, head: &str, to: &str) -> Result<bool, String> {
    let dirty = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    let moved = lines(&git(tree, &["diff", "--no-renames", "--name-only", head, to])?.1);
    let staged = lines(&git(tree, &["diff", "--cached", "--no-renames", "--name-only"])?.1);
    let both: Vec<&String> = dirty.iter().filter(|p| moved.contains(p)).collect();
    if both.is_empty() || both.iter().any(|p| staged.contains(p)) {
        return Ok(false);
    }
    let scratch = common_dir(tree)?;
    let mut laid = Vec::new();
    for p in both {
        let Ok(ours) = std::fs::read_to_string(tree.join(p)) else {
            return Ok(false);
        };
        let (Some(base), Some(theirs)) = (shown(tree, head, p)?, shown(tree, to, p)?) else {
            return Ok(false);
        };
        let Some(text) = lay(&scratch, &theirs, &base, &ours)? else {
            return Ok(false);
        };
        laid.push((p, ours, base, text));
    }
    let write =
        |p: &str, text: &str| std::fs::write(tree.join(p), text).map_err(|e| format!("{p}: {e}"));
    let moved = laid
        .iter()
        .try_for_each(|(p, _, base, _)| write(p, base))
        .and_then(|()| Ok(git(tree, &["checkout", "-q", "--detach", to])?.0 == 0));
    let at_to = moved == Ok(true);
    let put = moved.and_then(|moved| {
        laid.iter()
            .try_for_each(|(p, ours, _, text)| write(p, if moved { text } else { ours }))
            .map(|()| moved)
    });
    put.map_err(|e| {
        // an error once the first base was written gives each file its own text back, as far as it can (review f206): the
        // session's where the clone stayed, the laid text where it moved, so no file undoes the tip's change (review f207)
        for (p, ours, _, text) in &laid {
            let _ = write(p, if at_to { text } else { ours });
        }
        if at_to {
            format!("{e} - the clone moved to {to}: that file's edit is not written, the other files' laid on it")
        } else {
            e
        }
    })
}

/// `path` as commit `rev` holds it, None where it does not.
fn shown(tree: &Path, rev: &str, path: &str) -> Result<Option<String>, String> {
    let (rc, out) = git(tree, &["show", &format!("{rev}:{path}")])?;
    Ok((rc == 0).then_some(out))
}

#[cfg(test)]
mod tests;
