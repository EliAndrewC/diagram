// A hand-in whose every task runs a procedure that replaces the plan review puts the section's asks off, as a build half's are
// ([`super::section_of`]). It has no section, and its close-out (the process-format runs, the triage) is the session's dispatch
// after the hand-in, so asking for it here would wait on what cannot run yet. The tick, the push and the landing's first pass still
// hold the task until `make procedure-close` records its close-out.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

// The scope of a procedure task's work is asked here ([`refused`]): what the close-out holds the task's commit to - a conversion's
// directory and the comments citing its ident - is asked of the work before the hand-in does anything with it, and of what a stop's
// resume holds. Asked at the close-out alone, it would refuse a commit that can no longer change, after dozens of review agents had
// run on it. It is not in the first pass either: by then the scratch commit holds the file, so a builder that took it out as told
// would be refused again, its change read as dropped (`verified`).

use std::path::Path;

use l7r_gate_task_tick::tick::{spec_dir, Section};

use super::{kept_work, Found};

// [`super::section_of`] for a hand-in of `tasks` of `dir`.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
pub(super) fn section_for(kind: &str, dir: &Path, tasks: &[String]) -> Section {
    if !tasks.is_empty()
        && tasks
            .iter()
            .all(|t| l7r_gate_plan::plan::replaces_plan_review(dir, t))
    {
        return Section::Closing;
    }
    super::section_of(kind)
}

// The refusal of a hand-in whose work, uncommitted on `tree`'s HEAD, holds a file out of the scope of one of its tasks
// ([`out_of_scope`]), nothing done; none where each is within it. `kept` is the work's commit where this run made one.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.scope_asked_at_hand_in
pub fn refused(f: &Found, tree: &Path, kept: Option<&str>) -> Option<String> {
    let why = out_of_scope((tree, kept), f.feature(), f.tasks());
    (!why.is_empty()).then(|| format!("hand-in: refused - nothing done: the work reaches past what its procedure's close-out takes (make procedure-close, 495 T60); answer each in {}, then run make builder-done again:\n  {}\n", tree.display(), why.join("\n  ")))
}

// Each file the work changes out of the scope of a task of `tasks` whose procedure replaces the plan review, named with its task and
// the close-out's own refusal ([`l7r_gate_plan_procedure::procedure::scope_at_hand_in`]); none where no such task is handed in. A work that cannot
// be read is a refusal, never a clear.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.scope_asked_at_hand_in
pub(super) fn out_of_scope(
    (tree, kept): (&Path, Option<&str>),
    feature: &str,
    tasks: &[String],
) -> Vec<String> {
    let mut why = Vec::new();
    for task in tasks {
        let (feature, id) = l7r_base::names::own(feature, task);
        let dir =
            spec_dir(tree, feature).filter(|d| l7r_gate_plan::plan::replaces_plan_review(d, id));
        let Some(dir) = dir else { continue };
        let said = match kept_work::tree_of(tree, kept) {
            Ok(work) => l7r_gate_plan_procedure::procedure::scope_at_hand_in(
                tree,
                &dir,
                ("HEAD", &work),
                id,
            ),
            Err(e) => vec![format!("the work's scope could not be read: {e}")],
        };
        why.extend(said.into_iter().map(|w| format!("{id}: {w}")));
    }
    why
}

// Why each task of `tasks` whose procedure replaces the plan review is held for its question lists: its own tick, which asks every
// other task, comes after its close-out, when its builder is gone.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
pub(super) fn unanswered(tree: &Path, feature: &str, tasks: &[String]) -> Vec<String> {
    let ours = tasks.iter().filter_map(|task| {
        let (feature, id) = l7r_base::names::own(feature, task);
        let dir = spec_dir(tree, feature)?;
        l7r_gate_plan::plan::replaces_plan_review(&dir, id)
            .then(|| l7r_gate_plan::plan::questions::refusal(&dir, id, None, true))?
    });
    ours.collect()
}
