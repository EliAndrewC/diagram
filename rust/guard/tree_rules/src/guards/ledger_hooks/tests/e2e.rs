// The guard on the real git (491 T58), where no repository in memory stands in: the index file's bytes after a read.

use std::path::Path;

use super::super::stages_ledger;
use super::{ctx, world_by, GOOD, HEAD};
use l7r_base::tool::ask;

fn git(dir: &str, args: &[&str]) {
    let set = [
        "-C",
        dir,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    assert!(ask(Path::new("/"), "git", &[&set[..], args].concat(), "").ok());
}

// 451 T446: a commit's reading of what it stages leaves the tree's index as it was where an entry is stale, so a commit of another
// call's in the same tree does not meet the guard's lock.
#[test]
fn what_a_commit_stages_is_read_without_rewriting_the_index() {
    let (_d, at, tree) = world_by("stale", git);
    l7r_base::tool::stale(&Path::new(&at).join("other.md"));
    std::fs::write(
        format!("{at}/docs/records/review-ledger/2026-10.md"),
        format!("{HEAD}{GOOD}\n{GOOD}\n"),
    )
    .unwrap();
    let index = || std::fs::read(format!("{at}/.git/index")).unwrap();
    let before = index();
    let c = ctx(&at, &tree);
    assert!(stages_ledger(" git commit -a -m x ", &at, false, &c));
    assert!(stages_ledger(
        " git add -u && git commit -m x ",
        &at,
        false,
        &c
    ));
    assert!(index() == before, "the commit's reading rewrote the index");
}
