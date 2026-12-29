// A batch's fix-up taken hunk by hunk. A set can be other than the candidate the fix-up's commit was made on: a hold's cut, a
// candidate formed again, a bisection's prefix. Where `git cherry-pick` stops there, each conflicted path is resolved hunk by hunk
// with HEAD's side kept (`git merge-file --ours`). Every hunk of the fix-up that applies is taken, and only those over code the
// set lacks are left as HEAD has them. A path that HEAD lacks stays absent, and one that the fix-up deleted and HEAD changed stays
// HEAD's. Dropping such a fix-up whole would bring back every red it mended elsewhere, and the changes of the set would be blamed
// for them.
//
// A fix-up so taken must compile, because it can be taken in part: a use without the line that defines it. Before it is committed,
// each crate that holds an `.rs` file of the fix-up is checked with the tree's `make rust-compiles` (`cargo check --all-targets`,
// so the tests' code too, as the gate's lint builds it). Where one is red nothing is committed, the tree is put back at HEAD and
// the carry is false: the fix-up is dropped. Committed all the same, the broken build would be read as a change's red. A pick that
// did not stop is not checked, since it is the fix-up as its builder handed it in.
//
// A hold-out's fix-up can touch paths that a held change made (`rust/gate/crates/lane_snapshot/src/run/snapshot/out/rests.rs`),
// and those must stay out even where the pick does not stop. A pick would otherwise lay a file into a directory that only the held
// change made, a crate with no `Cargo.toml`, and every cargo call of the gate would refuse the workspace. So the fix-up is then
// picked without a commit, each of those paths is put back as HEAD has it, absent where HEAD lacks it, and the rest is compiled
// and committed as a stopped pick's is. A bisection's prefix leaves out in the same way what it lacks.

use std::path::Path;
use std::process::Command;

use super::super::{git, in_tree};
use super::{clean, head};
use crate::run::seam::{drive, Action};

// What the carry's actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    // the fix-up picked whole, or uncommitted where paths are left out
    Pick,
    // the paths its pick stopped on
    Stops,
    // one stopped path taken hunk by hunk ([`ours`])
    Ours(String),
    // the paths left out put back as HEAD has them ([`leave`])
    Leave,
    // its crates compiled ([`compiles`])
    Compiles,
    // committed under the fix-up's own message
    Commit,
    // the tree put back at HEAD as it was
    Undo,
}

// What a call returned: whether it ended clean, or the paths the pick stopped on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Done(bool),
    Stops(Vec<String>),
}

// The next call after `outs`, or whether the fix-up was carried. A whole pick stands. A stopped one is taken path by path,
// compiled and committed, and anything short of that puts the tree back. Where `leaving` is set some paths are left out, so even a
// pick that goes through has them put back, and is compiled and committed.
#[must_use]
pub fn next(leaving: bool, outs: &[Outcome]) -> Action<Do, bool> {
    let mut at = outs.iter().cloned();
    let mut ask = |d: Do| at.next().ok_or(d);
    match carried(leaving, &mut ask) {
        Ok(end) => Action::End(end),
        Err(d) => Action::Do(d),
    }
}

// [`next`]'s calls in order. `ask` answers each call already made and stops at the first not made yet.
fn carried(leaving: bool, ask: &mut impl FnMut(Do) -> Result<Outcome, Do>) -> Result<bool, Do> {
    let done = |o: Outcome| o == Outcome::Done(true);
    let picked = done(ask(Do::Pick)?);
    if picked && !leaving {
        return Ok(true);
    }
    let mut taken = picked;
    if !picked {
        let stops = match ask(Do::Stops)? {
            Outcome::Stops(stops) => stops,
            Outcome::Done(_) => Vec::new(),
        };
        taken = !stops.is_empty();
        for p in stops {
            taken = taken && done(ask(Do::Ours(p))?);
        }
    }
    taken = taken && (!leaving || done(ask(Do::Leave)?));
    taken = taken && done(ask(Do::Compiles)?) && done(ask(Do::Commit)?);
    if !taken {
        ask(Do::Undo)?;
    }
    Ok(taken)
}

