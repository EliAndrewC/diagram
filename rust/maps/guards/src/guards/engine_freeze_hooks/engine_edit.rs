// Is this edit an engine edit? The guard asks it only once a map review or a roll is live. The answer belongs to `delta::is_engine`, the
// one list of engine paths. An edit of a comment alone waits like any other.

use std::path::Path;

use karo_gate_tree::delta;

// The path with its existing part resolved, the rest kept: a new file or package has no real path of its own.
fn real(path: &Path) -> std::path::PathBuf {
    for above in path.ancestors() {
        if let Ok(found) = std::fs::canonicalize(above) {
            return found.join(path.strip_prefix(above).unwrap_or(Path::new("")));
        }
    }
    path.to_owned()
}

// The folder of the settlement stages, by which a tree is known for the map project's: its launcher may stand in the running build.
pub(super) const OURS: &str = "rust/phases";

// Whether an edit of `path` is an edit of the engine of the tree at `root`: none in a tree that is not this project's.
// PROCESS: REVIEWED_TREE_FROZEN.engine_edit_waits
pub(super) fn waits(root: &Path, path: &Path) -> bool {
    let (full, top) = (real(path), real(root));
    let ours = root.join(OURS).is_dir();
    let rel = full.strip_prefix(top).ok().filter(|_| ours);
    rel.is_some_and(|rel| delta::is_engine(&rel.to_string_lossy()))
}

#[cfg(test)]
mod tests;
