//! A conflicted `specs/*/tasks.md` hunk BOTH SIDES CHANGED, settled where the tick's rule decides it (feature 464 T118): a task's
//! block (its box's line and the lines under it) that one side REMOVED - the tick moves a ticked task to `tasks-done.md`, a withdrawal
//! drops it - or TICKED in place wins over the other side's edit of the open box. Each task block of the base is read on each side as
//! kept, removed, ticked or edited, and:
//!
//! - kept on one side: the other side's fate, whatever it is (git leaves such a block in a hunk only beside another's conflict);
//! - removed or ticked on one side, edited on the other: the removal, or the ticked block (a removal over a tick: the archive holds it);
//! - edited on both, or ticked on both, to different words: STOPS - a choice between the sides, not the tick's rule.
//!
//! A block either side added (a task it filed, an Occasions line) is kept where it stands, the clone's - ours - first, a block of
//! theirs ours added whole not doubled. Anything else STOPS as before: a line that is no list line, a base block with no task id a
//! side changed or dropped, a task a side moved or holds twice.
//!
//! WHY: on 2026-11-30 (~06:45Z) the coordinator's `make file-staged` of its tick of 464 T113 (the open line removed) met 461 T228's
//! `[blocking]` tag written on the same line on `staging`; the carry's rules (only both-added hunks) stopped it, and a hand merge
//! under `CARRY_HERE_OK` took the tick's side - the call this makes. `make carry` and `make builder-done` resolve through the same
//! rules ([`super::keep_both`]), so a hand-in meeting a tick is settled the same way.

use super::{blocks, listed, Kind, CHANGED};

/// The task id of a block whose first line is a box, `- [ ] T<n> ...` or `- [x] T<n> ...`.
fn id(block: &str) -> Option<&str> {
    let line = block.split_inclusive('\n').next()?;
    let rest = line
        .strip_prefix("- [ ] ")
        .or_else(|| line.strip_prefix("- [x] "))?;
    let word = rest.split_whitespace().next()?;
    let digits = word.strip_prefix('T')?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then_some(word)
}

/// One side read against the base: for each base block the side's block that stands for it (none: removed), and the side's added
/// blocks, each with the number of base blocks before it.
struct Read<'a> {
    holds: Vec<Option<&'a str>>,
    added: Vec<(usize, &'a str)>,
}

fn read<'a>(base: &[String], side: &'a [String]) -> Result<Read<'a>, String> {
    let mut holds: Vec<Option<&str>> = vec![None; base.len()];
    let mut added = Vec::new();
    let mut next = 0;
    for block in side {
        let found = match id(block) {
            Some(task) => base.iter().position(|b| id(b) == Some(task)),
            None => (next..base.len()).find(|&j| id(&base[j]).is_none() && base[j] == *block),
        };
        match found {
            Some(j) if j < next || holds[j].is_some() => {
                return Err(format!(
                    "a side moved or doubled a task's block: {}",
                    block.split_inclusive('\n').next().unwrap_or("").trim_end()
                ))
            }
            Some(j) => {
                holds[j] = Some(block);
                next = j + 1;
            }
            None => added.push((next, block.as_str())),
        }
    }
    Ok(Read { holds, added })
}

/// What one side did to the base block `base`: kept it, removed it, ticked it or edited the open box.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate<'a> {
    Kept,
    Removed,
    Ticked(&'a str),
    Edited(&'a str),
}

fn fate<'a>(base: &str, held: Option<&'a str>) -> Fate<'a> {
    match held {
        None => Fate::Removed,
        Some(block) if block == base => Fate::Kept,
        Some(block) if block.starts_with("- [x] ") => Fate::Ticked(block),
        Some(block) => Fate::Edited(block),
    }
}

/// A FOLDED FINDING IS NEVER DROPPED (477 T26): a note `make task-add FOLD_INTO=T<n>` wrote under an open box is work of its own, so
/// an edit that added one, met by the other side's removal or tick of the box, stops naming it - the tick's rule would drop it whole,
/// and a finding filed nowhere else would be lost.
fn lost<'a>(base: &str, ours: Fate<'a>, theirs: Fate<'a>) -> Option<&'a str> {
    use Fate::{Edited, Removed, Ticked};
    let ((Edited(edit), Removed | Ticked(_)) | (Removed | Ticked(_), Edited(edit))) =
        (ours, theirs)
    else {
        return None;
    };
    let folded = l7r_gate_plan::plan::folded::FOLDED;
    edit.lines()
        .find(|l| l.starts_with(folded) && !base.lines().any(|b| b == *l))
}

/// The base block `base` as the two sides' fates settle it, or why they do not.
fn settle<'a>(base: &'a str, ours: Fate<'a>, theirs: Fate<'a>) -> Result<&'a str, String> {
    use Fate::{Edited, Kept, Removed, Ticked};
    if let Some(note) = lost(base, ours, theirs) {
        return Err(format!(
            "a finding folded under the box (make task-add FOLD_INTO=, 477 T26) would be lost, the other side removed or ticked it - file it as a task of its own or under another open box, then keep the removal: {} / {}",
            base.split_inclusive('\n').next().unwrap_or("").trim_end(),
            note.trim()
        ));
    }
    Ok(match (ours, theirs) {
        (Kept, Kept) => base,
        (Removed, _) | (_, Removed) => "",
        (Kept | Edited(_), Ticked(t))
        | (Ticked(t), Kept | Edited(_))
        | (Edited(t), Kept)
        | (Kept, Edited(t)) => t,
        (Ticked(a), Ticked(b)) | (Edited(a), Edited(b)) if a == b => a,
        _ => {
            return Err(format!(
                "both sides changed one task's block differently: {}",
                base.split_inclusive('\n').next().unwrap_or("").trim_end()
            ))
        }
    })
}

/// A side's added blocks that stand before the base block `at` (after the last, at the base's length).
fn here<'a>(read: &Read<'a>, at: usize) -> Vec<&'a str> {
    read.added
        .iter()
        .filter(|(before, _)| *before == at)
        .map(|(_, block)| *block)
        .collect()
}

/// One conflicting hunk with base lines, settled by the tick's rule (the module's doc): its merged text, or why it is left to a hand.
pub(super) fn merged(ours: &[&str], base: &[&str], theirs: &[&str]) -> Result<String, String> {
    if [ours, base, theirs]
        .iter()
        .any(|side| side.iter().any(|l| !listed(l)))
    {
        return Err(CHANGED.to_owned());
    }
    let (base, ours, theirs) = (
        blocks(base, Kind::Tasks),
        blocks(ours, Kind::Tasks),
        blocks(theirs, Kind::Tasks),
    );
    let (mine, other) = (read(&base, &ours)?, read(&base, &theirs)?);
    // a base block with no task id is the tick's business on neither side: changed or dropped by either, it stops
    if (0..base.len())
        .any(|j| id(&base[j]).is_none() && (mine.holds[j].is_none() || other.holds[j].is_none()))
    {
        return Err(CHANGED.to_owned());
    }
    let mut out = String::new();
    for at in 0..=base.len() {
        let own = here(&mine, at);
        out.extend(own.iter().copied());
        out.extend(
            here(&other, at)
                .into_iter()
                .filter(|block| !own.contains(block)),
        );
        if let Some(block) = base.get(at) {
            out += settle(
                block,
                fate(block, mine.holds[at]),
                fate(block, other.holds[at]),
            )?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
