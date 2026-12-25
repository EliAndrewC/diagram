// A tree that merged `staging` in itself, filed where the replay stops ([`merged`]).
//
// The replay (`replay.rs`) leaves out every merge and lays each commit on the tip alone, so a commit whose conflict the tree's own later
// merge has settled stops it again. A tree whose merge holds the tip is taken as it is ([`super::brought`]), but `staging` can move
// before the tree is filed. Its HEAD and the tip then differ only by what `staging` took since that merge, and git's merge of the two has
// that alone to settle: the same merge the stop tells the session to make by hand.

use std::path::Path;

use super::super::unfinished::{git, merge_tree};
use super::replay::NOT_OWN;
use super::{must, on_first_parent_line};

// `head` merged onto `tip` as a commit with `tip` its first parent and `subject` its message, and how; none where the replay's stop
// stands: the tree never merged `staging` in, it holds commits of [`NOT_OWN`]'s that `tip` lacks, or the merge has a conflict.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_merge_taken
pub(super) fn merged(
    tree: &Path,
    head: &str,
    tip: &str,
    subject: &str,
) -> Result<Option<(String, String)>, String> {
    // where the tree left `staging`: on its own first-parent line, it has merged nothing of `staging`'s since
    let base = must(tree, &["merge-base", head, tip])?;
    if on_first_parent_line(tree, head, &base)? || brings_others(tree, head, tip)? {
        return Ok(None);
    }
    let merge = merge_tree(tree, &[], None, [tip, head])?;
    if merge.rc != 0 {
        return Ok(None);
    }
    let made = must(
        tree,
        &[
            "commit-tree",
            &merge.tree,
            "-p",
            tip,
            "-p",
            head,
            "-m",
            subject,
        ],
    )?;
    let how = "merged, staging's tip kept first: the replay stops on what the clone's own merge of staging settled";
    Ok(Some((made, how.to_owned())))
}

// Whether `head` holds a commit of one of [`NOT_OWN`]'s refs that `tip` lacks, which a merge would bring onto `staging`.
fn brings_others(tree: &Path, head: &str, tip: &str) -> Result<bool, String> {
    let past = |more: &[String]| -> Result<String, String> {
        let not_tip = format!("^{tip}");
        let mut args = vec!["rev-list", "--count", head, &not_tip];
        args.extend(more.iter().map(String::as_str));
        must(tree, &args)
    };
    let mut others = Vec::new();
    for r in NOT_OWN {
        if git(tree, &["rev-parse", "-q", "--verify", r])?.0 == 0 {
            others.push(format!("^{r}"));
        }
    }
    Ok(past(&[])? != past(&others)?)
}
