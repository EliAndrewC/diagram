// The swap of a commit that an ejection made, its revert or a change carried back. A commit is made from the whole tree and takes seconds,
// more under load, while hand-ins move `staging` as often: made anew after each lost swap, it can lose them all. Most moves touch none of
// its files, and for those the same change is laid on the new tip by git's merge of the trees alone.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use karo_gate_core::spec_dir;

use super::super::branches::{self, Swap};
use super::super::unfinished::{lines, merge_tree};
use super::{between, must, TAKE_TRIES};

// Moves `branch` from `old` to `made`, a commit on `old` at which the tree stands. After a lost swap the commit is laid on the tip that
// stands ([`laid`]) and the swap is tried again, unless `whole` says that this tip needs it made anew. Each lost swap is counted in
// `tries`. Returns the commit the branch moved to, the tree on it; or the tip on which the caller makes its commit anew, or gives up where
// `tries` has come to [`TAKE_TRIES`].
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert, RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back
pub(super) fn swapped(
    tree: &Path,
    branch: &str,
    (mut made, mut old): (String, String),
    tries: &mut usize,
    whole: &dyn Fn(&str) -> bool,
) -> Result<Result<String, String>, String> {
    loop {
        between();
        let tip = match branches::advance(tree, branch, &made, &old)? {
            Swap::Moved => return Ok(Ok(made)),
            Swap::Lost(tip) => tip,
        };
        *tries += 1;
        if *tries == TAKE_TRIES || whole(&tip) {
            return Ok(Err(tip));
        }
        match laid(tree, &made, &old, &tip)? {
            Some(again) => (made, old) = (again, tip),
            None => return Ok(Err(tip)),
        }
    }
}

// The change of `made`, a commit on `old`, committed on `tip` under the same message, the tree standing on it. None where the move from
// `old` to `tip` touched one of its files or a feature it changes, whose folder may have moved, or where the trees do not merge.
pub(super) fn laid(
    tree: &Path,
    made: &str,
    old: &str,
    tip: &str,
) -> Result<Option<String>, String> {
    let changed = |to: &str| {
        must(tree, &["diff", "--no-renames", "--name-only", old, to]).map(|out| lines(&out))
    };
    let (moved, own) = (changed(tip)?, changed(made)?);
    let features = |paths: &[String]| -> BTreeSet<String> {
        let of = |p: &String| Some(spec_dir::feature_of(p)?.0.to_owned());
        paths.iter().filter_map(of).collect()
    };
    let files: HashSet<&String> = own.iter().collect();
    if moved.iter().any(|p| files.contains(p)) || !features(&moved).is_disjoint(&features(&own)) {
        return Ok(None);
    }
    let merge = merge_tree(tree, &[], Some(old), [tip, made])?;
    if merge.rc != 0 {
        return Ok(None);
    }
    let message = must(tree, &["log", "-1", "--format=%B", made])?;
    let args = ["commit-tree", &merge.tree, "-p", tip, "-m", message.trim()];
    let again = must(tree, &args)?.trim().to_owned();
    // before the swap, so that a checkout that fails leaves the branch unmoved
    must(tree, &["checkout", "-q", "--detach", &again])?;
    Ok(Some(again))
}