// Picks the fix-up `fix` onto `tree`'s HEAD, committed under its own message, each conflicted path taken hunk by hunk as [`next`]
// decides. Each of `left`, paths of the fix-up's change, is put back as HEAD has it. False, with the tree back at HEAD, where any
// step short of the commit fails.
#[must_use]
pub fn carry_leaving(tree: &Path, fix: &str, left: &[String]) -> bool {
    let at = head(tree);
    let leaving = !left.is_empty();
    let on = (tree, fix, at.as_str(), left);
    drive(&(), |(), outs| next(leaving, outs), |d| Ok(act(on, d))).unwrap_or(false)
}

// The actor: one call, and its outcome.
fn act((tree, fix, at, left): (&Path, &str, &str, &[String]), d: Do) -> Outcome {
    let ok = |args: &[&str]| Outcome::Done(git(tree, args).0 == Some(0));
    match d {
        Do::Pick if left.is_empty() => ok(&["cherry-pick", "--allow-empty", fix]),
        Do::Pick => ok(&["cherry-pick", "--no-commit", fix]),
        Do::Leave => Outcome::Done(left.iter().all(|p| leave(tree, at, p))),
        Do::Stops => {
            let stops = git(tree, &["diff", "--name-only", "--diff-filter=U"]).1;
            Outcome::Stops(stops.lines().map(str::to_owned).collect())
        }
        Do::Ours(p) => Outcome::Done(ours(tree, &p)),
        Do::Compiles => Outcome::Done(compiles(tree, fix)),
        Do::Commit => ok(&["commit", "-q", "--allow-empty", "--no-edit", "-C", fix]),
        Do::Undo => {
            clean(tree);
            ok(&["checkout", "-q", "--detach", at])
        }
    }
}

// Puts path `p` back in the index and the tree as commit `at` has it: removed where `at` lacks it.
fn leave(tree: &Path, at: &str, p: &str) -> bool {
    if git(tree, &["cat-file", "-e", &format!("{at}:{p}")]).0 == Some(0) {
        return git(tree, &["checkout", "-q", at, "--", p]).0 == Some(0);
    }
    git(tree, &["rm", "-q", "-f", "--ignore-unmatch", "--", p]).0 == Some(0)
}

// Whether the crates of the `.rs` files that `fix` changed ([`crates_of`]) compile in `tree` ([`rust_compiles`]).
fn compiles(tree: &Path, fix: &str) -> bool {
    let files = git(
        tree,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", fix],
    )
    .1;
    rust_compiles(tree, &crates_of(tree, &files), tree)
}

// The crates of the `.rs` paths among `files` (one a line), each once: the nearest directory above the file whose `Cargo.toml` in
// `tree` is a `[package]`. The carry of an ended batch's fix-up onto `staging` reads them here too (`fixup_carry`).
#[must_use]
pub fn crates_of(tree: &Path, files: &str) -> Vec<String> {
    let rust = |f: &&str| Path::new(f).extension().is_some_and(|e| e == "rs");
    karo_gate_land_hand_in::crates_of(tree, files.lines().filter(rust))
}

// Checks `crates` in `tree` with one `make rust-compiles`: true where there are none, false where the check is red or cannot
// start, and asked once more where the external drive went away under it ([`crate::drive::once_more`]). Its start mark and Phase line are booked to `booked`, the lane's tree, since `tree` can be a scratch repository.
#[must_use]
pub fn rust_compiles(tree: &Path, crates: &[String], booked: &Path) -> bool {
    if crates.is_empty() {
        return true;
    }
    let words = format!("CRATE={}", crates.join(" "));
    let mut run = in_tree(
        tree,
        &["--no-print-directory", "rust-compiles", &words],
        &[("KARO_COMPILES_ROOT", &booked.to_string_lossy())],
    );
    let check = || {
        let ended = karo_os::spawn::given(&run, "").map_or_else(
            || run.stdout(std::process::Stdio::null()).status(),
            |given| Ok(given.status),
        );
        ended.is_ok_and(|s| s.success())
    };
    crate::drive::once_more(tree, check, |ok| (!ok).then(String::new))
}

