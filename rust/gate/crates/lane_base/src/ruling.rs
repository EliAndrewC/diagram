// The round arbiter's ruling: where rulings are read, and whether one names a given batch, repair or commit. Every verb that acts
// on a ruling asks it: ending a batch or ejecting a change by hand, mooting a repair, carrying the correctness tier past a
// commit.

use karo_gate_core::Reply;
use std::path::{Path, PathBuf};

use karo_check_rounds::checks::arbiter::rulings_of;
use karo_records::features::rulings::homes;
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

// The trees whose features' rulings are read, once each: the one the verb runs in, then the coordinator's, where the
// arbiter records a ruling before anything commits it. Never the main checkout, which lags behind.
#[must_use]
pub fn roots(common: &Path, cwd: &Path) -> Vec<PathBuf> {
    let top = git(cwd, &["rev-parse", "--show-toplevel"])
        .map_or_else(|| cwd.to_path_buf(), |t| PathBuf::from(t.trim()));
    let clone = karo_text::layout::Layout::from_common(common).coordinator();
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
        .flat_map(|r| homes(r))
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
