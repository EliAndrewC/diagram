// Is this edit an engine edit? The guard asks it only once a map review or a roll is live. The answer belongs to `delta::is_engine`, the
// one list of engine paths. An edit of a comment alone waits like any other.

use std::path::Path;

use l7r_gate_tree::delta;

// The path with its existing part resolved, the rest kept: a new file or package has no real path of its own.
fn real(path: &Path) -> std::path::PathBuf {
    for above in path.ancestors() {
        if let Ok(found) = std::fs::canonicalize(above) {
            return found.join(path.strip_prefix(above).unwrap_or(Path::new("")));
        }
    }
    path.to_owned()
}

// Whether an edit of `path` is an edit of the engine of the tree at `root`: none in a tree that is not this project's.
// PROCESS: REVIEWED_TREE_FROZEN.engine_edit_waits
pub(super) fn waits(root: &Path, path: &Path) -> bool {
    let (full, top) = (real(path), real(root));
    let ours = root.join("scripts/gates/l7r-gate.sh").is_file();
    let rel = full.strip_prefix(top).ok().filter(|_| ours);
    rel.is_some_and(|rel| delta::is_engine(&rel.to_string_lossy()))
}

#[cfg(test)]
mod tests;