// Resolves conflicted path `p`, HEAD's side where the two conflict and the fix-up's where only it changed, and stages it.
fn ours(tree: &Path, p: &str) -> bool {
    let [base, mine, theirs] = stages(&git(tree, &["ls-files", "-u", "--", p]).1);
    // false where the path cannot be taken
    take(tree, base.as_deref(), mine.as_deref(), theirs.as_deref()).is_some_and(|t| match t {
        Taken::Text(text) => {
            std::fs::write(tree.join(p), text).is_ok() && git(tree, &["add", "--", p]).0 == Some(0)
        }
        // HEAD lacks the path (a change the set does not hold made it): it stays absent
        Taken::Absent => git(tree, &["rm", "-q", "-f", "--", p]).0 == Some(0),
    })
}

// The blobs of a conflicted path's three stages - the base, HEAD's and the fix-up's - read from what `git ls-files -u` listed
// (`<mode> <blob> <stage>\t<path>` a line); none where a stage is absent.
fn stages(listed: &str) -> [Option<String>; 3] {
    let blob = |n: &str| {
        listed
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(m, _)| m.split_whitespace().collect::<Vec<_>>())
            .find(|m| m.get(2) == Some(&n))
            .and_then(|m| m.get(1).map(|s| (*s).to_owned()))
    };
    [blob("1"), blob("2"), blob("3")]
}

// One conflicted path as [`take`] resolves it: its text, or absent where HEAD lacks it.
pub enum Taken {
    Text(Vec<u8>),
    Absent,
}

// One conflicted path's text from the blobs of its three sides in `repo` (`base`, HEAD's `mine`, the fix-up's `theirs`), resolved
// as the file's opening comment says. None where a blob cannot be read or `merge-file` fails. The carry of an ended batch's fix-up
// onto `staging` (`fixup_carry`) resolves its conflicts here too.
pub fn take(
    repo: &Path,
    base: Option<&str>,
    mine: Option<&str>,
    theirs: Option<&str>,
) -> Option<Taken> {
    let Some(mine) = mine else {
        return Some(Taken::Absent);
    };
    let read = |sha: &str| {
        karo_gate_core::spawn::output(
            Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["cat-file", "blob", sha]),
        )
        .ok()
        .filter(|o| o.status.success())
        .map(|o| o.stdout)
    };
    // both sides' hunks, with HEAD's kept where they conflict; HEAD's whole text where both sides added the path or the fix-up
    // deleted it. The three sides are handed over as files, because `merge-file --object-id` in a linked worktree stops on a bug
    // of git's own (2.53, "cannot reinitialize an already-initialized object directory")
    let text = match (base, theirs) {
        (Some(base), Some(theirs)) => merged(&read, [mine, base, theirs]),
        _ => read(mine),
    };
    text.map(Taken::Text)
}

// Merges the `sides` (the blobs of HEAD's, the base and the fix-up's): the fix-up's change laid on HEAD's, with HEAD's hunks kept
// in a conflict. Each side is read by `read` into a file of its own. None where one cannot be read or written, or merge-file
// fails.
fn merged(read: &dyn Fn(&str) -> Option<Vec<u8>>, sides: [&str; 3]) -> Option<Vec<u8>> {
    let dir = karo_os::tempdir::TempDir::new("karo-lane-hunks");
    let mut paths = Vec::new();
    for (name, sha) in ["ours", "base", "theirs"].into_iter().zip(sides) {
        let at = dir.path().join(name);
        std::fs::write(&at, read(sha)?).ok()?;
        paths.push(at);
    }
    // merge-file's exit is the count of its conflicts, at most 127; past that it is an error
    karo_gate_core::spawn::output(
        Command::new("git")
            .args(["merge-file", "--ours", "-p"])
            .args(&paths),
    )
    .ok()
    .filter(|o| o.status.code().is_some_and(|c| (0..=127).contains(&c)))
    .map(|o| o.stdout)
}

#[cfg(test)]
mod tests;
