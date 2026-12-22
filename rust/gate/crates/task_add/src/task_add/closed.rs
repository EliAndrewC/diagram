// A filing into a closed feature (470 T153; 489 T02 made it a refusal), moved out of `task_add.rs` at the 1,000-line bar by 477 T542.

use std::path::Path;

use l7r_records::features::{closed_by_status, closed_text, successors};

use crate::tick::spec_dir;

// A FILING INTO A CLOSED FEATURE (489 FR-010): refused, nothing written, whatever its count, where the spec's `**Status**:` closes the
// feature (`l7r_records::features::CLOSING`) - the head of the refusal, `None` for an open one. Reverses 470 T153's DECISION "said, not
// refused" (on 2026-12-05 four boxes so filed sat unseen, 467 T60, T61; 464 T179, T180): a closed feature's directory is read by no
// live work (489 FR-008), so a finding in its code goes to its successor.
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

// Where the refused task goes instead (489 D1, D3): the successors the spec text `text` of the feature at `d` names and the command
// filing into the last one whose spec is not Closed (a successor with no directory read as open); with none named, one claimed and
// recorded first.
pub(super) fn elsewhere(d: &Path, text: &str) -> Option<String> {
    let named = successors(text);
    if named.is_empty() {
        return None;
    }
    let (root, _) = l7r_records::features::lookup::place_of(d);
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

// With no successor named (489 D3): one claimed and recorded first.
pub(super) const NONE_NAMED: &str = "Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there";
