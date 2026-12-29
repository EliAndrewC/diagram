// Which kept build of the tools runs: the one `make running-build` named, else develop's newest good one. The shell's `tools_run`
// (`scripts/hooks/lib/tool-source.sh`) answers the same.

use std::path::{Path, PathBuf};
use std::process::Command;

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

// The launcher of our programs, from a tree's top.
pub const LAUNCHER: &str = "scripts/gates/karo-gate.sh";

// The shared tools' directory: `KARO_TOOLS_DIR`, else the account's own; none where the account has no home.
#[must_use]
pub fn tools() -> Option<PathBuf> {
    let named = karo_text::env::opt("KARO_TOOLS_DIR").filter(|v| !v.is_empty());
    let own = || Some(crate::tool::account_home()?.join(".cache/l7r-tools"));
    named.map(PathBuf::from).or_else(own)
}

// The launcher that starts one of our programs for `tree`, as [`script`] finds it. A kept one answers for the project its
// `KARO_PROJECT_TREE` names.
#[must_use]
pub fn launcher(tree: &Path) -> PathBuf {
    script(tree, LAUNCHER)
}

// `asked`, which starts [`launcher`]'s for `tree`, answered for that tree. A kept build's launcher answers for the project it is told, by a
// hook its main checkout and by a recipe the tree `make` runs in, so one asked about a work tree would answer for another.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
pub fn serve<'a>(asked: &'a mut Command, tree: &Path) -> &'a mut Command {
    match told(tree) {
        Some((name, tree)) => asked.env(name, tree),
        None => asked,
    }
}

// What [`serve`] sets for `tree`, as the variable and its value: for a command that is written out, or that another function starts. None
// where the tree has a launcher of its own.
#[must_use]
pub fn told(tree: &Path) -> Option<(&'static str, PathBuf)> {
    if tree.join(LAUNCHER).is_file() {
        return None;
    }
    let tree = std::path::absolute(tree).unwrap_or_else(|_| tree.to_path_buf());
    Some(("KARO_PROJECT_TREE", tree))
}

// The command that starts [`launcher`]'s for `tree`, no words given yet.
#[must_use]
pub fn start(tree: &Path) -> Command {
    let mut asked = Command::new(launcher(tree));
    serve(&mut asked, tree);
    asked
}

// Our script `rel` for `tree`: the tree's own, else, in a project that holds none of ours, that of the kept build this program was started
// from (`KARO_GATE_STARTED`), else that of the running build.
#[must_use]
pub fn script(tree: &Path, rel: &str) -> PathBuf {
    let started = karo_text::env::opt("KARO_GATE_STARTED").map(PathBuf::from);
    script_of(tree, rel, started, tools())
}

fn script_of(tree: &Path, rel: &str, started: Option<PathBuf>, tools: Option<PathBuf>) -> PathBuf {
    let own = tree.join(rel);
    let started = started.and_then(|s| Some(s.parent()?.to_path_buf()));
    let running = tools.map(|t| link(&t));
    let kept = started.into_iter().chain(running).map(|b| b.join(rel));
    let mut all = std::iter::once(own.clone()).chain(kept);
    all.find(|s| s.is_file()).unwrap_or(own)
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
        let at = |p: &Path| p.join("scripts/gates/karo-gate.sh");
        let started = Some(build.join("karo-gate"));
        let served = |t: &Path, by: Option<PathBuf>| script_of(t, LAUNCHER, by, None);
        assert_eq!(served(&tree, started.clone()), at(&tree), "none kept");
        for p in [&build, &tree] {
            assert_eq!(served(&tree, None), at(&tree));
            std::fs::create_dir_all(p.join("scripts/gates")).unwrap();
            std::fs::write(at(p), "").unwrap();
            assert_eq!(launcher(p), at(p), "its own");
            let serves = if p == &build { &build } else { &tree };
            assert_eq!(served(&tree, started.clone()), at(serves));
        }
        // a hook's guard is started by no gate: the running build's
        std::os::unix::fs::symlink("good.0123", d.path().join("good")).unwrap();
        let other = d.path().join("other");
        let by_hook = script_of(&other, LAUNCHER, None, Some(d.path().to_path_buf()));
        assert_eq!(by_hook, at(&d.path().join("good")));
    }

    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // Catches a kept launcher asked about a work tree that answers for the main checkout, and a tree's own told of another project.
    #[test]
    fn the_kept_launcher_is_told_the_tree_it_is_asked_about() {
        let d = crate::tempdir::TempDir::new("kept-told");
        let told = |tree: &Path| {
            let asked = start(tree);
            let mut all = asked.get_envs();
            all.find(|(k, _)| *k == "KARO_PROJECT_TREE")
                .and_then(|(_, v)| v.map(PathBuf::from))
        };
        assert_eq!(told(d.path()).as_deref(), Some(d.path()));
        std::fs::create_dir_all(d.path().join("scripts/gates")).unwrap();
        std::fs::write(d.path().join(LAUNCHER), "").unwrap();
        assert_eq!(told(d.path()), None);
    }
}
