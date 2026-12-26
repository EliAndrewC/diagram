// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// Which of a stopped pick's conflicts `make carry` may resolve. It commits what the rules wrote with nobody reading it first, so it asks
// only those a decision settles, and any other path stops with the pick left standing for a person:
//
// - a tasks.md where each hunk is one both sides only added to (never the tick's rule, [`super::settled`]);
// - a plan whose only conflicts are sections one side archived;
// - a file a tool writes under keys, and one of git's `union` merge, in which git alone would report no conflict.
//
// The hand-in, the filing and the taking of main ask every rule the carry has ([`Rules::Every`]).

use std::collections::HashMap;
use std::path::Path;

use super::sections::{self, archived};
use super::{
    claims_rows, crossed, keyed, ledger, merge_file, plan_file, resolved, tasks_md, union,
    Unmerged, BY_SECTION, CHANGED,
};

// Which rules a pick's conflicts are given to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    // Every rule the carry has.
    Every,
    // Those a decision settles: `make carry`'s.
    Decided,
}

// Why a path stops that only a rule no decision settles would resolve.
pub(super) const UNDECIDED: &str = "no rule of `make carry` settles it";

// The paths of `unmerged` that `make carry` leaves to a person, each with why: no decision's rule is theirs, or that rule stops on them. The
// claims' blocks are asked later, beside their index ([`super::claims_rows`]). Nothing is
// written in the tree, so a stop leaves every path as it was.
pub(super) fn left(
    root: &Path,
    scratch: &Path,
    unmerged: &[String],
    sha: &str,
) -> Result<HashMap<String, String>, String> {
    let asked: Vec<&String> = unmerged
        .iter()
        .filter(|p| *p != claims_rows::BLOCKS)
        .collect();
    let read = Unmerged::read(root, &asked)?;
    let mut out = HashMap::new();
    for path in asked {
        let by_rule = || resolved(root, scratch, (path, &read), sha).err();
        let why = match read.sides.get(path) {
            _ if keyed::is_keyed(path) || read.union.contains(path) => by_rule(),
            // the ledger's rows, written at the path it left
            None if ledger::follows(root, path).is_some() => None,
            Some(sides) if plan_file(path) => plan(root, scratch, path, sha, sides)?,
            Some(sides) if tasks_md(path) => {
                let merged = marked(root, scratch, &union::pointed_sides(sides.clone()))?;
                if changed(&merged) {
                    Some(CHANGED.to_owned())
                } else {
                    by_rule()
                }
            }
            None if plan_file(path) || tasks_md(path) => by_rule(),
            _ => Some(UNDECIDED.to_owned()),
        };
        out.extend(why.map(|why| (path.clone(), why)));
    }
    Ok(out)
}

// One unmerged path's merged text and its rule's name, or why it stops, given the paths `left` to a person. Where any is left, a plan's
// text is read without carrying an archived section into its part, which would write in a tree that stops.
pub(super) fn text(
    root: &Path,
    scratch: &Path,
    (path, read): (&str, &Unmerged),
    left: &HashMap<String, String>,
    sha: &str,
) -> Result<(String, &'static str), String> {
    if let Some(why) = left.get(path) {
        return Err(why.clone());
    }
    match read.sides.get(path) {
        Some(sides) if !left.is_empty() && plan_file(path) => {
            let texts = [&*sides[0], &*sides[1], &*sides[2]];
            let (text, _) = archived::of_commits(root, path, "HEAD", sha, texts)?;
            Ok((text, BY_SECTION))
        }
        _ => resolved(root, scratch, (path, read), sha),
    }
}

// Three texts - base, ours, theirs - merged by git's text merge under `scratch`, the conflicts marked.
fn marked(root: &Path, scratch: &Path, sides: &[String]) -> Result<String, String> {
    let mut files = Vec::new();
    for (stage, text) in ["1", "2", "3"].iter().zip(sides) {
        let file = scratch.join(stage);
        std::fs::write(&file, text).map_err(super::super::io)?;
        files.push(file.to_string_lossy().into_owned());
    }
    merge_file(root, &files)
}

// Does a diff3 merge hold a hunk with base lines, one a side changed and did not only add to?
fn changed(merged: &str) -> bool {
    let lines: Vec<&str> = merged.lines().collect();
    lines
        .windows(2)
        .any(|two| two[0].starts_with("|||||||") && !two[1].starts_with("======="))
}

// Why the plan `path` is left to a person, or `None` where its only conflicts are sections one side archived: with those out of the three
// sides, git's text merge finds no conflict. Nothing is written in the tree.
fn plan(
    root: &Path,
    scratch: &Path,
    path: &str,
    sha: &str,
    sides: &[String],
) -> Result<Option<String>, String> {
    let texts = [&*sides[0], &*sides[1], &*sides[2]];
    let carried = match archived::of_commits(root, path, "HEAD", sha, texts) {
        Ok((_, carried)) => carried,
        Err(why) => return Ok(Some(why)),
    };
    let rest: Vec<String> = sides
        .iter()
        .map(|text| sections::without(text, &carried))
        .collect();
    let conflicts = crossed::conflicted(&marked(root, scratch, &rest)?);
    Ok((carried.is_empty() || conflicts).then(|| UNDECIDED.to_owned()))
}
