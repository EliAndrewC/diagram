// THE CHANGE THAT LAST WROTE A FAILING LINE'S FILE IS THE ONE BLAMED (494 T74): a first-pass row naming a failing line in a file
// several changes of a set hold is read against the one whose commit wrote the file last, the file taken out of the others' - and
// out of every change's where a commit of `develop` that is none of the set's wrote it last, the session's filing over a change's
// own file, so the row names no change and the batch ends on it (`unowned`). Each was ejected before, the writer and the rest
// alike. A last writer that is neither - a change picked anew on a candidate formed again, the batch's fix-up - is not known for
// one of the set, so the last of the changes holding the file stands for it, their order the chain's.

use std::path::Path;

use l7r_gate_land::land::branches::DEVELOP;

use super::git;
use crate::attribute::{Change, Red};

// The commit that last wrote a file, and whether `develop` holds it.
type Writer = (String, bool);

// `changes`, of the commits `shas` in the chain's order, as the rows of `reds` are read against them in `tree` (the module's doc).
pub(super) fn narrowed(
    tree: &Path,
    reds: &[Red],
    changes: &[Change],
    shas: &[&str],
) -> Vec<Change> {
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

// [`narrowed`], each file's last writer read by `writer`.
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
