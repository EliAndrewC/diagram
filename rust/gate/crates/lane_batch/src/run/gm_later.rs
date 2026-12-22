// A BISECTION'S PREFIX REFUSED ON A GM QUESTION A LATER CHANGE OF THE BATCH SETTLED (feature 468 T118): the first pass's
// gm-questions row (`cohort`'s `push.rs`, `gm-review owed-check`) refuses a push holding a question still owed escalation-check. A
// prefix of a snapshot batch can hold the commit that filed a question without the later commit of the same chain that recorded its
// KEEP or CUT - and the prefix's first pass runs the prefix's OWN build of the gate (`runner.rs`'s `TOOLS`: the batch's `make`s judge
// it by its tree's build), so 468 T105's look at `develop` and `staging` (`gm_review.rs`'s `SETTLED_ON`) is not there whenever the
// prefix predates T105 itself. WHY: lane-125's attempts 4 and 6 (2026-12-03 07:39Z, 07:45Z) ran the prefix ending 95fc7de4c1, whose
// `specs/449-*/gm-review.jsonl` held the homestead question 449#8 owed (filed by e75d13f5f5); its KEEP (da69bb117f) lay later in the
// snapshot and on the batch's candidate, T105 (93795bc5fc) in no change of the batch at all, the row named no change and the runner
// stopped with main unmoved for 5 hours. Read here, by the runner's own build, against the candidate at the batch's ref: where every
// question the prefix holds owed is settled there, the row is no red of the prefix, which is gated alone and never pushed, as a spec
// row a later change fixed is (465 T16, [`super::spec_taken::fixed_later`]).
//
// A QUESTION IS MATCHED BY ITS KIND AND TEXT, NOT ITS ROW NUMBER (T118's task line): rows are appended, and two refs need not number a
// question alike. Settled means what `gm_review.rs`'s `settled` means: its status no longer `owed`, or `reviewed` set. The features
// read are those whose rows the prefix changed against `origin/main`, as the check reads its delta. A prefix holding no owed question
// (the row is another cause), or one the candidate still holds owed, stops the runner as before.

use std::path::Path;

use serde_json::Value;

use super::git;

// The gm-questions row's refusal text (`cohort`'s `push.rs`), as the unit's cut keeps it.
const ROW: &str = "a question for the GM in this push is still owed escalation-check";

// The rows' file in a feature's spec directory (`gm_review.rs`'s `ROWS`).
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

// THE READING (the module's doc): true where the prefix at `tree`'s HEAD holds a question owed in a feature whose rows it changed
// against `origin/main`, and every such question is held settled by the candidate at `at`.
#[must_use]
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

// Whether `later`'s rows hold settled every question `here`'s rows hold owed, matched by kind and text; none where `here` owes none.
fn settles(here: &[Value], later: &[Value]) -> Option<bool> {
    let settled = |q: &&Value| {
        let same = |l: &&Value| l["kind"] == q["kind"] && l["question"] == q["question"];
        later.iter().filter(same).any(|l| !owed(l))
    };
    let owing: Vec<&Value> = here.iter().filter(|r| owed(r)).collect();
    (!owing.is_empty()).then(|| owing.iter().all(settled))
}

// Whether some feature's rows owed a question (`read`, each feature's [`settles`]) and every one that did is settled.
fn every(read: &[Option<bool>]) -> bool {
    let owing: Vec<bool> = read.iter().flatten().copied().collect();
    !owing.is_empty() && owing.iter().all(|s| *s)
}

#[cfg(test)]
mod tests;
