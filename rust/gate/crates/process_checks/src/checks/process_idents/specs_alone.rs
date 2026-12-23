// A CHANGE UNDER `specs/` ALONE (511 T26): what of the check it can turn red, judged with no other file of the tree read.
//
// WHY: a task filing writes a task line and a plan stub under `specs/`, and the whole check - every citation, setting, ident and test
// of the tree, and a grep of it - cost each 15 CPU-seconds, about 45 times an hour (2026-12-22 and 23). None of those is read from
// `specs/`: `cite.rs`'s `CITED`, `settings.rs`'s files and the one grep (`refs.rs`, 495 T45) all leave it out. Three judgments do reach it:
// - `history_on_change` (`capture.rs`): a ticked line marked as changing a rule. Read here as the whole check reads it.
// - an ident's `refs.json`, whose `names` holds a path while git holds it: one added or deleted under `specs/` can make it stale.
// - `checklist.rs`: a `self-assessment.md` anywhere in the tree is a checklist.
// A change that may move either of the last two is given to the whole check, and so is one touching any path outside `specs/`.
//
// What was red at the base already is not said: a check handed a base answers for the change (511 T09). Validation names no base and
// runs the whole check. A judgment added to the check that reads `specs/` is added here too.

use std::path::Path;

use super::{capture, git_lines, refs, Verdict};

// The verdict on what `root` changes against `base` - committed, uncommitted and untracked - where all of it is under `specs/` and
// the change moves no more than `history_on_change`; none where the whole check is wanted: no change at all, or one git cannot list, too.
pub(super) fn judged(root: &Path, base: &str) -> Option<Verdict> {
    // a rename as its two paths; a name git quotes opens with `"`, so it is no path under `specs/` here
    let diff = ["diff", "--name-status", "--no-renames", base];
    let mut changed = Vec::new();
    let mut placed = l7r_base::untracked::files(root)?;
    for line in git_lines(root, &diff).ok()? {
        let (status, path) = line.split_once('\t')?;
        if status == "M" {
            changed.push(path.to_owned());
        } else {
            placed.push(path.to_owned());
        }
    }
    let alone = |p: &String| p.starts_with(refs::SPECS) && !p.ends_with("self-assessment.md");
    let count = changed.len() + placed.len();
    let all = changed.iter().chain(&placed).all(alone);
    if count == 0 || !all || refs::placed_named(root, &placed) {
        return None;
    }
    let mut problems = Vec::new();
    capture::check(root, &mut problems);
    Some(Verdict {
        problems,
        owed: Vec::new(),
        owed_read: false,
        events: Vec::new(),
        summary: format!(
            "{count} file(s) changed, all under {}, where no citation, setting or ident is read; its ticked task lines read, the rest left to validation",
            refs::SPECS
        ),
    })
}
