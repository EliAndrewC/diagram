// What `make builder-trees` says of the done commits not yet carried: none, one kept under a done ref and a task branch named once,
// and, where the lane lands the hand-ins, what waits on it; and a read that git could not start.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::{dones_of, listed};
use crate::builder_tree::pool;

#[test]
fn a_done_commit_not_carried_is_listed_once_with_its_carry_or_its_wait_on_the_lane() {
    let (_dir, root, mut e, tree) = super::whole::held("listing", "T01");
    let p = pool(&root).unwrap();
    assert_eq!(
        listed(&p, &e),
        "builder-trees: no done commit waits on its carry\n"
    );
    put(&tree, "scripts/l.py", "l = 1\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "9001 T01: listed"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &sha]);
    let said = listed(&p, &e);
    let line = format!("  {}  9001-T01  9001 T01: listed\n", &sha[..10]);
    assert!(
        said.starts_with("builder-trees: commits done and not yet carried into "),
        "{said}"
    );
    assert!(said.contains(&line), "{said}");
    // where the lane lands the hand-ins: what origin/main lacks waits on the lane, and nothing once it holds it
    e.origin = true;
    let said = listed(&p, &e);
    assert!(said.contains("waiting on the lane"), "{said}");
    assert!(
        said.contains(&format!("  {}  9001-T01  9001 T01: listed\n", &sha[..10])),
        "{said}"
    );
    for landed in ["refs/remotes/origin/main", "refs/heads/develop"] {
        git(&root, &["update-ref", landed, &sha]);
    }
    assert!(listed(&p, &e).starts_with(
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
