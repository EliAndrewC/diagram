//! ONE WRITER'S CHANGE LAID ONTO ANOTHER'S TEXT (468 T139; lane-143 and lane-144, 2026-12-03): the headless tier-cycle runs in the
//! coordinator's tree while the session holds uncommitted lines there. Two steps lay a change of one writer onto a text the other
//! moved: the carry's own filings onto HEAD (`lane`'s `review/own.rs`, 468 T117) and the session's uncommitted edits onto the
//! `staging` tip a filing moved the clone to (`file_staged.rs`'s `filed_aside`). Both took `git merge-file` alone, which calls two
//! insertions at one place a conflict - the session's task box and the carry's, each put before the GM's line or at the file's end
//! - so the carry committed nothing (lane-143, `DO=fixed` exit 1) and the clone stayed behind `staging` (lane-144).
//!
//! So a three-way merge first; where it conflicts and the change only INSERTS lines, each run of inserted lines is put before the
//! line it was inserted before (found once in the other text) or at its end. Anything else - a line rewritten or removed, an anchor
//! found twice or not at all, a text with no final newline to append after - does not lay, and the caller leaves things as they
//! stand and says so.

use std::path::Path;
use std::process::Command;

/// `onto` with `base` -> `changed` laid on it (the module's doc): None where neither the merge nor the insertions lay it; `scratch`
/// the directory its three sides are written to for `git merge-file`.
///
/// # Errors
///
/// A side that cannot be written in `scratch`, or `git merge-file` that cannot be started.
pub fn lay(
    scratch: &Path,
    onto: &str,
    base: &str,
    changed: &str,
) -> Result<Option<String>, String> {
    let files = ["onto", "base", "changed"]
        .map(|n| scratch.join(format!("l7r-lay-{}-{n}", std::process::id())));
    for (f, text) in files.iter().zip([onto, base, changed]) {
        std::fs::write(f, text).map_err(|e| format!("{}: {e}", f.display()))?;
    }
    let out = l7r_shared::spawn::output(
        Command::new(super::unfinished::program("merge-file"))
            .arg("merge-file")
            .arg("-p")
            .args(&files),
    );
    for f in &files {
        let _ = std::fs::remove_file(f);
    }
    let out = out.map_err(|e| format!("git merge-file: {e}"))?;
    if out.status.success() {
        return Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()));
    }
    Ok(inserted(onto, base, changed))
}

/// `onto` with the lines `changed` inserts into `base` put beside the line each run was inserted before, or at its end; None where
/// `changed` does more than insert, an anchor is not found exactly once, or `onto` has no final newline to append after.
fn inserted(onto: &str, base: &str, changed: &str) -> Option<String> {
    let base: Vec<&str> = base.split_inclusive('\n').collect();
    // each run of inserted lines with the index in `base` of the line it stands before (`base.len()` for the end)
    let mut runs: Vec<(usize, Vec<&str>)> = Vec::new();
    let mut at = 0;
    for line in changed.split_inclusive('\n') {
        if base.get(at) == Some(&line) {
            at += 1;
        } else if let Some((_, run)) = runs.last_mut().filter(|(k, _)| *k == at) {
            run.push(line);
        } else {
            runs.push((at, vec![line]));
        }
    }
    if at < base.len() || (!onto.is_empty() && !onto.ends_with('\n')) {
        return None;
    }
    let mut out: Vec<&str> = onto.split_inclusive('\n').collect();
    // the last run first, so an earlier run's anchor is looked for in `onto`'s own lines
    for (k, run) in runs.iter().rev() {
        let place = match base.get(*k) {
            None => out.len(),
            Some(anchor) => {
                let mut found = (0..out.len()).filter(|&i| out[i] == *anchor);
                let first = found.next()?;
                found.next().is_none().then_some(first)?
            }
        };
        out.splice(place..place, run.iter().copied());
    }
    Some(out.concat())
}

#[cfg(test)]
mod tests;
