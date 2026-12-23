// The union of a feature's tasks.md where both sides changed it. The pointer line of tasks.md is laid on every side first where
// either side holds it.

use std::path::Path;

use l7r_records::features::tasks::POINTER;

use super::{boxes, keep_both, merge_file, once, Kind};

// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
// Merges the conflicting `base`, `ours` and `theirs` of a feature's tasks.md by the carry's own rules, so that the lane's carry of an
// ended batch's fix-up onto `staging` settles a tasks.md as a hand-in does:
//
// - Every list line that either side added is kept, block by block.
// - A task's block that one side removed or ticked wins over the other side's edit of its open box ([`super::settled`]).
// - A box left without its lines is given them back ([`super::boxes`]).
// - A block that both sides hold and git laid twice is laid once ([`super::once`]).
//
// `root` is the repository that git's `merge-file` runs in.
//
// The pointer: a feature's first tick writes tasks.md's pointer line under its title ([`pointed`]). Two hand-ins that race for
// `staging`, of a feature with no pointer yet, both add it beside the box each of them removed. git gives that as one hunk with a line
// that is no list line, which would stop. With the pointer laid on all three texts first, the sides differ only in their boxes.
//
// # Errors
//
// Why the merge is left to a hand: two edits of one box, a line that is no list line, or two different copies of one block.
pub fn tasks_union(root: &Path, base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let sides = pointed_sides(vec![base.to_owned(), ours.to_owned(), theirs.to_owned()]);
    let (base, ours, theirs) = (sides[0].as_str(), sides[1].as_str(), sides[2].as_str());
    let dir = l7r_base::tempdir::TempDir::new("l7r-land-tasks-union");
    let mut files = Vec::new();
    for (name, text) in [("1", base), ("2", ours), ("3", theirs)] {
        let file = dir.path().join(name);
        std::fs::write(&file, text).map_err(super::super::io)?;
        files.push(file.to_string_lossy().into_owned());
    }
    let kept = keep_both(&merge_file(root, &files)?, Kind::Tasks)?;
    // git may lay a block twice where both sides hold it
    once::laid(&boxes::restored(&kept, [ours, theirs]), [ours, theirs])
}

// The three sides of a tasks.md (base, ours, theirs), each [`pointed`] where ours or theirs holds the pointer, else as they are.
// [`tasks_union`] and the carry's rule for an unmerged tasks.md (`resolved` in `carry.rs`) both merge the sides in this form.
pub fn pointed_sides(sides: Vec<String>) -> Vec<String> {
    let laid = sides[1..].iter().any(|t| t.lines().any(|l| l == POINTER));
    if !laid {
        return sides;
    }
    sides.iter().map(|t| pointed(t)).collect()
}

// `text` with the pointer line of tasks.md once, under its title or at its top, and a blank line after it. This is where the tick
// lays it (`features::tasks::archive_text` of `l7r_records`).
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
