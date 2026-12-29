// A filing into a closed feature, and where a task goes that its feature cannot take.

use std::path::Path;

use karo_records::features::{closed_by_status, closed_text, successors};

use crate::tick::spec_dir;

// The head of the refusal of a filing into a feature whose spec's `**Status**:` closes it, whatever its count; `None` for an open one.
// It refuses and does not only warn, because no live work reads a closed feature's directory and a box there would never be seen: a
// finding in its code goes to its successor.
// PROCESS: FEATURE_TASK_CAP.closed_takes_none
pub(super) fn refusal(d: &Path, text: &str) -> Option<String> {
    if !closed_text(text) {
        return None;
    }
    let status = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Status**:"))
        .map(str::trim)
        .unwrap_or_default();
    let status: String = status.chars().take(80).collect();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    Some(format!("task-add: refused, nothing written - {name}'s spec Status closes it ({status}): a Closed feature takes no task, whatever its count (489 FR-010)"))
}

// Where the refused task goes instead: the last successor the spec text `text` names whose own spec is not Closed, with the command that
// files there. A successor with no directory is read as open. Where all are Closed a further one is claimed first; `None` where the
// spec names none.
// PROCESS: FEATURE_TASK_CAP.task_cap
// PROCESS: FEATURE_TASK_CAP.closed_takes_none
pub(super) fn elsewhere(d: &Path, text: &str) -> Option<String> {
    let named = successors(text);
    if named.is_empty() {
        return None;
    }
    let (root, _) = karo_records::features::lookup::place_of(d);
    let open = named
        .iter()
        .rev()
        .find(|n| spec_dir(&root, n).is_none_or(|s| !closed_by_status(&s).unwrap_or(false)));
    let list = named.join(", ");
    Some(match open {
        Some(n) => format!("File it in a successor its spec's **Successors**: line names - {list} - `make task-add F={n}` (the last one whose spec is not Closed, 489 D1)"),
        None => format!("File it in a successor its spec's **Successors**: line names - {list} - every one of them Closed: claim a further successor (`make claim SLUG=<slug>`) and record it on that line by a spec amendment (489 D3)"),
    })
}

// What is said where the spec names no successor.
pub(super) const NONE_NAMED: &str = "Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there";
