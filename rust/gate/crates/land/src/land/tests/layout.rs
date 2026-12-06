//! The develop branch layout's word for a landing's fixture (476 T32): the coordinator's tree its registry names.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::git;

/// The develop branch layout's word for the fixture (476 T32): the registry's entry naming `root` under the reserved holder
/// [`COORDINATOR`](l7r_shared::builder_pool::COORDINATOR), beside any other the registry holds, so the resolver answers
/// [`Shape::Layout`](l7r_shared::layout::Shape::Layout) and never its old-shape fallback (the common directory's parent, which step
/// 11's R0 deletes). `root` is the coordinator's tree because it is the tree these tests land and carry in, where the switch record
/// is read and a done ref is spent - the one a landing by hand, `make land` or `make carry`, runs in; it keeps the common directory
/// in itself, the main checkout and the coordinator's tree being one here.
pub(in super::super) fn coordinator(root: &Path) {
    let common = root.join(".git");
    let entry = l7r_shared::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    let mut pool = l7r_shared::builder_pool::read_all(&common);
    pool.retain(|t| !t.coordinator());
    pool.push(entry);
    l7r_shared::builder_pool::write(&common, &pool).unwrap();
    let shape = l7r_shared::layout::Layout::of(root).unwrap().shape();
    assert_eq!(shape, l7r_shared::layout::Shape::Layout);
}

/// 463 T047, RED FIRST: where git named no git directory, a worktree (its `.git` a FILE, as every tree of the develop branch layout)
/// had `<tree>/.git`; now the resolver's common directory, and a failed ask's words are never taken for a path.
#[test]
fn a_worktree_s_git_dir_where_git_said_none_is_the_resolver_s_common_dir() {
    let (dir, root) = super::super::unfinished::tests::repo("land-git-dir-file");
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
