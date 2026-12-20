// TWO RULES FOR A FILING'S MERGE THE PAGE SESSIONS MET (477 T147): C8's queue's end (run-2b44f498, 2026-12-07) stopped on its
// filing's merge with `staging` and the coordinator merged it by hand - its checks brief at the session's side, the 477 tasks.md and
// plan.md hunks at `staging`'s.
//
// - THE CHECKS BRIEF (`specs/<feature>/briefs/<name>-checks.md`): a brief's builder hands in the stub (its one heading line) and the
//   session appends one line per check below it in the pages tree, so both sides ADDED the file and git stops it add/add. Where one
//   side's text opens with the other's whole, it is that one appended to: the longer is taken. Any other pair stops as before.
// - A MERGE OF TWO MERGE BASES (a criss-cross: the pages tree and `staging` had each merged the same two commits): git's stage 1 is
//   then a VIRTUAL base, the bases' own merge, which holds that merge's conflict as lines, so a hunk both sides only added to reads
//   as one both changed (`a hunk both sides changed, not only added to`) - and where it did not, the tasks.md rule read the
//   marker lines as its own and filed `=======` and `>>>>>>>` lines (this task's red). So the rule is asked of each REAL merge base,
//   its text taken where every one resolves and all agree - one base alone could give back a line the other shows both sides
//   removed; where they do not, a virtual base that holds the bases' conflict stops ([`VIRTUAL`]) and any other is asked as before.

use std::path::Path;

use super::super::unfinished::{git, lines};

// The rule's name for a checks brief taken at its appended side.
pub(super) const APPENDED: &str = "the checks brief its session appended to";

// Is `path` a page session's checks brief, `specs/<feature>/briefs/<name>-checks.md`?
fn is_checks_brief(path: &str) -> bool {
    // either layout (498 T03)
    l7r_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| {
        file.strip_prefix("briefs/")
            .is_some_and(|n| !n.contains('/') && n.ends_with("-checks.md"))
    })
}

// A checks brief both sides added, one side's text opening with the other's: the longer, the stub appended to. None where `path`
// is no checks brief, a base holds it, a side lacks it, or neither side extends the other.
pub(super) fn checks_brief(
    root: &Path,
    path: &str,
) -> Result<Option<(String, &'static str)>, String> {
    if !is_checks_brief(path) {
        return Ok(None);
    }
    let stage = |n: &str| git(root, &["show", &format!(":{n}:{path}")]);
    if stage("1")?.0 == 0 {
        return Ok(None);
    }
    let ((rc_ours, ours), (rc_theirs, theirs)) = (stage("2")?, stage("3")?);
    if rc_ours != 0 || rc_theirs != 0 {
        return Ok(None);
    }
    Ok(if theirs.starts_with(&ours) {
        Some((theirs, APPENDED))
    } else if ours.starts_with(&theirs) {
        Some((ours, APPENDED))
    } else {
        None
    })
}

// What the real merge bases of a merge in progress answer for one file ([`by_real_bases`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Bases {
    // No merge in progress, or one of a single base: stage 1 is that base, and the rule is asked of it alone.
    One,
    // Every real base resolved the file alike: its text and the rule's name.
    Agreed(String, &'static str),
    // A base's answer refused, or differed from another's.
    Differ,
}

// Why a criss-cross merge's file stops where its real bases do not agree and git's virtual base holds the bases' own conflict:
// a rule read on those marker lines writes them into the file (the tasks.md of 477 T147's red, `=======` and `>>>>>>>` filed).
pub(super) const VIRTUAL: &str =
    "a merge of two merge bases whose virtual base holds their own conflict, the real bases resolving it differently";

// Does a virtual base `base` hold its bases' own conflict - a line opening with git's conflict marker?
pub(super) fn conflicted(base: &str) -> bool {
    base.lines().any(|l| l.starts_with("<<<<<<<"))
}

// The merge in progress at `root` asked again of each real merge base of its two heads, `sides` its base, ours and theirs and
// `rule` the file's rule: see [`Bases`].
pub(super) fn by_real_bases(
    root: &Path,
    path: &str,
    sides: &[String],
    rule: &dyn Fn(Vec<String>) -> Result<(String, &'static str), String>,
) -> Result<Bases, String> {
    if git(root, &["rev-parse", "-q", "--verify", "MERGE_HEAD"])?.0 != 0 {
        return Ok(Bases::One);
    }
    let bases = lines(&git(root, &["merge-base", "--all", "HEAD", "MERGE_HEAD"])?.1);
    if bases.len() < 2 {
        return Ok(Bases::One);
    }
    let mut agreed: Option<(String, &'static str)> = None;
    for base in &bases {
        // a base that lacks the file holds it empty
        let (rc, text) = git(root, &["show", &format!("{base}:{path}")])?;
        let text = if rc == 0 { text } else { String::new() };
        let Ok(done) = rule(vec![text, sides[1].clone(), sides[2].clone()]) else {
            return Ok(Bases::Differ);
        };
        if agreed.as_ref().is_some_and(|a| a.0 != done.0) {
            return Ok(Bases::Differ);
        }
        agreed = Some(done);
    }
    Ok(agreed.map_or(Bases::Differ, |(text, name)| Bases::Agreed(text, name)))
}

#[cfg(test)]
mod tests;
