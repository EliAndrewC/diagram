// The repair chains (499 T35): read from the lane's lines and the repair entries over a chain held in memory, and the commits that mend
// a repair found by `git blame` in a real repository.

use serde_json::json;

use super::*;
use crate::run::bare::{hand_in, sha};

// The chain of `names` (a letter each, its commit the letter repeated), the hand-ins `todo` named as their changes.
fn points(names: &str, todo: &[HandIn]) -> Vec<Point> {
    let point = |c: char| {
        let sha = sha(&c.to_string());
        let change = todo
            .iter()
            .find(|h| h.commit == sha)
            .map(|h| h.commit.clone());
        Point {
            sha,
            change,
            merge: false,
        }
    };
    names.chars().map(point).collect()
}

// lane-628's shape: [x, E (the change r9 ejected), R (its revert), r (r9's hand-in), y, m (mends r), z] is one chain from E to m; a
// repair whose entry and revert are off the chain and which nothing mends is a chain of one place, which cuts nothing.
#[test]
fn a_repair_is_one_chain_with_its_ejected_change_its_revert_and_the_commits_that_mend_it() {
    let mut repair = hand_in("495", &["T77"], "r");
    repair.repair_of = Some("r9".to_owned());
    let mut lone = hand_in("495", &["T90"], "z");
    lone.repair_of = Some("r10".to_owned());
    let todo = [
        hand_in("461", &["T01"], "x"),
        repair,
        hand_in("461", &["T02"], "y"),
        lone,
    ];
    let todo_refs: Vec<&HandIn> = todo.iter().collect();
    let chain = points("xERrymz", &todo);
    let origin: Vec<String> = chain.iter().map(|p| p.sha.clone()).collect();
    let lane = [
        json!({"event": "revert", "reverted": sha("E"), "to": sha("R")}),
        json!({"event": "revert", "reverted": sha("Q"), "to": sha("9")}),
    ];
    let entries = [
        json!({"repair": "r9", "ejected": [sha("E")]}),
        json!({"repair": "r10", "ejected": [sha("Q")]}),
    ];
    let mends = |c: &[Point], p: usize| {
        assert_eq!(c.len(), 7);
        if p == 3 {
            vec![5]
        } else {
            Vec::new()
        }
    };
    let links = Links {
        lane: &lane,
        entries: &entries,
        todo: &todo_refs,
        mends: &mends,
    };
    assert_eq!(of(&chain, &origin, &links), [(1, 5)]);
    // no repair entry for it: the hand-in and the commit that mends it alone
    let bare = Links {
        entries: &[],
        lane: &[],
        ..links
    };
    assert_eq!(of(&chain, &origin, &bare), [(3, 5)]);
}

// The lines a `-U0` diff takes out, by file: a hunk that only adds takes none, a count left out is one line, a new file none.
#[test]
fn a_diff_s_taken_lines_are_read_by_file_and_hunk() {
    let diff = "diff --git a/f.md b/f.md\n--- a/f.md\n+++ b/f.md\n@@ -3,2 +3 @@\n-x\n-y\n+z\n@@ -9,0 +9,2 @@\n+n\n@@ -12 +13 @@ x\n-q\n+r\n--- /dev/null\n+++ b/g.md\n@@ -0,0 +1 @@\n+new\n@@ -bad +1 @@\n";
    let want = [("f.md".to_owned(), 3, 4), ("f.md".to_owned(), 12, 12)];
    assert_eq!(taken(diff), want);
    assert!(taken("").is_empty());
}

// A porcelain blame's commits are its header lines' shas alone.
#[test]
fn a_porcelain_blame_names_the_commits_of_its_header_lines() {
    let (a, b) = (sha("a"), sha("b"));
    let text = format!(
        "{a} 3 3 2\nauthor t\nfilename f\n\tx\n{b} 4 4\n\ty\n{a}\n\tnot a header\nfeedface 1 1\n"
    );
    assert_eq!(blamed(&text), [a.as_str(), b.as_str()]);
}

// In a repository: the repair writes two lines; a commit that rewrites one of them mends it, one that only adds a line or touches
// another file does not, nor a merge; a repair that touched nothing is mended by nothing.
#[test]
fn a_later_commit_mends_a_repair_where_it_rewrites_a_line_the_repair_wrote() {
    use l7r_gate_core::ci::fixtures::{commit, git, repo};
    let dir = repo("lane-chains-menders");
    let at = dir.path();
    let head = || git(at, &["rev-parse", "HEAD"]);
    commit(at, "plan.md", "one\n");
    let before = head();
    commit(at, "plan.md", "one\nstub a\nstub b\n");
    let repair = head();
    commit(at, "other.md", "o\n");
    let other = head();
    commit(at, "plan.md", "one\nstub a\nstub b\nmore\n");
    let adds = head();
    commit(at, "plan.md", "one\nstub a\nmore\n");
    let mends = head();
    let chain: Vec<Point> = [&before, &repair, &other, &adds, &mends, &mends]
        .iter()
        .enumerate()
        .map(|(k, s)| Point {
            sha: (*s).clone(),
            change: None,
            merge: k == 5,
        })
        .collect();
    assert_eq!(menders_in(at)(&chain, 1), [4]);
    // the first commit wrote `one`, which no later commit rewrites
    assert!(menders(at, &chain, 0).is_empty());
    // a commit git cannot read touched nothing
    let unread = [Point {
        sha: sha("9"),
        ..Point::default()
    }];
    assert!(menders(at, &unread, 0).is_empty());
}
