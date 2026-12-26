// The repair chains, read from the lane's lines and the repair entries over a chain held in memory, and the commits that mend a
// repair, found in `git blame`'s answers as git wrote them. No git runs.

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

fn chain_at(first: usize, repair: usize, last: usize) -> Chain {
    Chain {
        first,
        repair,
        last,
    }
}

// The places [x, E (the change r9 ejected), R (its revert), r (r9's hand-in), y, m (mends r), z] make one chain from E to m. A
// repair whose entry and revert are off the chain, and which nothing mends, is a chain of one place, which cuts nothing.
// Asserts RED_BATCH_SEARCH.cut_at_chain_ends.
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
    assert_eq!(of(&chain, &origin, &links), [chain_at(1, 3, 5)]);
    // no repair entry for it: the hand-in and the commit that mends it alone
    let bare = Links {
        entries: &[],
        lane: &[],
        ..links
    };
    assert_eq!(of(&chain, &origin, &bare), [chain_at(3, 3, 5)]);
}

// The lines a `-U0` diff takes out, by file: a hunk that only adds takes none, a count left out is one line, a new file none.
#[test]
fn a_diff_s_taken_lines_are_read_by_file_and_hunk() {
    let diff = "diff --git a/f.md b/f.md\n--- a/f.md\n+++ b/f.md\n@@ -3,2 +3 @@\n-x\n-y\n+z\n@@ -9,0 +9,2 @@\n+n\n@@ -12 +13 @@ x\n-q\n+r\n--- /dev/null\n+++ b/g.md\n@@ -0,0 +1 @@\n+new\n@@ -bad +1 @@\n";
    let want = [("f.md".to_owned(), 3, 4), ("f.md".to_owned(), 12, 12)];
    assert_eq!(taken(diff), want);
    assert!(taken("").is_empty());
    // a line taken out that opens with `--` is no header: the file's later hunks are still its own
    let dashed = "--- a/f.md\n+++ b/f.md\n@@ -3 +2,0 @@\n--- x\n@@ -9 +7,0 @@\n-y\n";
    let want = [("f.md".to_owned(), 3, 3), ("f.md".to_owned(), 9, 9)];
    assert_eq!(taken(dashed), want);
}

// A porcelain blame's commits are its header lines' shas alone.
#[test]
fn a_porcelain_blame_names_the_commits_of_its_header_lines() {
    let (a, b) = (sha("a"), sha("b"));
    let text = format!(
        "{a} 3 3 2\nauthor t\nfilename f\n\tx\n{b} 4 4\n\ty\n{a}\n\tnot a header\nfeedface 1 1\n{} 1 1\n",
        "z".repeat(40)
    );
    assert_eq!(blamed(&text), [a.as_str(), b.as_str()]);
}

// The answers git 2.53.0 gave in a scratch repository of the case below, its shas replaced by hex letters repeated (a blame's
// header names a full sha): the repair `c` wrote `stub a` and `stub b` into plan.md after `b` wrote `one`; `d` touched other.md,
// `a` only added a line, and `e` took `stub b` out, blamed on `c` in its parent.
fn answers(args: &[&str]) -> String {
    let (c, e) = (sha("c"), sha("e"));
    let at = |x: &str| args.iter().any(|a| a.starts_with(&sha(x)));
    match args[0] {
        "diff-tree" if at("c") || at("b") => "plan.md\n".to_owned(),
        "diff" if at("e") => "diff --git a/plan.md b/plan.md\nindex 06f3619..3007f1a 100644\n--- a/plan.md\n+++ b/plan.md\n@@ -3 +2,0 @@ stub a\n-stub b\n".to_owned(),
        "diff" if at("a") => "diff --git a/plan.md b/plan.md\nindex 3f3b92a..06f3619 100644\n--- a/plan.md\n+++ b/plan.md\n@@ -3,0 +4 @@ stub b\n+more\n".to_owned(),
        "diff" if at("c") => "diff --git a/plan.md b/plan.md\n--- a/plan.md\n+++ b/plan.md\n@@ -1,0 +2,2 @@ one\n+stub a\n+stub b\n".to_owned(),
        "blame" if args.contains(&"3,3") && at("e") => format!("{c} 3 3 1\nauthor t\nsummary x\nprevious {e} plan.md\nfilename plan.md\n\tstub b\n"),
        _ => String::new(),
    }
}

// The repair writes two lines. A commit that rewrites one of them mends it; one that only adds a line or touches another file does
// not, nor does a merge. A repair that touched nothing is mended by nothing.
// Asserts RED_BATCH_SEARCH.cut_at_chain_ends.
#[test]
fn a_later_commit_mends_a_repair_where_it_rewrites_a_line_the_repair_wrote() {
    let chain: Vec<Point> = ["b", "c", "d", "a", "e", "e"]
        .iter()
        .enumerate()
        .map(|(k, x)| Point {
            sha: sha(x),
            change: None,
            merge: k == 5,
        })
        .collect();
    assert_eq!(mended_by(&chain, 1, &answers), [4]);
    // the first commit wrote `one`, which no later commit rewrites
    assert!(mended_by(&chain, 0, &answers).is_empty());
    // a commit git cannot read touched nothing
    let unread = [Point {
        sha: sha("9"),
        ..Point::default()
    }];
    assert!(mended_by(&unread, 0, &answers).is_empty());
}
