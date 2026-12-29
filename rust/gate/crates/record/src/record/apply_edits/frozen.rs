// The freeze on a page, asked before a block of the reply is written.

use std::collections::HashSet;

use karo_text::env::Rooted;

use super::Block;

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// Why the freeze refuses the EDIT blocks this run would write, or "". They are read by the check state's own reader, whose lists of a
// round's edits they are compared with; a block `skip` names is not written, so not asked.
pub(super) fn refusal(
    root: &Rooted,
    report: &str,
    found: &[Block],
    skip: &HashSet<usize>,
) -> String {
    let skipped: Vec<bool> = found
        .iter()
        .filter(|b| matches!(b, Block::Edit(_)))
        .map(|b| skip.contains(&b.n()))
        .collect();
    let written: Vec<_> = karo_check_rounds::checks::reply::blocks(report)
        .into_iter()
        .enumerate()
        .filter(|(i, _)| skipped.get(*i) != Some(&true))
        .map(|(_, block)| block)
        .collect();
    // ESCAPE RECORDED ELSEWHERE: FREEZE_OK as write
    let reason = root.opt("FREEZE_OK").unwrap_or_default();
    let why = karo_check_rounds::checks::handle::write_refusal(
        root.path(),
        &written,
        &reason,
        karo_os::iso::now(),
    );
    if why.is_empty() {
        return why;
    }
    format!("apply-edits: refused, nothing applied - {why}\n(escape: FREEZE_OK=\"<reason: 2+ words, 8+ characters>\" before the make call)\n")
}

#[cfg(test)]
mod tests;
