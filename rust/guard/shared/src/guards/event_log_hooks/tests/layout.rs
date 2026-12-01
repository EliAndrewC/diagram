//! 463 T007 (unit G5): the common directory and a feature's log, in either layout.

use std::path::Path;

use super::{clone, none};
use crate::guards::event_log_hooks::{common_git_dir, log_path_in};

/// 463 T007 (unit G5, FR-008): the common directory and the log a line is filed in, from the layout resolver, in either layout -
/// today's clone and its `<clone>-b1` tree beside it, and the develop branch layout's `/diagram/.git` with its trees under
/// `/diagram/.worktrees/` (the coordinator's registered) - and a tree with no `.git` of its own keeps its `.git`, never walked up.
#[test]
fn the_common_dir_and_the_log_resolve_in_either_layout() {
    let keep = clone("layout");
    let d = std::fs::canonicalize(&*keep).unwrap();
    let linked = |common: &Path, tree: &Path, name: &str| {
        std::fs::create_dir_all(common.join("worktrees").join(name)).unwrap();
        std::fs::write(
            common.join("worktrees").join(name).join("commondir"),
            "../..\n",
        )
        .unwrap();
        std::fs::create_dir_all(tree).unwrap();
        let named = common.join("worktrees").join(name);
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", named.display())).unwrap();
    };
    // today's: the clone `c` and its builder tree `c-b1` beside it
    let c = d.join("c");
    std::fs::create_dir_all(c.join(".git")).unwrap();
    let b1 = d.join("c-b1");
    linked(&c.join(".git"), &b1, "b1");
    assert_eq!(common_git_dir(&b1), c.join(".git"));
    assert_eq!(
        log_path_in(&b1, "463-x", &none),
        c.join(".git/l7r-events/463-x.jsonl")
    );
    assert_eq!(common_git_dir(&c), c.join(".git"));
    // the new layout: `m` the main checkout, its trees under `m/.worktrees/`, the coordinator's in the registry
    let m = d.join("m");
    let common = m.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = m.join(".worktrees/coordinator");
    let builder = m.join(".worktrees/b1");
    linked(&common, &coordinator, "coordinator");
    linked(&common, &builder, "b1");
    let entry = crate::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![crate::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(&common, &[entry]).unwrap();
    for tree in [&m, &coordinator, &builder] {
        assert_eq!(common_git_dir(tree), common);
        assert_eq!(
            log_path_in(tree, "", &none),
            common.join("l7r-events/_unassigned.jsonl")
        );
    }
    let bare = m.join(".worktrees/none");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(common_git_dir(&bare), bare.join(".git"));
}
