//! THE DONE FILES' MERGE (465 T13): a feature's flat `tasks-done.md` and `plan-done.md` - the whole record before the feature has an
//! archive, the tail a tick wrote since the last fold after - each appended by every tick, so two ticks on two branches append at
//! the same end and conflict. Resolved here, beside the archive's merge rule ([`super`]) and asked by the same [`super::resolve`],
//! so every site that merges main reaches it (the pulls' `land --merge-archive`, take-tip's scratch merge, the handout's and the
//! filing's `carry::resolve_all`, the lane's `onto_main`): the INCOMING side's file (stage 3, main, which has published it) kept as it
//! stands, and the stopped side's additions after the base appended after it, in its order. A task both sides ticked keeps the
//! incoming side's entry alone, as the archive's rule keeps its part (465 T05), its plan section's lead-in mark dropped with it.
//!
//! LEFT TO THE MERGE'S OWN RESOLUTION: a stopped side that changed the file other than by adding at its end (an older entry edited:
//! the rule would drop that edit), and a side that removed the file (a fold, say) - the path is not reported resolved, so the caller
//! stops on it as before.
//!
//! WHY: on 2026-12-01 ~06:30Z the lane's ticks of 465 T04-T07 on main and the session's tick of 465 T09 on staging conflicted in
//! 465's two done files at a sync and stopped it; the session united them by hand (merge e24b28c711), and its plan-done.md came out
//! with T09's headings interleaved with T05's, which this rule cannot do - each side's sections are kept whole.
//!
//! `GUARD_EDIT_OK`: 465 T13 adds the done files' merge beside the archive's rule, loosening no guard

use std::path::Path;

use super::super::{io, owned, RECORDS};
use super::run;

/// The rule's name, as a resolver reports it.
pub const RULE: &str =
    "the done files' merge: the incoming side's entries kept, the other's added after them";

/// The record a path is, where it is a feature's flat done file (`specs/<feature>/tasks-done.md` or `plan-done.md`).
#[must_use]
pub fn record_of(path: &str) -> Option<&'static str> {
    let rest = path.strip_prefix("specs/")?;
    let (feature, name) = rest.split_once('/')?;
    if feature.is_empty() {
        return None;
    }
    RECORDS.into_iter().find(|r| *r == name)
}

/// The task ids every piece of `record`'s `text` owns.
fn ids(record: &str, text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| owned(record, l))
        .flatten()
        .collect()
}

/// Whether `line` is the tick's lead-in mark of the section after it (`<!-- plan-archive: archived <date> -->`).
fn lead_in(line: &str) -> bool {
    line.starts_with("<!-- plan-archive: archived ")
}

/// The lead-in marks `out` ends with removed: they stand before a piece being cut, and go with it.
fn pop_lead_ins(out: &mut String) {
    loop {
        let start = out[..out.len().saturating_sub(1)]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        if start == out.len() || !lead_in(&out[start..]) {
            return;
        }
        out.truncate(start);
    }
}

/// `suffix` (the stopped side's text past the base) with each piece owned by `twice` alone cut, a cut piece's lead-in marks with it;
/// the ids cut, in order.
fn cut(record: &str, suffix: &str, twice: &[String]) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut gone: Vec<String> = Vec::new();
    let mut dropping = false;
    for line in suffix.split_inclusive('\n') {
        if lead_in(line) {
            // a lead-in opens the next section: whether it goes is that section's to say
            dropping = false;
        }
        if let Some(own) = owned(record, line) {
            dropping = own.iter().all(|t| twice.contains(t));
            if dropping {
                pop_lead_ins(&mut out);
                for t in own {
                    if !gone.contains(&t) {
                        gone.push(t);
                    }
                }
            }
        }
        if !dropping {
            out.push_str(line);
        }
    }
    (out, gone)
}

/// The merged text of `record` from its three sides (`base` none where both sides created the file), and the twice-ticked ids folded
/// - none where the stopped side changed the file other than by adding at its end.
#[must_use]
pub fn merged(
    record: &str,
    base: Option<&str>,
    ours: &str,
    theirs: &str,
) -> Option<(String, Vec<String>)> {
    // with no base, what both sides open with (the header line and the blank lines after it) stands for it, so it is written once
    let header = |t: &str| {
        let mut end = 0;
        for (i, line) in t.split_inclusive('\n').enumerate() {
            if i > 0 && !line.trim().is_empty() {
                break;
            }
            end += line.len();
        }
        t[..end].to_owned()
    };
    let base = match base {
        Some(b) => b.to_owned(),
        None if ours.starts_with("# ") && header(ours) == header(theirs) => header(ours),
        None => String::new(),
    };
    // the base whole, or past a change in its trailing blank lines alone
    let suffix = ours
        .strip_prefix(base.as_str())
        .or_else(|| ours.strip_prefix(base.trim_end()))?;
    let had = ids(record, &base);
    let theirs_new: Vec<String> = ids(record, theirs)
        .into_iter()
        .filter(|t| !had.contains(t))
        .collect();
    let (add, gone) = cut(record, suffix, &theirs_new);
    let text = if add.trim().is_empty() {
        theirs.to_owned()
    } else if add.starts_with(char::is_whitespace) {
        // the stopped side's own separator opens its additions
        theirs.trim_end().to_owned() + &add
    } else {
        let mut text = theirs.to_owned();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text + &add
    };
    Some((text, gone))
}

/// `path` (a flat done file, [`record_of`]) of the stopped merge in `root` resolved by the rule, written and staged: what was done,
/// or none where it is left to the merge's own resolution (a side without the file, or [`merged`]'s none).
///
/// # Errors
/// A git call or file write that fails.
pub fn resolve(root: &Path, path: &str) -> Result<Option<String>, String> {
    let Some(record) = record_of(path) else {
        return Ok(None);
    };
    let side = |n: u8| run(root, &["show", &format!(":{n}:{path}")], true);
    let (Some(ours), Some(theirs)) = (side(2)?, side(3)?) else {
        return Ok(None);
    };
    let base = side(1)?;
    let Some((text, gone)) = merged(record, base.as_deref(), &ours, &theirs) else {
        return Ok(None);
    };
    io(Path::new(path), std::fs::write(root.join(path), text))?;
    run(root, &["add", "--", path], false)?;
    Ok(Some(if gone.is_empty() {
        RULE.to_owned()
    } else {
        format!(
            "{RULE}; folded into the incoming side's {} (ticked on both sides)",
            gone.join(", ")
        )
    }))
}

#[cfg(test)]
mod tests;
