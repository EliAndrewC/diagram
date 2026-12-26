// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`
// `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`, `unbriefed`: a builder briefed by hand is held at its first edit of the
// coordinator's tree. `builder_brief_hooks` judges a dispatch by its prompt: a pool tree named, a marker, or a `STOP POINT` line.
// It cannot see a builder whose prompt names nothing, or whose brief is kept in a file (`Your full brief is at <file>`); what the
// builder does is seen. So here, where the main session's own writes are judged, an ad-hoc subagent's Edit, Write or
// `NotebookEdit` of a file `COORDINATOR_ONLY_ORCHESTRATES.other_writes`, `spec_and_plan_writes` or `code_writes` holds is refused
// where its dispatch - its own transcript's first row, `l7r_lane_facts::context::brief`, as `context_cap_hooks` reads it - carries no
// `BUILDER-BRIEF` line. A reader is never refused: nothing here judges a read, a dispatch, or a call outside the coordinator's
// tree.
//
// Passed: a defined agent other than `builder` (`<tree>/.claude/agents/<type>.md`: `spec-amend` writes a spec there by design,
// while an unbriefed `builder` is held as an ad-hoc one is), a briefed builder (its marker; `builder_confine_hooks` holds it to
// its own tree), the kept files and the git directory (a report, a handoff), scratch and a pool tree's files, and a subagent
// whose brief cannot be read (a guard that cannot see does not guess, as the context cap).
// The escapes: the dispatch's own `BUILDER_BRIEF_OK: <reason>` line (the one `builder_brief_hooks` takes: an ad-hoc agent sent to
// edit the coordinator's tree states why it is no builder at its dispatch), or the clone's live `COORDINATOR_EDIT_OK` permit.
//
// Not seen: a subagent's shell write (`held_shell`'s walk is the main session's alone, and such builders were found editing with
// the Edit and Write tools), and a write outside the coordinator's tree (a hand worktree's).

use std::path::Path;

use serde_json::Value;

use super::{held_edit, permit};
use crate::guards::builder_brief_hooks::escape;
use l7r_base::escape::enough;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane_facts::builder_brief;
use l7r_lane_facts::{context::brief, context::own_transcript};
use l7r_os::log;
use l7r_os::session::Session;

// A name a path can take: an agent's id or type.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// The verdict on a subagent's call (the caller has seen its `agent_id`).
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits`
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
    if !l7r_text::builder_pool::read_all(&super::common_of(clone))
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

// The refusal: what the subagent is, and what the session that dispatched it runs instead.
pub(super) fn refusal(rel: &str, clone: &Path) -> String {
    format!(
        "BLOCKED: {rel} - this subagent was dispatched with no BUILDER-BRIEF line and writes in the coordinating session's tree \
         ({}).\n\
         Stop and report this to the session, which briefs a builder with  make builder-brief T=<task> F=<feature> KIND=fix  (a pool \
         tree of its own).\n\
         Not a builder: the session re-dispatches with a prompt line  BUILDER_BRIEF_OK: <why: 2+ words, 8+ characters>  (recorded)\n",
        clone.display()
    )
}
