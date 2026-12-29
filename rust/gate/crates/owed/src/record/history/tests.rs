// The one walk over several files, on a scratch repository.

use super::touching;
use crate::record::testkit::{before_the_move, held, move_map_data, record, WELL};
use karo_gate_core::ci::fixtures::{commit_all, git, put};

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|n| (*n).to_owned()).collect()
}

// Without `-c` a file as its merge resolved it would be read from the older commit of one side.
#[test]
fn a_file_is_found_at_the_merge_that_resolved_it() {
    let root = held("owed-history");
    let main = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    put(&root, "a.md", "base\n");
    put(&root, "b.md", "b\n");
    let base = commit_all(&root, "base");
    git(&root, &["checkout", "-q", "-b", "side"]);
    put(&root, "a.md", "theirs\n");
    let theirs = commit_all(&root, "theirs");
    git(&root, &["checkout", "-q", &main]);
    put(&root, "a.md", "ours\n");
    let ours = commit_all(&root, "ours");
    // the merge stops at the conflict, an exit `git` would panic on
    crate::record::repo::git(&root, &["merge", "-q", "--no-edit", "side"]);
    put(&root, "a.md", "resolved\n");
    let merge = commit_all(&root, "merged");
    let walked = touching(&root, &names(&["a.md", "b.md"]));
    let holds = |rev: &String| {
        let at = walked.iter().find(|t| t.rev == *rev).unwrap();
        assert!(at.at > 0.0);
        let mut held: Vec<&str> = at.names.iter().map(String::as_str).collect();
        held.sort_unstable();
        held
    };
    assert_eq!(walked[0].rev, merge);
    assert_eq!(holds(&merge), ["a.md"]);
    assert_eq!(holds(&ours), ["a.md"]);
    assert_eq!(holds(&theirs), ["a.md"]);
    assert_eq!(holds(&base), ["a.md", "b.md"]);
}

// With no name, `git log` would walk every commit of the repository.
#[test]
fn no_file_asked_walks_nothing() {
    let root = held("owed-history-none");
    assert!(touching(&root, &[]).is_empty());
}

// Catches a pop-up whose history stops at the map data's move: its commits stand on both sides, under the one name.
#[test]
fn a_pop_up_s_history_goes_on_over_the_map_data_s_move() {
    let root = record("history-moved");
    let first = git(&root, &["rev-parse", "HEAD"]);
    let base = before_the_move(&root);
    let after = move_map_data(&root);
    let walked = touching(&root, &names(&[WELL]));
    let revs: Vec<&str> = walked.iter().map(|t| t.rev.as_str()).collect();
    assert_eq!(revs, [after.as_str(), base.as_str(), first.as_str()]);
    assert!(walked.iter().all(|t| t.names.contains(WELL)));
}
