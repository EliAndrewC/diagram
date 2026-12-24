// The process claims' two files in a conflict: the index (`docs/process/claims-index.json`) merged key by key, and the decision blocks
// its rows cite (`docs/process/claims-blocks.json`) written after it. Two close-outs in flight add rows at neighboring keys, and git's
// text merge then stops both files (519 T68, 2026-12-24). What each key becomes is ruled where the files are written
// (`rust/gate/crates/claims/src/claims/process/merge.rs`); here the sides are read and the blocks file is put beside the index.

use std::path::Path;

use l7r_gate_claims::claims::process::merge;
pub(super) use l7r_gate_claims::claims::process::{BLOCKS, INDEX};

use super::super::unfinished::git;

// The rules' names, as the carry's last line gives them.
pub(super) const BY_KEY: &str = "each claim's row by key";
const CITED: &str = "the blocks the merged index cites";

// The blocks as each place that may hold a cited one has them: the index's stages, HEAD and the commit carried, a place with no such
// file left out. All are read whether the file conflicted or not, because a side whose rows are kept can have lost its blocks to git's
// clean merge.
fn held(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    let mut sides = Vec::new();
    for at in [":0", ":2", ":3", "HEAD", sha] {
        let (rc, text) = git(root, &["show", &format!("{at}:{BLOCKS}")])?;
        if rc == 0 {
            sides.push(text);
        }
    }
    Ok(sides)
}

// Why the blocks of `unmerged`'s conflict cannot be joined, as a stop names its path; `None` where they can, or where neither of the two
// files is unmerged. Asked before anything is written, since a stop leaves every path as it was.
pub(super) fn stop(root: &Path, sha: &str, unmerged: &[String]) -> Result<Option<String>, String> {
    if !concerned(unmerged) {
        return Ok(None);
    }
    let joined = merge::blocks("{}", &held(root, sha)?);
    Ok(joined.err().map(|why| format!("{BLOCKS} ({why})")))
}

fn concerned(unmerged: &[String]) -> bool {
    unmerged.iter().any(|p| p == INDEX || p == BLOCKS)
}

// The blocks file written and staged for the index as it now stands staged, where either file is one of `unmerged`: also where git
// merged the blocks with no conflict, since the index's rule can keep a row whose blocks the other side had dropped. The file with its
// rule; `None` where it already stood so.
pub(super) fn written(
    root: &Path,
    sha: &str,
    unmerged: &[String],
) -> Result<Option<String>, String> {
    if !concerned(unmerged) {
        return Ok(None);
    }
    let (rc, index) = git(root, &["show", &format!(":0:{INDEX}")])?;
    // with no index no row cites a block
    let index = if rc == 0 { &*index } else { "{}" };
    let text = merge::blocks(index, &held(root, sha)?)?;
    if git(root, &["show", &format!(":0:{BLOCKS}")])? == (0, text.clone()) {
        return Ok(None);
    }
    std::fs::write(root.join(BLOCKS), text).map_err(super::super::io)?;
    git(root, &["add", "--", BLOCKS])?;
    Ok(Some(format!("{BLOCKS} ({CITED})")))
}
