// The push's rows a move brings: a feature directory whose change from one commit to the next the landing's first pass would refuse, by
// a row that reads what a push changes: the plan gate, spec-lint, the research pointers, the conflict markers and the GM's questions
// owed escalation-check. Each is asked of the check's own reading, and a finding that stands at `from` already holds nothing: the first
// pass refuses it there whatever this move does. Unasked, a tick filed before its feature had a plan review would end every batch.
//
// Where a filing is asked the other rows of that pass: the spec's verdict, the Affects line and a closing in [`super::standing`]; the
// process coverage in `coverage.rs`; the audit register in `register.rs`; the ledger's rows, which it writes itself, in `plan_rows.rs`;
// and the rows that read the whole tree in `whole.rs`. The rest read files no spec-only filing carries: code, research and generated
// pages, the Makefile.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_checks::checks::{spec_rows_brought, SPEC_ROWS_RECORD};
use l7r_gate_reviews::reviews::gm_review::questions_owed;

use super::super::must_raw;
use super::{number_of, write_at, written, written_before, Held};

// The question files of the record, whose names alone the pointers' row reads.
const QUESTIONS: &str = "research/questions/";

// Each of `dirs` the move `from` -> `to` brings a refusal of, with every row's why; `now` the copy of them as `to` has them, which
// takes the names of the record beside them.
pub fn held(
    tree: &Path,
    [from, to]: [&str; 2],
    now: &Path,
    dirs: &[String],
) -> Result<Vec<Held>, String> {
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = TempDir::new("file-staged-held-from");
    let then = scratch.path();
    written_before(tree, from, dirs, &SPEC_ROWS_RECORD, then)?;
    record_names(tree, from, then)?;
    written(tree, to, &[], &SPEC_ROWS_RECORD, now)?;
    record_names(tree, to, now)?;
    let gated = l7r_gate_plan::plan::newly_held(tree, from, to);
    let mut out = Vec::new();
    for dir in dirs {
        let number = number_of(dir);
        let mut why: Vec<String> = gated
            .iter()
            .filter(|(f, _)| f == dir)
            .map(|(_, reason)| format!("the plan gate refuses it: {reason}"))
            .collect();
        why.extend(spec_rows_brought(now, then, dir));
        // PROCESS: GM_REVIEW_AFTER_LANDING.owed_question_holds
        let was = questions_owed(tree, &then.join(dir))?;
        let asked = questions_owed(tree, &now.join(dir))?;
        let fresh = asked.iter().filter(|q| !was.contains(q));
        why.extend(fresh.map(|q| format!("a question for the GM is owed escalation-check, {q}: dispatch it, then make gm-escalated F={number} ROW=<n> VERDICT=")));
        if !why.is_empty() {
            out.push(Held {
                dir: dir.clone(),
                why: why.join("; "),
            });
        }
    }
    Ok(out)
}

// An empty file under `into` for each question file `at` holds.
fn record_names(tree: &Path, at: &str, into: &Path) -> Result<(), String> {
    let listed = must_raw(tree, &["ls-tree", "-z", "--name-only", at, "--", QUESTIONS])?;
    for rel in listed.split('\0').filter(|p| !p.is_empty()) {
        write_at(&into.join(rel), "")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
