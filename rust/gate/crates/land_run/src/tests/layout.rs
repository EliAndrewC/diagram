// A landing's fixture in the develop branch layout: the coordinator's tree its registry names.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::git;

// Where git names no git directory, a worktree (its `.git` a file, as in every tree of the develop branch layout) has the
// resolver's common directory, not `<tree>/.git`, and a failed ask's words are never taken for a path.
#[test]
fn a_worktree_s_git_dir_where_git_said_none_is_the_resolver_s_common_dir() {
    let (dir, root) = karo_gate_land_base::testkit::held::repo("land-git-dir-file");
    let (wt, none) = (dir.join(".worktrees/land"), dir.join("none"));
    std::fs::create_dir_all(&none).unwrap();
    git(&root, &["worktree", "add", "-q", wt.to_str().unwrap()]);
    let common = std::fs::canonicalize(root.join(".git")).unwrap();
    let fatal = "fatal: not a git repository\n";
    assert_eq!(
        super::super::git_dir_of(0, "/g\n", &wt),
        Ok(PathBuf::from("/g"))
    );
    assert_eq!(super::super::git_dir_of(0, "  \n", &wt), Ok(common.clone()));
    assert_eq!(super::super::git_dir_of(128, fatal, &wt), Ok(common));
    let no = super::super::git_dir_of(128, fatal, &none).unwrap_err();
    assert!(no.ends_with(" is no git tree: fatal: not a git repository"));
}
