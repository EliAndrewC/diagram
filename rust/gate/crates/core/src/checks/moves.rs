// Which of a delta's changed files only moved: same bytes, new path. A byte-identical blob at the base is exactly the claim
// "nothing in it changed".

use std::collections::BTreeSet;
use std::path::Path;

use super::git_text;

// The subset of `names` whose working-tree content is a blob `base` already held; a missing file is never moved.
#[must_use]
pub fn moved_only(root: &Path, base: &str, names: &[String]) -> BTreeSet<String> {
    let mut present: Vec<&String> = names
        .iter()
        .filter(|n| !n.is_empty() && root.join(n).is_file())
        .collect();
    present.sort();
    present.dedup();
    if base.is_empty() || present.is_empty() {
        return BTreeSet::new();
    }
    let asks: Vec<&str> = present.iter().map(|n| n.as_str()).collect();
    let Ok(ids) = crate::blobs::here(root, &asks) else {
        return BTreeSet::new();
    };
    let listed = git_text(root, &["ls-tree", "-r", base]);
    let have: BTreeSet<&str> = listed
        .lines()
        .filter_map(|l| {
            l.split_whitespace()
                .collect::<Vec<_>>()
                .get(2)
                .copied()
                .filter(|_| l.split_whitespace().nth(1) == Some("blob"))
        })
        .collect();
    present
        .into_iter()
        .zip(ids)
        .filter(|(_, id)| id.as_deref().is_some_and(|id| have.contains(id)))
        .map(|(n, _)| n.clone())
        .collect()
}

#[cfg(test)]
mod tests;
