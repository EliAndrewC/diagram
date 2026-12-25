// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named
// A change whose code the base has since reverted. Work that edits code another change brought conflicts on `staging` once an
// ejection has taken that code out; its resolver takes the base's side, the code being gone, and the verified end reads the change
// as dropped. Neither `MOVED=` (the change went into another file, `relocated.rs`) nor `RULED=` (the base already holds it in its
// own form, `waived.rs`) fits. So the refusal names the revert, and `REVERTED="<sha> ..."` on the run again holds each file it
// accounts for.
//
// A revert accounts for a file of the work outside `specs/` where it is a commit since the work's old base that says it is one (the
// lane's `eject: revert ...` or git's own `This reverts commit ...`) and took out of that file a line the work's own hunks, read
// with their three lines of context, stand on. A revert of other lines of the file is no answer. The resolver must name it, and the
// file is not held unasked, because a hunk may carry a line still wanted beside the one whose code is gone, which no reading of the
// lines tells (`relocated.rs` has the same reason).

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

use super::super::branches::short;
use super::super::unfinished::{git, lines};
use super::must;

// The variable `make builder-done` passes the reverts in.
pub(super) const VAR: &str = "REVERTED";

// The lines `from..to` of `path` holds behind a mark of `marks`, the blank ones left out.
fn marked(
    tree: &Path,
    (from, to): (&str, &str),
    path: &str,
    marks: [char; 2],
) -> Result<HashSet<String>, String> {
    let diff = ["diff", "--no-color", "--no-ext-diff", "--no-renames", "-U3"];
    let out = must(tree, &[&diff[..], &[from, to, "--", path]].concat())?;
    let body = out.lines().skip_while(|l| !l.starts_with("@@"));
    Ok(body
        .filter_map(|l| l.strip_prefix(marks))
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect())
}

// The reverts since the work's old base that account for `path` of the work `sha`, newest first.
fn reverts(tree: &Path, sha: &str, path: &str) -> Result<Vec<String>, String> {
    let parent = format!("{sha}^");
    let range = format!("{parent}..HEAD");
    let says = "--grep=^eject: revert |^This reverts commit ";
    let log = ["log", "--no-merges", "-E", says, "--format=%H", &range];
    let stands_on = marked(tree, (&parent, sha), path, ['-', ' '])?;
    let mut out = Vec::new();
    for revert in lines(&must(tree, &[&log[..], &["--", path]].concat())?) {
        let before = format!("{revert}^");
        let took = marked(tree, (&before, &revert), path, ['-', '-'])?;
        if !took.is_disjoint(&stands_on) {
            out.push(revert);
        }
    }
    Ok(out)
}

// The `kept` lines the reverts `given` account for in the work `sha` applied in `tree`; one that accounts for no file of it is the
// refusal.
pub fn named(tree: &Path, sha: &str, given: &str) -> Result<Vec<String>, String> {
    let names = ["diff-tree", "--no-commit-id", "--name-only", "-r", sha];
    let own = lines(&must(tree, &names)?);
    let mut kept = Vec::new();
    for word in given.split_whitespace() {
        let (_, full) = git(tree, &["rev-parse", "-q", "--verify", word])?;
        let before = kept.len();
        for path in own.iter().filter(|p| !p.starts_with("specs/")) {
            if reverts(tree, sha, path)?.iter().any(|r| r == full.trim()) {
                kept.push(format!(
                    "{path} (its code reverted by {})",
                    short(full.trim())
                ));
            }
        }
        if kept.len() == before {
            return Err(format!("{VAR}={word}: no revert since this tree's old base that took out code the work changes - give the commit the refusal named, or put the change back in its file"));
        }
    }
    Ok(kept)
}

// What the refusal `fails` adds for each file it reads as dropped whose code a revert took out: the revert and what to do.
pub fn told(tree: &Path, sha: &str, fails: &[String]) -> Result<String, String> {
    let mut said = String::new();
    let dropped = fails
        .iter()
        .filter_map(|f| f.split_once(" does not hold the applied commit's "))
        .flat_map(|(_, paths)| paths.split(", "));
    for path in dropped {
        if let Some(revert) = reverts(tree, sha, path)?.first() {
            let subject = must(tree, &["log", "-1", "--format=%s", revert])?;
            let at = short(revert);
            let _ = write!(said, "\n  {path}: the base took out the code it changes, in {at} \"{subject}\" - where nothing of the change is wanted without that code, run it again with {VAR}=\"{at}\" and file the change for that work's return (make task-add); else put the wanted part back in the file");
        }
    }
    Ok(said)
}

// `msg` with a line naming the reverts `given`, nothing given leaving it unchanged.
pub(super) fn into_msg(msg: &str, given: &str) -> String {
    let given = given.trim();
    if given.is_empty() {
        return msg.to_owned();
    }
    super::waived::with_line(
        msg,
        &format!("Its change to code the base had reverted left out ({VAR}={given})"),
    )
}

#[cfg(test)]
mod tests;
