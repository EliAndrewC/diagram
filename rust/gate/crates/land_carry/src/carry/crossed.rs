// Two rules for what the page sessions' filings meet when they merge with `staging`.
//
// - The checks brief (`specs/open/features/<feature>/briefs/<name>-checks.md`): a brief's builder hands in the stub (its one heading line) and the
//   session appends one line for each check below it in the pages tree, so both sides added the file and git stops on it. Where one
//   side's text opens with the other's whole, it is that one appended to, and the longer is taken; where neither does, the file
//   stops. A brief the merge base already holds has the rule of any other `.md` file ([`super::added`]).
// - A merge of two merge bases (a criss-cross: the pages tree and `staging` had each merged the same two commits). Git's stage 1 is
//   then a virtual base, the bases' own merge, which can hold that merge's conflict as lines. A hunk both sides only added to then
//   reads as one both changed, or the tasks.md rule takes the marker lines for its own and files `=======` and `>>>>>>>` lines. So the
//   rule is asked of each real merge base, and its text taken where every one resolves and all agree: one base alone could give back a
//   line that the other shows both sides removed. Where they do not agree, a virtual base that holds the bases' conflict stops
//   ([`VIRTUAL`]), and any other is asked as an ordinary base is.

use std::path::Path;

use super::super::unfinished::{git, git_dir, lines};

// The rule's name for a checks brief taken at its appended side.
pub(super) const APPENDED: &str = "the checks brief its session appended to";

// Is `path` a page session's checks brief, `specs/open/features/<feature>/briefs/<name>-checks.md`?
fn is_checks_brief(path: &str) -> bool {
    // in either layout of the spec directories
    karo_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| {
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

// Why a criss-cross merge's file stops where its real bases do not agree and git's virtual base holds the bases' own conflict: a rule
// that read those marker lines would write them into the file.
pub(super) const VIRTUAL: &str =
    "a merge of two merge bases whose virtual base holds their own conflict, the real bases resolving it differently";

// Does a virtual base `base` hold its bases' own conflict - a line opening with git's conflict marker?
pub fn conflicted(base: &str) -> bool {
    base.lines().any(|l| l.starts_with("<<<<<<<"))
}

// The file `path` of the merge in progress at `root`, its rule asked again of each real merge base of the merge's two heads: see
// [`Bases`]. `sides` is the file's base, ours and theirs, and `rule` its rule.
pub(super) fn by_real_bases(
    root: &Path,
    path: &str,
    sides: &[String],
    rule: &dyn Fn(Vec<String>) -> Result<(String, &'static str), String>,
) -> Result<Bases, String> {
    if !git_dir(root)?.join("MERGE_HEAD").exists() {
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
