// One change taken out of a tree by its revert, or by a revert commit's own diff, for the callers that eject nothing: a bisection's
// prefix run without an ejected change, a batch's candidate formed again, and a fix taken back off `develop`. The files that come
// apart are settled as an ejection's are ([`super::apart`]).

use std::path::Path;

use super::{git, kept, lines, lists, must, one, put_back};

// Whether `act`, given the tree's index as it stood, applied its change. Where it did not, the tree is put back to that index, so what
// an earlier call left uncommitted there stays.
fn or_as_it_was(
    tree: &Path,
    act: impl FnOnce(&str) -> Result<bool, String>,
) -> Result<bool, String> {
    let before = must(tree, &["write-tree"])?.trim().to_owned();
    let done = act(&before);
    if done != Ok(true) {
        let staged = ["diff", "--cached", "--name-only", "--no-renames", &before];
        let mut paths = lines(&must(tree, &staged)?);
        paths.dedup();
        put_back(tree, &before, &paths)?;
    }
    done
}

// Lays the diff of `sha` on `tree`, uncommitted: false, the tree as it was, where it stops.
//
// # Errors
//
// A git call that fails, or an index that is unmerged already.
pub fn picked(tree: &Path, sha: &str) -> Result<bool, String> {
    or_as_it_was(tree, |_| {
        Ok(git(tree, &["cherry-pick", "--no-commit", sha])?.0 == 0)
    })
}

// Reverts `sha` in `tree`, uncommitted, the decisions' lists written again; with `record`, the record is left as it was. False, the
// tree as it was, where the revert stops.
//
// # Errors
//
// A git call that fails, or a list that cannot be written.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop
pub fn alone(tree: &Path, sha: &str, record: bool) -> Result<bool, String> {
    let done = or_as_it_was(tree, |before| {
        if one(tree, before, sha, &[])?.is_err() {
            return Ok(false);
        }
        if record {
            kept(tree, before, &[])?;
        }
        lists(tree, before)?;
        Ok(true)
    });
    git(tree, &["revert", "--quit"])?;
    done
}
