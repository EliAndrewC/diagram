// THE FIX-UP TAKEN HUNK BY HUNK (468 T119): a batch's fix-up commit picked onto a set that is not the candidate it was made on - a
// hold's cut, a candidate formed again at the snapshot, a bisection's prefix - where `git cherry-pick` stops, each conflicted path
// is resolved to HEAD's side hunk by hunk (`git merge-file --ours`): every hunk of the fix-up that applies rides, and only the
// hunks over code the set lacks (a held, ejected or later change's lines) are left as HEAD has them. A path HEAD lacks stays
// absent; one the fix-up deleted that HEAD changed stays HEAD's. WHY: batch lane-125 (2026-12-03): its fix-up r177 (48c4a2da2d)
// fixed lint in six crates and coverage but also edited files only the cut's held changes made, so the cut dropped it whole; every
// later set ran without it, its lint came back and was blamed on 468 T93 - 1 of 28 landed after 13 runs and 41.6 minutes.
//
// A CARRY TAKEN HUNK BY HUNK MUST COMPILE (468 T124): before it is committed, each crate the fix-up's `.rs` files lie in is checked
// by the tree's `make rust-compiles` (`cargo check --all-targets`: test code too, as the gate's `clippy --all-targets` builds it, review
// f192; one crate after another); a red one is not committed, the tree back at HEAD and the carry false - the fix-up DROPPED (code
// 1, the batch's one fix-up spent), its red read as its own. WHY: lane-127 (2026-12-03):
// its cut repicked r181 (1e65c8b68f) taking its `onto_candidate` signature and `Ok((first, gained, dropped))` hunks but not the two
// `let` lines binding `dropped` (E0308 and 2x E0425 at red.rs:225/253/349); the candidate did not build, the bisection placed the red
// on the take-main merge, and it was filed as integrate repair r182 on main. A whole pick (no stop) is not checked: it is the fix-up
// as its builder's gate passed it.
//
// A CARRY THAT LEAVES PATHS OUT (499 T59, `out::rests`): a hold-out's fix-up whose change touches what a held change made is picked
// without its commit, stopped or not; each of those paths is put back as HEAD has it - absent where HEAD lacks it - and the rest is
// compiled and committed as a stopped pick's is. WHY: the fix-up is never built on (468 T176), so a pick that went through laid its
// file into a directory only the held change made, a crate with no `Cargo.toml` that every cargo call of the gate refuses (r674's red).

use std::path::Path;
use std::process::Command;

use super::super::super::{git, in_tree};
use super::{clean, head};
use crate::run::seam::{drive, Action};

// What the carry's actor does, one call each (491 T18, plan D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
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
pub(in crate::run) enum Outcome {
    Done(bool),
    Stops(Vec<String>),
}

// THE DECIDER: the next call after `outs`, or whether the fix-up was carried (the module's doc): a whole pick stands; a stopped one is
// taken path by path, compiled and committed, and anything short of that puts the tree back. `leaving`: paths are left out, so even a
// pick that goes through has them put back, and is compiled and committed.
pub(in crate::run) fn next(leaving: bool, outs: &[Outcome]) -> Action<Do, bool> {
    let mut at = outs.iter().cloned();
    let mut ask = |d: Do| at.next().ok_or(d);
    match carried(leaving, &mut ask) {
        Ok(end) => Action::End(end),
        Err(d) => Action::Do(d),
    }
}

// [`next`]'s calls in order: `ask` answers each made, and stops at the first not made yet.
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

// The fix-up `fix` picked onto `tree`'s HEAD and committed under its own message, each conflicted path taken hunk by hunk (the
// module's doc), as [`next`] decides. False, the tree back at HEAD, where the pick fails with no conflict, the result does not compile
// ([`compiles`]) or cannot be committed.
pub(in crate::run) fn carry(tree: &Path, fix: &str) -> bool {
    carry_leaving(tree, fix, &[])
}

