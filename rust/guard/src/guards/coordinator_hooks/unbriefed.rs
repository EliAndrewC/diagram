//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`, `unbriefed` (feature 470 T13, filed as 462 T484 and 451 T484 by T353's builder, 2026-11-27): A BUILDER BRIEFED BY HAND IS HELD AT
//! ITS FIRST EDIT OF THE COORDINATOR'S TREE. `builder_brief_hooks` judges a dispatch by its prompt: a pool tree named, a marker, or a
//! `STOP POINT` line (451 T353). Of the 357 ad-hoc dispatches of 2026-11-20..27 that wrote source naming no pool tree
//! (`docs/records/measurements/2026-11-27/builder-brief-clone/t353-week.tsv`), that rule refuses 23 and misses 334 - 331 before the line
//! existed, 3 after it - and since 2026-12-01 a brief kept in a file (`Your full brief is at <file>`) puts its STOP POINT line out of
//! the prompt's sight. A prompt-reading rule cannot see a builder that names nothing; what it DOES is seen: its Edit, Write or
//! `NotebookEdit` of a file of the coordinator's tree. So here, where the main session's own writes are judged (rule `COORDINATOR_ONLY_ORCHESTRATES.other_writes`), an ad-hoc
//! subagent's write of a file `COORDINATOR_ONLY_ORCHESTRATES.other_writes` holds is refused where its dispatch - its own transcript's first row, `shared::context::brief`,
//! as `context_cap_hooks` reads it - carries no `BUILDER-BRIEF` line. A READER IS NEVER REFUSED: nothing here judges a read, a
//! dispatch, or a call outside the coordinator's tree, so the 107 dispatches of that week that wrote nothing are untouched.
//!
//! Passed: a defined agent (`<tree>/.claude/agents/<type>.md`: `spec-amend` writes a spec there by design), a briefed builder (its
//! marker; `builder_confine_hooks` holds it to its own tree), the kept files and the git directory (a report, a handoff), scratch
//! and a pool tree's files, and a subagent whose brief cannot be read (a guard that cannot see does not guess, as the context cap).
//! The escapes: the dispatch's own `BUILDER_BRIEF_OK: <reason>` line (the one `builder_brief_hooks` takes - an ad-hoc agent sent to
//! edit the coordinator's tree states why it is no builder at its dispatch), or the clone's live `COORDINATOR_EDIT_OK` permit.
//!
//! NOT SEEN: a subagent's shell write (only the edit tools are judged: `held_shell`'s walk is the main session's, and a builder's
//! edits measured in T353's week were Edit and Write calls), and a write outside the coordinator's tree (a hand worktree's).

use std::path::Path;

use serde_json::Value;

use super::{held_edit, permit};
use crate::guards::builder_brief_hooks::escape;
use crate::protocol::{Answer, Event};
use crate::shared::builder_brief;
use crate::shared::context::{brief, own_transcript};
use crate::shared::escape::enough;
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;

/// A name a path can take: an agent's id or type.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The verdict on a subagent's call (the caller has seen its `agent_id`).
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn judge(
    event: &Event,
    session: &Session,
    clone: Option<&Path>,
    at: f64,
) -> Vec<Answer> {
    let Some(clone) = clone else {
        return Vec::new();
    };
    if !matches!(event.tool(), "Edit" | "Write" | "NotebookEdit") {
        return Vec::new();
    }
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let file = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    let Some((_, rel)) = Some(file)
        .filter(|f| f.starts_with('/'))
        .and_then(|f| held_edit(f, clone))
    else {
        return Vec::new();
    };
    let kind = field(&event.input, "agent_type");
    let defined = plain(kind) && builder_brief::defined_check(clone, kind);
    let agent = field(&event.input, "agent_id");
    if defined || !plain(agent) {
        return Vec::new();
    }
    // a tree with no builder pool has no builder to brief, as for the main session
    if !crate::shared::builder_pool::read_all(&super::common_of(clone))
        .iter()
        .any(|t| !t.coordinator())
    {
        return Vec::new();
    }
    let Some(own) = own_transcript(field(&event.input, "transcript_path"), agent) else {
        return Vec::new();
    };
    let text = brief(&own);
    if text.trim().is_empty() || builder_brief::parse(&text).is_some() {
        return Vec::new();
    }
    let record = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(400).collect();
        log::fire("coordinator", what, &detail, rule, &event.input, session);
    };
    if let Some(why) = escape(&text).filter(|w| enough(w) && !w.starts_with('<')) {
        record("escaped", &format!("{rel}: {why}"), "builder-brief-ok");
        return Vec::new();
    }
    if let Some(why) = permit(clone, at) {
        record("escaped", &format!("{rel}: {why}"), "coordinator-permit");
        return Vec::new();
    }
    record("blocked", &rel, "unbriefed");
    vec![Answer::Refuse(refusal(&rel, clone))]
}

/// The refusal: what the subagent is, and what the session that dispatched it runs instead.
pub(super) fn refusal(rel: &str, clone: &Path) -> String {
    format!(
        "BLOCKED: {rel} - this subagent was dispatched with no BUILDER-BRIEF line and writes in the coordinating session's tree \
         ({}).\n\
         Stop and report this to the session, which briefs a builder with  make builder-brief T=<task> F=<feature> KIND=fix  (a pool \
         tree of its own).\n\
         Not a builder: the session re-dispatches with a prompt line  BUILDER_BRIEF_OK: <why, two words or more>  (recorded)\n",
        clone.display()
    )
}
