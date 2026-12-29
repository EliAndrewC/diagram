// What `make builder-trees` says of the done commits not yet carried: one kept under a done ref and a task branch named once, waiting on
// the lane until main holds it; and a read that git could not start.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::{dones_of, listed};
use crate::builder_tree::pool;

#[test]
fn a_done_commit_not_carried_is_listed_once_until_main_holds_it() {
    let (_dir, root, _e, tree) = super::whole::held("listing", "T01");
    let p = pool(&root).unwrap();
    put(&tree, "scripts/l.py", "l = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: listed"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/karo/done/9001-T01", &sha]);
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &sha]);
    let said = listed(&p);
    assert!(said.contains("waiting on the lane"), "{said}");
    let line = format!("  {}  9001-T01  9001 T01: listed\n", &sha[..10]);
    assert_eq!(said.matches(&line).count(), 1, "{said}");
    for landed in ["refs/remotes/origin/main", "refs/heads/develop"] {
        git(&root, &["update-ref", landed, &sha]);
    }
    assert!(listed(&p).starts_with(
        "builder-trees: no done commit waits on the lane (develop holds every one)\n"
    ));
}

#[test]
fn a_read_of_the_done_commits_git_could_not_start_is_said() {
    let why = dones_of(
        Err(std::io::Error::other("gone")),
        std::path::Path::new("/c"),
    )
    .err()
    .unwrap_or_default();
    assert!(
        why.contains("could not be read in /c: git did not start (gone) - run it again"),
        "{why}"
    );
}
