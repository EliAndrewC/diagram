//! What a coordinator's Edit asks of git and the claim map (477 T324): the guard's cost, pinned by its calls.

use super::super::claims::{CLAIMS_READ, GITS};
use super::{git, told, World};
use crate::protocol::Answer;

/// The git subcommands and claim files one Edit of `a.txt` by `s` asks and opens, and its answers.
fn edit_costs(w: &World) -> (Vec<String>, u32, Vec<Answer>) {
    GITS.with(|g| g.borrow_mut().clear());
    CLAIMS_READ.with(|n| n.set(0));
    let got = w.edit("s", "", &w.clone.join("a.txt"));
    let gits = GITS.with(|g| g.borrow().clone());
    (gits, CLAIMS_READ.with(std::cell::Cell::get), got)
}

/// 477 T324: the coordinator's Edit in a tree holding main and `develop` asks git twice - main's HEAD, and one walk for both tips -
/// and opens only a live session's claim: no `git status` (0.04-0.38 s, 477 T300's probe), no dead session's claim (1,289 of 2,869
/// opened), no third and fourth call of the behind check. A dirty tree behind main is still let through, and a stale clean one
/// still synced.
#[test]
fn a_current_trees_edit_asks_git_twice_and_opens_no_dead_claim() {
    let w = World::new("costs");
    git(&w.main, &["branch", "develop"]);
    for dead in ["d1", "d2", "d3"] {
        w.claim(dead, &w.clone);
    }
    let (gits, opened, got) = edit_costs(&w);
    assert!(got.is_empty(), "{got:?}");
    assert_eq!(gits, ["rev-parse", "rev-list"]);
    assert_eq!(opened, 0);
    std::fs::write(w.clone.join("wip.txt"), "x").unwrap();
    let (gits, _, got) = edit_costs(&w);
    assert!(
        got.is_empty() && !gits.iter().any(|g| g == "status"),
        "{gits:?} {got:?}"
    );
    w.advance("b.txt", false);
    let (gits, _, got) = edit_costs(&w);
    assert!(
        got.is_empty() && gits.iter().any(|g| g == "status"),
        "{gits:?} {got:?}"
    );
    std::fs::remove_file(w.clone.join("wip.txt")).unwrap();
    std::fs::write(w.gitdir.join("sync-ff"), "").unwrap();
    assert!(told(
        &w.edit("s", "", &w.clone.join("a.txt")),
        "so main was merged in"
    ));
}
