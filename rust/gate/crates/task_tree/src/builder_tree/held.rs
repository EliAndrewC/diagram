// A tree's held paths: what bringing a tree to a target would lose. A git that did not start holds the tree rather than reading as
// nothing held.

use std::path::Path;

use l7r_gate_core::blobs;

// The uncommitted paths of `tree` whose content is not `target`'s: what bringing it to `target` would lose ([`held_of`]).
pub fn held(tree: &Path, target: &str) -> Vec<String> {
    let status = crate::git_out(
        tree,
        &["status", "--porcelain", "--no-renames", "-uall", "-z"],
    );
    held_of(status, &|paths| {
        differing(
            paths,
            blobs::here(tree, paths),
            blobs::at(tree, target, paths),
        )
    })
}

// Those of `paths` whose blob `here` is not its blob `there`. A read that failed tells no sameness, so every path is held: two failed
// reads would else compare as the same empty answer, and the paths as nothing to lose.
pub(super) fn differing(
    paths: &[&str],
    here: Result<Vec<Option<String>>, String>,
    there: Result<Vec<Option<String>>, String>,
) -> Vec<String> {
    let same: Vec<bool> = match (here, there) {
        (Ok(here), Ok(there)) => here.iter().zip(&there).map(|(h, t)| h == t).collect(),
        _ => vec![false; paths.len()],
    };
    let each = paths.iter().zip(same).filter(|(_, same)| !same);
    each.map(|(p, _)| (*p).to_owned()).collect()
}

// [`held`]'s answer from its `git status` and its test of the paths it names, `differing`. A status that did not start (its tries spent,
// `l7r_base::spawn`) is one line saying so in place of the paths. Read as an empty status, it would let a handout check the tree out
// over a parked task's work, and a release move it.
pub(super) fn held_of(
    status: std::io::Result<std::process::Output>,
    differing: &dyn Fn(&[&str]) -> Vec<String>,
) -> Vec<String> {
    match status {
        Err(e) => vec![format!(
            "(git status did not start: {e} - its paths unread, so the tree is held)"
        )],
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stdout);
            let paths: Vec<&str> = said.split('\0').filter_map(|e| e.get(3..)).collect();
            differing(&paths)
        }
    }
}
