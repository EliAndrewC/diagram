// A staged path that nobody staged: the index holds what an earlier HEAD of this tree held there, while the file on disk is HEAD's own.
// A program that writes back an index it read before a filing moved HEAD leaves one: `git status` did, until git's check against that
// was turned on again (`index.skipHash`, `builder_tree/large.rs`), and a checkout keeps such an entry. A filing would stop on it as
// unfinished work, or commit it and undo what the later commit did, so the index is put back to HEAD's there.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_core::blobs;
use karo_gate_reviews::reviews::clone_lock;

use super::super::unfinished::{git, index_paths, lines};
use super::must;

// How many of the tree's former HEADs are looked at: a stale entry is of the last few filings, a deliberate one mostly of none.
// PROCESS: GUESS
const FORMER: &str = "-50";

// The staged paths of `tree` that are stale (the file's opening comment).
fn found(tree: &Path) -> Result<Vec<String>, String> {
    let staged = index_paths(tree)?.1;
    // a name git quotes is left as it stands, for the refusal to name
    let staged: Vec<&str> = staged
        .iter()
        .map(String::as_str)
        .filter(|p| !p.starts_with('"'))
        .collect();
    if staged.is_empty() {
        return Ok(Vec::new());
    }
    let here = blobs::here(tree, &staged)?;
    let head = blobs::at(tree, "HEAD", &staged)?;
    let mut left = Vec::new();
    for ((path, here), head) in staged.into_iter().zip(here).zip(head) {
        if here == head {
            let (rc, id) = git(tree, &["rev-parse", "-q", "--verify", &format!(":{path}")])?;
            let index = (rc == 0).then(|| id.trim().to_owned());
            // the same text staged is a change of mode, somebody's own
            if index != head {
                left.push((path, index));
            }
        }
    }
    if left.is_empty() {
        return Ok(Vec::new());
    }
    let paths: Vec<&str> = left.iter().map(|(p, _)| *p).collect();
    let mut stale = BTreeSet::new();
    let former = lines(&must(tree, &["log", "-g", "--format=%H", FORMER, "HEAD"])?);
    for rev in former.iter().collect::<BTreeSet<_>>() {
        let then = blobs::at(tree, rev, &paths)?;
        let same = left.iter().zip(then).filter(|((_, i), then)| i == then);
        stale.extend(same.map(|((p, _), _)| (*p).to_owned()));
    }
    Ok(stale.into_iter().collect())
}

// The stale paths of `tree` put back to HEAD's text in the index, under the tree's commit lock, the file on disk not touched; which.
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick
pub(super) fn put_right(tree: &Path) -> Result<Vec<String>, String> {
    if found(tree)?.is_empty() {
        return Ok(Vec::new());
    }
    // asked again under the lock: a tool's commit made just now has the index follow it before it lets go
    // PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
    let _lock = clone_lock::held(tree, "make file-staged", clone_lock::WAIT)?;
    let stale = found(tree)?;
    if !stale.is_empty() {
        let mut args = vec!["--literal-pathspecs", "reset", "-q", "HEAD", "--"];
        args.extend(stale.iter().map(String::as_str));
        must(tree, &args)?;
    }
    Ok(stale)
}
