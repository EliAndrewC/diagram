// One writer's change laid onto another's text. The headless tier-cycle commits its filings in the coordinator's tree while the session
// holds uncommitted lines there, so two steps lay a change of one writer onto a text the other moved: the carry's own filings onto
// HEAD (`rust/gate/crates/lane_dispatch/src/review/own.rs`), and the session's uncommitted edits onto the tip a filing moved the clone
// to (`rust/gate/crates/land_filing/src/file_staged/carried.rs`). `git merge-file` alone is not enough: it calls two insertions at one
// place a conflict, and both writers file their task boxes at one place, before the same line or at the file's end.
//
// So a three-way merge comes first. Where it conflicts and the change only inserts lines, each run of inserted lines is put before the
// line it was inserted before (found once in the other text) or at the end. Anything else does not lay: a line rewritten or removed, an
// anchor found twice or not at all, a text with no final newline to append after. The caller then leaves things as they stand and says
// so.

use std::path::Path;
use std::process::Command;

// `onto` with `base` -> `changed` laid on it; None where neither the merge nor the insertions lay it. `scratch` is the directory its
// three sides are written to for `git merge-file`.
//
// # Errors
//
// A side that cannot be written in `scratch`, or `git merge-file` that cannot be started.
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
    let out = l7r_base::spawn::output(
        Command::new(super::unfinished::program("merge-file"))
            .current_dir(scratch)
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

// `onto` with the lines `changed` inserts into `base` put before the line each run was inserted before, or at its end, less the lines
// `onto` already holds ([`fresh`]). None where `changed` does more than insert, an anchor is not found exactly once, or `onto` has no
// final newline to append after.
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
        let run = fresh(run, &out, &base);
        out.splice(place..place, run);
    }
    Some(out.concat())
}

// `run` without the lines `onto` already holds: the session may have committed one of the carry's boxes before the carry commits them
// all, and that box would then stand twice. A task's line - its box or its plan heading, [`names_task`] - that is new to `base` and
// found once in `onto` is already laid, and with it the run's lines that stand beside it there in the same order. After it that is any
// line; before it only blank lines (a plan stub's separators), since the line above it in `onto` may be the last line of another box
// and match one of this run's own. Only a task's line starts such a match: a blank line or a table's rule found once is no filing.
fn fresh<'a>(run: &[&'a str], onto: &[&str], base: &[&str]) -> Vec<&'a str> {
    let mut keep = vec![true; run.len()];
    for s in 0..run.len() {
        let mut found = (0..onto.len()).filter(|&i| onto[i] == run[s]);
        let new = keep[s] && names_task(run[s]) && !base.contains(&run[s]);
        let (Some(p), None, true) = (found.next(), found.next(), new) else {
            continue;
        };
        let back = (1..=s.min(p))
            .take_while(|&b| {
                keep[s - b] && run[s - b].trim().is_empty() && run[s - b] == onto[p - b]
            })
            .count();
        let ahead = (s..run.len())
            .zip(p..onto.len())
            .take_while(|&(r, o)| keep[r] && run[r] == onto[o])
            .count();
        keep[s - back..s + ahead].fill(false);
    }
    run.iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(l, _)| *l)
        .collect()
}

// A line that opens with a task's id, `T<digits>`, after a box's or a heading's marks (`- [ ] T168 ...`, `### T168 (...)`).
fn names_task(line: &str) -> bool {
    let rest = line.trim_start_matches(['#', '-', ' ', '[', ']']);
    rest.strip_prefix(['T', 'S'])
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
