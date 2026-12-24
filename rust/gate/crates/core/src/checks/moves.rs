// Which of a delta's changed files only moved: same bytes, new path. A byte-identical blob at the base is exactly the claim
// "nothing in it changed".

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::git_text;

fn hash_objects(root: &Path, names: &[&String]) -> Option<Vec<String>> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(root)
        .args(["hash-object", "--stdin-paths"]);
    let input: String = names.iter().flat_map(|n| [n.as_str(), "\n"]).collect();
    let out = l7r_base::spawn::fed(&mut cmd, input).ok()?.stdout;
    let ids = String::from_utf8_lossy(&out)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    Some(ids)
}

// The subset of `names` whose working-tree content is a blob `base` already held; a missing file is never moved.
#[must_use]
pub fn moved_only(root: &Path, base: &str, names: &[String]) -> BTreeSet<String> {
    let mut present: Vec<&String> = names
        .iter()
        .filter(|n| !n.is_empty() && root.join(n).is_file())
        .collect();
    present.sort();
    present.dedup();
    let ids = if base.is_empty() || present.is_empty() {
        Vec::new()
    } else {
        hash_objects(root, &present).unwrap_or_default()
    };
    if ids.is_empty() || ids.len() != present.len() {
        return BTreeSet::new();
    }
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
        .filter(|(_, id)| have.contains(id.as_str()))
        .map(|(n, _)| n.clone())
        .collect()
}

#[cfg(test)]
mod tests;
