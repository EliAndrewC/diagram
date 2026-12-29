// THE ANSWERS OF THE FIXES MADE BY HAND, asked at the coordinator's filing, the one way such a fix reaches `staging`. A commit of the
// clone's own that changes what our process runs on, and that no hand-in and no tool made, stops the filing until its answers to
// `docs/process/hand-edit-checklist.md` are kept (`make hand-fix`, which checks them). They then follow the commit through the replay.
//
// - The coordinator's own files are never such a fix: a filing takes them with no task, the status line's template with them.
// - Nor is an entry in the old decisions' pages, a record of what was decided: the audit register's stop sends the session to write one.
// - In a paperwork dispatch's tree a page is not asked for: a close-out or a spec-cycle writes documents there, each with a record of its
//   own. That record covers no code, so code is asked for as in the coordinator's tree.
// - A tool's own commit beside the fix is filed alone, as at any other stop ([`super::kept_commits`]).
// PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_plan::plan::hand_fix::{self, unanswered};
use karo_gate_task_base::paperwork_tree;
use karo_paths::coordinator;

use super::super::branches::{short, STAGING};
use super::super::common_dir;
use super::{replay, said};

// The old decisions' index and its parts.
const DECISIONS: &str = "docs/process/process-decisions";

// The refusal of the filing of `head` from `tree`, none where every fix made by hand that `staging` lacks has its answers.
// PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit
pub(super) fn refusal(tree: &Path, head: &str) -> Result<Option<Reply>, String> {
    let own = replay::own(tree, head, STAGING)?;
    // with no commit named, `git log` would read HEAD
    if own.is_empty() {
        return Ok(None);
    }
    let mut which = vec!["--no-walk"];
    which.extend(own.iter().map(String::as_str));
    let kept = |p: &str| coordinator::kept_path(p) || p.starts_with(DECISIONS);
    let pages_too = paperwork_tree::of(tree).is_none();
    let asked =
        |p: &str| hand_fix::shapes_process(p) && !kept(p) && (pages_too || hand_fix::lands_code(p));
    let bare = unanswered::unanswered(tree, &common_dir(tree)?, &which, &asked);
    if bare.is_empty() {
        return Ok(None);
    }
    let each: Vec<String> = bare
        .iter()
        .map(|(id, subject)| format!("  {} {subject}", short(id)))
        .collect();
    let why = format!(
        "file-staged: STOPPED - {STAGING} unmoved, the clone untouched at its commit {}: no answers to docs/process/hand-edit-checklist.md are kept for what was changed by hand in:\n{}\nRead each against the questions and write its answers, then for each: make hand-fix COMMIT=<commit> ANSWERS=<file>. Then: make file-staged COMMITTED=1\n",
        short(head),
        each.join("\n")
    );
    Ok(Some(said(String::new(), why, 1)))
}
