//! THE TASKS.MD UNION (468 T174), out of `carry.rs` at the 1,000-line bar (486 T05), with the tasks.md pointer laid on each side
//! first where either side holds it.

use std::path::Path;

use l7r_shared::speckit::tasks::POINTER;

use super::{boxes, keep_both, merge_file, once, Kind};

// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
/// A feature's tasks.md whose `base`, `ours` and `theirs` conflict, merged by the carry's own rules - their UNION (468 T174): every
/// list line either side added kept by block, a task's block one side removed or ticked winning over the other's edit of its open
/// box ([`super::settled`]), a bare box given back its lines ([`super::boxes`]), a block both sides hold and git laid twice laid
/// once ([`super::once`], 477 T231) - or why it is left to a hand: two edits of one box, a line that is no list line, two different
/// copies of one block. `root` is the repository git's `merge-file` runs in. The lane's carry of an ended batch's fix-up onto
/// `staging` takes it from here, so its tasks.md conflicts settle as a hand-in's do.
///
/// THE POINTER (486 T05): a feature's first tick writes tasks.md's pointer line under its title ([`pointed`]); since each hand-in
/// commits its own tick, two hand-ins of a feature with none racing for `staging` both add it, beside the boxes each removed - one
/// hunk of a line that is no list line, which stopped. So where either side holds it, it is laid on all three first, and the sides
/// differ in their boxes alone.
///
/// # Errors
///
/// Why the three sides are not merged so.
pub fn tasks_union(root: &Path, base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let sides = pointed_sides(vec![base.to_owned(), ours.to_owned(), theirs.to_owned()]);
    let (base, ours, theirs) = (sides[0].as_str(), sides[1].as_str(), sides[2].as_str());
    let dir = l7r_shared::tempdir::TempDir::new("l7r-land-tasks-union");
    let mut files = Vec::new();
    for (name, text) in [("1", base), ("2", ours), ("3", theirs)] {
        let file = dir.path().join(name);
        std::fs::write(&file, text).map_err(super::super::io)?;
        files.push(file.to_string_lossy().into_owned());
    }
    let kept = keep_both(&merge_file(root, &files)?, Kind::Tasks)?;
    // a block both sides hold that git laid twice, laid once (477 T231)
    once::laid(&boxes::restored(&kept, [ours, theirs]), [ours, theirs])
}

/// A tasks.md's three sides - base, ours, theirs - each [`pointed`] where ours or theirs holds the pointer, else as they are: the
/// carry's rule for an unmerged tasks.md (`carry.rs`'s `resolved`) and [`tasks_union`] both merge them so (486 T05).
pub(in crate::land) fn pointed_sides(sides: Vec<String>) -> Vec<String> {
    let laid = sides[1..].iter().any(|t| t.lines().any(|l| l == POINTER));
    if !laid {
        return sides;
    }
    sides.iter().map(|t| pointed(t)).collect()
}

/// `text` with tasks.md's pointer line under its title (or at its top) and a blank after it, once - where the tick lays it
/// (`l7r_shared`'s `speckit::tasks::archive_text`).
pub(super) fn pointed(text: &str) -> String {
    if text.lines().any(|l| l == POINTER) {
        return text.to_owned();
    }
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = match lines.iter().position(|l| l.starts_with("# ")) {
        Some(h) if lines.get(h + 1).is_some_and(|l| l.trim().is_empty()) => h + 2,
        Some(h) => {
            lines.insert(h + 1, "\n");
            h + 2
        }
        None => 0,
    };
    let line = format!("{POINTER}\n");
    lines.insert(at, "\n");
    lines.insert(at, &line);
    lines.concat()
}

#[cfg(test)]
mod tests;
