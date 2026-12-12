//! THE PROCESS REVIEWER NOTES AND THEIR LEDGER, CHECKED WHERE THEY ARE FILED (feature 479 T03, plan D5): a filing whose commit changes
//! `docs/process/reviewer-notes.md`, one of its parts (`docs/process/reviewer-notes/`, 484 T34) or `docs/process/coverage.jsonl`
//! is asked `l7r-gate check process-coverage`'s judgment over the commit `staging` would move to, the ratchet read against
//! `staging`'s tip - what this filing changes - and stopped, `staging` unmoved, on any refusal.
//!
//! WHY: the notes and the ledger are the coordinating session's kept files and reach main through its spec-only filings, which the fast
//! track lays onto `develop` with no gate of the lane's (468 T192, [`super::super::fast_track`]), so a check at the push alone would
//! never see a note added without an id.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_checks::checks::process_coverage::{judge, Tree, LEDGER, NOTES, PARTS};

use super::super::unfinished::git;

/// A file's text at `at`, none where the commit has none.
fn show(tree: &Path, at: &str, path: &str) -> Option<String> {
    git(tree, &["show", &format!("{at}:{path}")])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .map(|(_, text)| text)
}

/// The refusals of the commit `to` that `staging`, at `tip`, would move to - none where `tip..to` changes neither the notes (head
/// or part) nor the ledger.
pub(super) fn refusals(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let changed = super::must(
        tree,
        &["diff", "--name-only", tip, to, "--", NOTES, PARTS, LEDGER],
    )?;
    if changed.is_empty() {
        return Ok(Vec::new());
    }
    let listed = super::must_raw(tree, &["ls-tree", "-r", "-z", "--name-only", to])?;
    let files: BTreeSet<&str> = listed.split('\0').filter(|p| !p.is_empty()).collect();
    let read = |p: &str| show(tree, to, p);
    let exists = |p: &str| {
        files.contains(p)
            || files
                .iter()
                .any(|f| f.strip_prefix(p).is_some_and(|r| r.starts_with('/')))
    };
    let base = show(tree, tip, LEDGER);
    Ok(judge(
        &Tree {
            read: &read,
            exists: &exists,
        },
        base.as_deref(),
    )
    .problems)
}
