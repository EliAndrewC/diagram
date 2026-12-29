// A CARRY CUT SHORT (S1887). `grow.rs` moves a held tree to its start and only then puts the builder's uncommitted work back, so a run
// killed between the two leaves a tree without that work, and the next run would carry what it finds there: nothing. The work is
// therefore kept as a commit under [`REF`], a ref of that worktree alone, from before the first move until the carry has ended, and its
// message says how the hold stood ([`Before`]). A take that finds the ref puts the tree back as it stood and starts over ([`resumed`]).
//
// The ref answers for one hold, told by the time the hold was taken: a later hold of the tree never gets an earlier one's work.

use std::path::Path;

use karo_text::builder_pool::Tree;
use serde_json::{json, Value};

use crate::builder_tree::{git, text};

pub(in crate::builder_tree) const REF: &str = "refs/worktree/karo-carrying";

// How a hold stood before its carry: the changes its tree built on, and the task branch it stood on.
#[derive(Default, Debug, PartialEq)]
pub(in crate::builder_tree) struct Before {
    pub built_on: Vec<String>,
    pub branch: Option<String>,
}

// A tree's uncommitted work kept as the commit `work` on `old`, the HEAD it stood at; `edited` where there was any.
pub(in crate::builder_tree) struct Kept {
    pub work: String,
    pub old: String,
    pub edited: bool,
}

// `tree`'s state, its new files too, as a commit on its HEAD with the message `msg`; none where git could not make it.
fn commit_of(tree: &Path, msg: &str) -> Option<String> {
    git(tree, &["add", "-A"]);
    let index = text(&git(tree, &["write-tree"]).1);
    let who = [
        "-c",
        "user.name=karo-gate",
        "-c",
        "user.email=karo-gate@localhost",
    ];
    let ask = ["commit-tree", &index, "-p", "HEAD", "-m", msg];
    let made = git(tree, &[&who[..], &ask[..]].concat());
    let sha = text(&made.1);
    (made.0 == Some(0) && !sha.is_empty()).then_some(sha)
}

// The work of the hold `held` kept under [`REF`] with how it stood, its new files left staged so that the move to the start takes them
// away with the rest; none where it could not be kept, the tree as it was.
pub(in crate::builder_tree) fn begun(held: &Tree, before: &Before, subject: &str) -> Option<Kept> {
    let tree = &held.tree;
    let old = text(&git(tree, &["rev-parse", "HEAD"]).1);
    let how = json!({"since": held.since, "built_on": before.built_on, "branch": before.branch});
    let kept = commit_of(tree, &format!("{subject}\n\n{how}"))
        .filter(|work| git(tree, &["update-ref", REF, work]).0 == Some(0));
    let Some(work) = kept else {
        git(tree, &["reset", "-q"]);
        return None;
    };
    let edited = git(tree, &["diff", "--cached", "--quiet"]).0 == Some(1);
    Some(Kept { work, old, edited })
}

// `tree` as it stood at `old` with the work of the commit `work` uncommitted, or which git command failed. HEAD
// is on `work` itself between the two; [`at_work`] tells a tree a kill left there from one holding its builder's own commit.
pub(in crate::builder_tree) fn put_back(tree: &Path, work: &str, old: &str) -> Result<(), String> {
    let asks: [&[&str]; 2] = [&["reset", "-q", "--hard", work], &["reset", "-q", old]];
    for ask in asks {
        if git(tree, ask).0 != Some(0) {
            return Err(format!("git {} failed", ask.join(" ")));
        }
    }
    Ok(())
}

// Whether `tree`'s HEAD is the commit its work is kept as, where a kill between the two steps of [`put_back`] leaves it.
pub(in crate::builder_tree) fn at_work(tree: &Path) -> bool {
    let (code, work) = git(tree, &["rev-parse", "--verify", "-q", REF]);
    code == Some(0) && work == git(tree, &["rev-parse", "HEAD"]).1
}

// The carry of `tree` has ended, whole or put back.
pub(in crate::builder_tree) fn ended(tree: &Path) {
    git(tree, &["update-ref", "-d", REF]);
}

// The tree of the hold `held` put back as it stood before a carry of it that was cut short, with how it stood and what is said of it;
// none where no carry of this hold was. What the tree held when asked again is kept as a commit first, and named.
pub(in crate::builder_tree) fn resumed(held: &Tree) -> Result<Option<(Before, String)>, String> {
    let tree = &held.tree;
    let (code, message) = git(tree, &["log", "-1", "--format=%b", REF, "--"]);
    let how: Value = serde_json::from_str(&text(&message)).unwrap_or_default();
    if code != Some(0) || how["since"] != held.since.as_str() {
        return Ok(None);
    }
    let shown = tree.display();
    let work = text(&git(tree, &["rev-parse", REF]).1);
    let old = text(&git(tree, &["rev-parse", &format!("{REF}^")]).1);
    let since = commit_of(
        tree,
        "what a tree held after its carry was cut short (S1887)",
    );
    let refused = |why: &str| {
        format!("builder-tree: refused - a carry of {shown}'s work was cut short, and the work ({work}) could not be put back: {why}. Mend that and ask again\n")
    };
    let since = since.ok_or_else(|| refused("what the tree holds now could not be kept"))?;
    put_back(tree, &work, &old).map_err(|why| refused(&why))?;
    let listed = how["built_on"].as_array().into_iter().flatten();
    let built_on = listed
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    // a branch the cut run had dropped already is not gone back to
    let branch = how["branch"].as_str().map(str::to_owned);
    let branch = branch.filter(|b| git(tree, &["show-ref", "--verify", "-q", b]).0 == Some(0));
    let said = format!("builder-tree: an earlier carry of {shown}'s work was cut short: the tree is put back as it stood and carried again (what it held in between: {since})\n");
    Ok(Some((Before { built_on, branch }, said)))
}
