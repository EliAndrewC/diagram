// Which change is blamed for a failing line. Where a first-pass row names a failing line in a file that several changes of a set
// hold, the one whose commit wrote the file last is blamed, and the file is taken out of the others'; otherwise the writer and the
// rest would all be ejected alike.
//
// Where a commit of `develop` that is none of the set's wrote the file last, such as a filing of the session over a change's own
// file, the file is taken out of every change's. The row then names no change, and is answered as such a row is (`unowned.rs`).
//
// A last writer that is neither - a change picked anew on a candidate formed again, or the batch's fix-up - cannot be matched to a
// change of the set. The last change in the chain's order that holds the file then stands for it.

use std::path::Path;

use karo_gate_land_base::branches::DEVELOP;

use super::git;
use crate::attribute::{Change, Red};

// The commit that last wrote a file, and whether `develop` holds it.
type Writer = (String, bool);

// `changes`, whose commits are `shas` in the chain's order, as the rows of `reds` are to be read against them in `tree`.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change
#[must_use]
pub fn narrowed(tree: &Path, reds: &[Red], changes: &[Change], shas: &[&str]) -> Vec<Change> {
    by_writer(reds, changes, shas, &|file| {
        let args = ["log", "--no-merges", "-1", "--format=%H"];
        let sha = git(
            tree,
            &[&args[..], &["origin/main..HEAD", "--", file]].concat(),
        )
        .1;
        let sha = sha.trim().to_owned();
        let held = ["merge-base", "--is-ancestor", &sha, DEVELOP];
        let on_develop = !sha.is_empty() && git(tree, &held).0 == Some(0);
        (sha, on_develop)
    })
}

// [`narrowed`], with each file's last writer read by `writer`.
fn by_writer(
    reds: &[Red],
    changes: &[Change],
    shas: &[&str],
    writer: &dyn Fn(&str) -> Writer,
) -> Vec<Change> {
    let mut out = changes.to_vec();
    let mut files: Vec<&String> = changes.iter().flat_map(|c| &c.files).collect();
    files.sort_unstable();
    files.dedup();
    for file in files {
        if !reds.iter().any(|r| r.fails_in(file)) {
            continue;
        }
        let (sha, on_develop) = writer(file);
        let own = shas.iter().position(|s| *s == sha);
        let last = || changes.iter().rposition(|c| c.files.contains(file));
        let blamed = if on_develop { own } else { own.or_else(last) };
        for (i, c) in out.iter_mut().enumerate() {
            if Some(i) != blamed {
                c.files.retain(|f| f != file);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
