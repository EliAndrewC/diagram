// Which kept build of the tools runs: the one `make running-build` named, else develop's newest good one. The shell's `tools_run`
// (`scripts/hooks/lib/tool-source.sh`) answers the same.

use std::path::{Path, PathBuf};

// The link of the running build in the tools' directory `tools`: `running` where one is named, else `good`.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
#[must_use]
pub fn link(tools: &Path) -> PathBuf {
    let running = tools.join("running");
    if running.join("commit").exists() {
        running
    } else {
        tools.join("good")
    }
}

// The launcher that starts one of our programs for `tree`: the tree's own, else, in a project that holds no `scripts/`, that of the kept
// build this program was started from (`L7R_GATE_STARTED`), which answers for the project its `L7R_PROJECT_TREE` names.
#[must_use]
pub fn launcher(tree: &Path) -> PathBuf {
    launcher_of(
        tree,
        std::env::var_os("L7R_GATE_STARTED").map(PathBuf::from),
    )
}

fn launcher_of(tree: &Path, started: Option<PathBuf>) -> PathBuf {
    const AT: &str = "scripts/gates/l7r-gate.sh";
    let own = tree.join(AT);
    let kept = || Some(started?.parent()?.join(AT)).filter(|k| k.is_file());
    if own.is_file() {
        own
    } else {
        kept().unwrap_or(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a tool that goes on following develop's newest build once a running one is named, or a link whose build is gone.
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    #[test]
    fn the_named_build_goes_before_the_newest_one() {
        let d = crate::tempdir::TempDir::new("kept-build");
        let t = d.path();
        assert_eq!(link(t), t.join("good"));
        std::os::unix::fs::symlink("good.0123", t.join("running")).unwrap();
        assert_eq!(link(t), t.join("good"), "its build is gone");
        std::fs::create_dir(t.join("good.0123")).unwrap();
        std::fs::write(t.join("good.0123/commit"), "0123\n").unwrap();
        assert_eq!(link(t), t.join("running"));
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a record search, page fetch or crop that dies in a project with no launcher of its own, and one that leaves a tree's own.
    #[test]
    fn a_project_with_no_scripts_is_served_by_the_build_that_started_the_program() {
        let d = crate::tempdir::TempDir::new("kept-launcher");
        let (build, tree) = (d.path().join("good.0123"), d.path().join("project"));
        let at = |p: &Path| p.join("scripts/gates/l7r-gate.sh");
        let started = Some(build.join("l7r-gate"));
        assert_eq!(launcher_of(&tree, started.clone()), at(&tree), "none kept");
        for p in [&build, &tree] {
            assert_eq!(launcher_of(&tree, None), at(&tree));
            std::fs::create_dir_all(p.join("scripts/gates")).unwrap();
            std::fs::write(at(p), "").unwrap();
            assert_eq!(launcher(p), at(p), "its own");
            let serves = if p == &build { &build } else { &tree };
            assert_eq!(launcher_of(&tree, started.clone()), at(serves));
        }
    }
}
