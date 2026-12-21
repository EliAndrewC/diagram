// THE ROUND ARBITER'S RULING ON A BATCH (494 T35, moved down from `end.rs`): where rulings are read and whether one names a batch - read
// by `make lane-end`, `make lane-eject` and the moot of a repair a ruling closed.

use l7r_gate_core::Reply;
use std::path::{Path, PathBuf};

use l7r_check_rounds::checks::arbiter::{rulings_of, spec_dirs};
use serde_json::Value;

use crate::git::git;

// Whether `text` names `id` as a whole name: `lane-13` in `lane-13's`, never in `lane-130`.
#[must_use]
pub fn names_batch(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + id.len()..].chars().next();
        let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
        !part(before) && !part(after)
    })
}

// The trees whose `specs/*/arbiter.jsonl` are read: the one the verb runs in, then the coordinator's tree, where the arbiter records a
// ruling uncommitted (the layout resolver's: today's clone, `/diagram/.worktrees/coordinator` in the develop branch layout, never
// the main checkout; 463 T068), once each.
#[must_use]
pub fn roots(common: &Path, cwd: &Path) -> Vec<PathBuf> {
    let top = git(cwd, &["rev-parse", "--show-toplevel"])
        .map_or_else(|| cwd.to_path_buf(), |t| PathBuf::from(t.trim()));
    let clone = l7r_base::layout::Layout::from_common(common).coordinator();
    let mut out = vec![top];
    if !out.contains(&clone) {
        out.push(clone);
    }
    out
}

// The row of the ruling on `trigger`, from the first of `roots` that records one.
#[must_use]
pub fn ruling(roots: &[PathBuf], trigger: &str) -> Option<Value> {
    roots
        .iter()
        .flat_map(|r| spec_dirs(r, ""))
        .filter_map(|d| rulings_of(&d).get(trigger).cloned())
        .find(|row| row["ruling"].as_str().is_some_and(|r| !r.trim().is_empty()))
}

// A verb's refusal: its words on stderr, nothing on stdout.
#[must_use]
pub fn refuse(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// The first `ask:<trigger>` the reason names, its surrounding punctuation dropped.
#[must_use]
pub fn trigger_of(reason: &str) -> Option<String> {
    reason.split_whitespace().find_map(|w| {
        let at = w.find("ask:")?;
        let t = w[at..].trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'));
        (t.len() > "ask:".len()).then(|| t.to_owned())
    })
}

#[cfg(test)]
mod tests;
