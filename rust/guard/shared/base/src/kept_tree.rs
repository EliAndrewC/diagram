// Where a guard reads the repository's own files: the launchers of `scripts/`, the Makefile, the list of blocked hosts.
//
// `KARO_GUARD_TREE` names the main checkout for every hook's call. That is right for what is the repository's (git's common
// directory, the session's mirror) and wrong for code: `main` can stand still for days while validation is off. So the build of
// `develop` that a hook's guard comes from keeps those files beside its programs (`tools_shell`, `scripts/hooks/lib/tool-refresh.sh`),
// with [`MARK`] naming the main checkout they serve, and a guard running from such a build reads them there. Any other guard, and
// one asked about another tree (a suite's fixture), reads the tree it was given.

use std::path::{Path, PathBuf};

// The file of a kept build that says its scripts passed their check. It holds the path of the main checkout they serve.
pub const MARK: &str = "main-checkout";

// The tree whose files are read for a guard started for `tree`.
// PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
#[must_use]
pub fn files(tree: impl Into<PathBuf>) -> PathBuf {
    let tree = tree.into();
    let project = std::env::var_os("KARO_PROJECT_TREE").map(PathBuf::from);
    std::env::current_exe()
        .ok()
        .and_then(|exe| kept(&exe, &tree, project.as_deref()))
        .unwrap_or(tree)
}

// The kept build that `exe` stands in, where its scripts serve `tree`. It is named by the link that runs, `running` or `good`, never by its
// own directory `good.<commit>`: a guard writes these paths into commands and loops that outlive the build, which is removed once
// enough newer ones are kept. `project` is the main checkout of another project whose hooks started that build (`KARO_PROJECT_TREE`, set by
// `scripts/hooks/karo-hook`): it holds no scripts of its own, so the build serves it too.
fn kept(exe: &Path, tree: &Path, project: Option<&Path>) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let told = project.is_some_and(|p| p == tree);
    let serves = |d: &Path| {
        std::fs::read_to_string(d.join(MARK)).is_ok_and(|t| told || Path::new(t.trim_end()) == tree)
    };
    if !serves(dir) {
        return None;
    }
    let link = karo_os::kept_build::link(dir.parent()?);
    let built = dir
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with("good."));
    Some(if built && serves(&link) {
        link
    } else {
        dir.to_path_buf()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a guard of `develop`'s that goes on running the main checkout's scripts, one that takes a fixture's tree for the
    // repository, and a path that dies with the build it names.
    // Asserts HOOK_AND_GUARD_BRANCH.shell_from_develop.
    #[test]
    fn a_kept_build_s_files_are_read_for_its_own_main_checkout_alone_and_named_by_the_link() {
        let d = karo_os::tempdir::TempDir::new("kept-tree");
        let (main, build) = (Path::new("/repo"), d.path().join("good.0123"));
        let exe = build.join("karo-guard");
        std::fs::create_dir_all(&build).unwrap();
        let kept = |e: &Path, t: &Path| super::kept(e, t, None);
        assert_eq!(kept(&exe, main), None, "no scripts kept in the build");
        std::fs::write(build.join(MARK), "/repo\n").unwrap();
        assert_eq!(kept(&exe, Path::new("/fixture")), None);
        assert_eq!(kept(&exe, main), Some(build.clone()), "no link yet");
        let link = d.path().join("good");
        std::os::unix::fs::symlink("good.0123", &link).unwrap();
        assert_eq!(kept(&exe, main), Some(link.clone()));
        // another project's main checkout, named by its hooks, is served by the same build; a fixture beside it is not
        let other = Some(Path::new("/other"));
        assert_eq!(super::kept(&exe, Path::new("/other"), other), Some(link));
        assert_eq!(super::kept(&exe, Path::new("/fixture"), other), None);
        // a build still being checked reads its own files, never the last good one's
        let new = d.path().join("new.develop");
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join(MARK), "/repo\n").unwrap();
        assert_eq!(kept(&new.join("karo-guard"), main), Some(new));
        assert_eq!(kept(Path::new("/"), main), None);
        // this test's own program stands in no kept build
        assert_eq!(files("/repo"), main);
    }
}
