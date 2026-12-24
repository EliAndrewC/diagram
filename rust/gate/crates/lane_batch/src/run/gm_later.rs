// A bisection's prefix refused on a question for the GM that a later change of the batch settled. The first pass's `gm-questions`
// row (`rust/gate/crates/cohort/src/push.rs`, which runs `gm-review owed-check`) refuses a push that holds a question still owed
// its escalation-check. A prefix of a snapshot batch can hold the commit that filed a question without the later commit that
// recorded its KEEP or CUT. The refusal is then no red of the prefix, which is gated alone and never pushed, just as with a spec
// row that a later change fixed ([`super::spec_taken::fixed_later`]).
//
// The check itself looks for a settled row on `develop` and `staging` too (`SETTLED_ON` in
// `rust/gate/crates/reviews/src/reviews/gm_review.rs`), but a prefix is judged by its own tree's build of the gate, which can be
// older than that look. So the runner's own build reads it here, against the candidate at the batch's ref. Unread, the refusal
// names no change, and the batch would stop on a question already settled.
//
// A question is matched by its kind and text, not its row number: rows are appended, and two refs need not number a question
// alike. It is settled where its status is no longer `owed` or `reviewed` is set, as `settled` in `gm_review.rs` has it. The
// features read are those whose rows the prefix changed against `origin/main`, as the check reads its delta. A prefix that holds
// no owed question was refused for another cause; that one, and one whose question the candidate still owes, are left to the
// caller as refusals.

use std::path::Path;

use serde_json::Value;

use super::git;

// The gm-questions row's refusal text (`rust/gate/crates/cohort/src/push.rs`), as the red unit's shortened text keeps it.
const ROW: &str = "a question for the GM in this push is still owed escalation-check";

// The rows' file in a feature's spec directory, `ROWS` in `gm_review.rs`.
const ROWS: &str = "gm-review.jsonl";

// Whether `row` is the gm-questions row.
#[must_use]
pub fn is_row(row: &str) -> bool {
    row.contains(ROW)
}

// The rows of `path` at `rev`, each a JSON object; none where `rev` lacks the file.
fn rows(tree: &Path, rev: &str, path: &str) -> Vec<Value> {
    git(tree, &["show", &format!("{rev}:{path}")])
        .1
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// Whether `r` is a question still owed.
fn owed(r: &Value) -> bool {
    r["kind"] == "question" && r["status"] == "owed" && r.get("reviewed").is_none()
}

// True where the prefix at `tree`'s HEAD holds an owed question in a feature whose rows it changed against `origin/main`, and the
// candidate at `at` holds every such question settled.
#[must_use]
// PROCESS: GM_REVIEW_AFTER_LANDING.owed_question_holds
pub fn settled_later(tree: &Path, at: &str) -> bool {
    let base = git(tree, &["merge-base", "HEAD", "origin/main"]).1;
    let changed = git(tree, &["diff", "--name-only", base.trim(), "HEAD"]).1;
    let read: Vec<Option<bool>> = changed
        .lines()
        .filter(|p| p.starts_with("specs/") && p.ends_with(&format!("/{ROWS}")))
        .map(|p| settles(&rows(tree, "HEAD", p), &rows(tree, at, p)))
        .collect();
    every(&read)
}

// Whether `later`'s rows settle every question that `here`'s rows owe, matched by kind and text; none where `here` owes none.
fn settles(here: &[Value], later: &[Value]) -> Option<bool> {
    let settled = |q: &&Value| {
        let same = |l: &&Value| l["kind"] == q["kind"] && l["question"] == q["question"];
        later.iter().filter(same).any(|l| !owed(l))
    };
    let owing: Vec<&Value> = here.iter().filter(|r| owed(r)).collect();
    (!owing.is_empty()).then(|| owing.iter().all(settled))
}

// Whether some feature's rows owed a question (`read` holds each feature's [`settles`]) and every one that did is settled.
fn every(read: &[Option<bool>]) -> bool {
    let owing: Vec<bool> = read.iter().flatten().copied().collect();
    !owing.is_empty() && owing.iter().all(|s| *s)
}

#[cfg(test)]
mod tests;
