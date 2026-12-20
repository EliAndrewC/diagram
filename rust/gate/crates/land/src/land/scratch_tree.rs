// A SCRATCH TREE GOES WITH ITS BUILD DIRECTORY (494 T70): a filing, a regeneration or a landing's filing works in a tree it makes
// under a git directory (`l7r-file-staged-<pid>`, `l7r-rows-filed`) and removes at its end. The launcher compiles no `l7r-gate` or
// `l7r-rust` there (`scripts/gates/l7r-gate.sh`), but what else a command builds in it - an engine, a check - goes to the machine's
// build cache under the tree's name, where no later command reads it. WHY: on 2026-12-19 a filing's merge driver left 2 GB there.

use std::path::Path;

use super::unfinished::git;

// The scratch tree at `at`, a linked tree of `tree`'s repository, removed with its build directory.
pub(super) fn gone(tree: &Path, at: &Path) {
    let place = at.to_string_lossy();
    let _ = git(tree, &["worktree", "remove", "--force", &place]);
    target_gone(at);
}

// The build directory of the scratch tree at `at`, named for it as the launcher names one, removed where it stands.
pub(super) fn target_gone(at: &Path) {
    let bin = l7r_base::tool::gate_binary_in(&at.join("scripts/gates/l7r-gate.sh"), None);
    if let Some(target) = bin.as_deref().and_then(Path::parent).and_then(Path::parent) {
        let _ = std::fs::remove_dir_all(target);
    }
}