// [`carry`] with each of `left`, paths of the fix-up's change, put back as HEAD has them (the module's doc, 499 T59).
pub(in crate::run) fn carry_leaving(tree: &Path, fix: &str, left: &[String]) -> bool {
    let at = head(tree);
    let leaving = !left.is_empty();
    let on = (tree, fix, at.as_str(), left);
    drive(&(), |(), outs| next(leaving, outs), |d| Ok(act(on, d))).unwrap_or(false)
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state.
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

// Path `p` put back in the index and the tree as commit `at` has it: removed where `at` lacks it.
fn leave(tree: &Path, at: &str, p: &str) -> bool {
    if git(tree, &["cat-file", "-e", &format!("{at}:{p}")]).0 == Some(0) {
        return git(tree, &["checkout", "-q", at, "--", p]).0 == Some(0);
    }
    git(tree, &["rm", "-q", "-f", "--ignore-unmatch", "--", p]).0 == Some(0)
}

// The crates of the `.rs` files `fix` changed ([`crates_of`]) checked in `tree` by [`rust_compiles`].
fn compiles(tree: &Path, fix: &str) -> bool {
    let files = git(
        tree,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", fix],
    )
    .1;
    rust_compiles(tree, &crates_of(tree, &files), tree)
}

// The crates of the `.rs` paths among `files` (one a line), each the nearest directory above the file whose `Cargo.toml` in `tree` is
// a `[package]`, once - also the ended batch's carry onto `staging` (468 T126).
pub(crate) fn crates_of(tree: &Path, files: &str) -> Vec<String> {
    let rust = |f: &&str| Path::new(f).extension().is_some_and(|e| e == "rs");
    l7r_gate_land_hand_in::crates_of(tree, files.lines().filter(rust))
}

// `crates` checked in `tree` by one `make rust-compiles`: true where there are none, false where the check is red or cannot start. Its
// start mark and Phase line are booked to `booked`, the lane's tree, where `tree` is a scratch repository (497 T54).
pub(crate) fn rust_compiles(tree: &Path, crates: &[String], booked: &Path) -> bool {
    if crates.is_empty() {
        return true;
    }
    let words = format!("CRATE={}", crates.join(" "));
    in_tree(
        tree,
        &["--no-print-directory", "rust-compiles", &words],
        &[("L7R_COMPILES_ROOT", &booked.to_string_lossy())],
    )
    .stdout(std::process::Stdio::null())
    .status()
    .is_ok_and(|s| s.success())
}

// Conflicted path `p` resolved to HEAD's side where the two conflict and the fix-up's where only it changed, and staged.
fn ours(tree: &Path, p: &str) -> bool {
    let [base, mine, theirs] = stages(&git(tree, &["ls-files", "-u", "--", p]).1);
    // none where it cannot be taken
    take(tree, base.as_deref(), mine.as_deref(), theirs.as_deref()).is_some_and(|t| match t {
        Taken::Text(text) => {
            std::fs::write(tree.join(p), text).is_ok() && git(tree, &["add", "--", p]).0 == Some(0)
        }
        // HEAD lacks the path (a change the set does not hold made it): it stays absent
        Taken::Absent => git(tree, &["rm", "-q", "-f", "--", p]).0 == Some(0),
    })
}

// The blobs of a conflicted path's three stages - the base, HEAD's and the fix-up's - in `git ls-files -u`'s `listed` (`<mode> <blob>
// <stage>\t<path>` a line), none where a stage is absent.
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

// One conflicted path as [`take`] resolves it: its text, or absent (HEAD lacks it).
pub(crate) enum Taken {
    Text(Vec<u8>),
    Absent,
}

// One conflicted path's text from its three sides' blobs in `repo` (`base`, HEAD's `mine`, the fix-up's `theirs`), resolved as the
// module's doc says: [`Taken::Absent`] where it stays absent (HEAD lacks it), None where a blob cannot be read or `merge-file` fails. Shared
// with the carry of an ended batch's fix-up onto `staging` (`fixup_carry`, 468 T123).
pub(crate) fn take(
    repo: &Path,
    base: Option<&str>,
    mine: Option<&str>,
    theirs: Option<&str>,
) -> Option<Taken> {
    let Some(mine) = mine else {
        return Some(Taken::Absent);
    };
    let read = |sha: &str| {
        l7r_gate_core::spawn::output(
            Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["cat-file", "blob", sha]),
        )
        .ok()
        .filter(|o| o.status.success())
        .map(|o| o.stdout)
    };
    // both sides' hunks, a conflict's own HEAD's (`--ours`); added on both sides, or deleted by the fix-up: HEAD's whole. The three
    // sides as files: `merge-file --object-id` in a linked worktree stops on git's own BUG (2.53, "cannot reinitialize an
    // already-initialized object directory")
    let text = match (base, theirs) {
        (Some(base), Some(theirs)) => merged(&read, [mine, base, theirs]),
        _ => read(mine),
    };
    text.map(Taken::Text)
}

// The `sides` (HEAD's, the base, the fix-up's blobs) merged, the fix-up's change laid on HEAD's and a conflict's hunks HEAD's
// (`git merge-file --ours`), each side read by `read` into a file of its own; none where one cannot be read or written, or
// merge-file fails.
fn merged(read: &dyn Fn(&str) -> Option<Vec<u8>>, sides: [&str; 3]) -> Option<Vec<u8>> {
    let dir = l7r_base::tempdir::TempDir::new("l7r-lane-hunks");
    let mut paths = Vec::new();
    for (name, sha) in ["ours", "base", "theirs"].into_iter().zip(sides) {
        let at = dir.path().join(name);
        std::fs::write(&at, read(sha)?).ok()?;
        paths.push(at);
    }
    // merge-file's exit is its conflicts' count, at most 127, and past that an error
    l7r_gate_core::spawn::output(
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
