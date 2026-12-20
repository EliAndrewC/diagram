// A HAND-IN OF PROCEDURE TASKS (485 T04, plan D5): a hand-in whose every task runs a procedure replacing the plan review puts the
// section's asks off, as a build half's are ([`super::section_of`]) - it has no section, and its close-out (the process-format runs,
// the triage) is the session's dispatch after the hand-in, so asking it here would wait on what cannot run yet. The tick, the push and
// the landing's first pass still hold it until `make procedure-close` records it.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`

// ITS SCOPE IS ASKED HERE (495 T60, [`refused`]): what the close-out holds the task's commit to - a conversion's directory and the
// comments citing its ident - asked of the work before the hand-in does anything with it, and of what a stop's resume holds. WHY:
// conversion trials 7 and 8 were each refused over it at the close-out alone, after 30 to 45 review agents had run on a commit that
// could no longer change. WHY NOT IN THE FIRST PASS: by then the scratch commit holds the file, so a builder that took it out as told
// was refused again, its change read as dropped (`verified`).

use std::path::Path;

use l7r_gate_task::tick::{spec_dir, Section};

use super::{must, Found};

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
// ([`out_of_scope`]), nothing done; none where each is within it.
pub(super) fn refused(f: &Found, tree: &Path) -> Option<String> {
    let why = out_of_scope(tree, f.feature(), f.tasks());
    (!why.is_empty()).then(|| format!("hand-in: refused - nothing done: the work reaches past what its procedure's close-out takes (make procedure-close, 495 T60); answer each in {}, then run make builder-done again:\n  {}\n", tree.display(), why.join("\n  ")))
}

// Each file the work changes out of the scope of a task of `tasks` whose procedure replaces the plan review, named with its task and
// the close-out's own refusal ([`l7r_gate_plan::plan::scope_at_hand_in`]); none where no such task is handed in. A work that cannot
// be read is a refusal, never a clear.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
pub(super) fn out_of_scope(tree: &Path, feature: &str, tasks: &[String]) -> Vec<String> {
    let mut why = Vec::new();
    for task in tasks {
        let (feature, id) = l7r_base::names::own(feature, task);
        let dir =
            spec_dir(tree, feature).filter(|d| l7r_gate_plan::plan::replaces_plan_review(d, id));
        let Some(dir) = dir else { continue };
        let said = match work(tree) {
            Ok(work) => l7r_gate_plan::plan::scope_at_hand_in(tree, &dir, ("HEAD", &work), id),
            Err(e) => vec![format!("the work's scope could not be read: {e}")],
        };
        why.extend(said.into_iter().map(|w| format!("{id}: {w}")));
    }
    why
}

// The tree object of all of `tree`'s work, as the hand-in's `git add -A` would commit it, the index put back as it stood.
fn work(tree: &Path) -> Result<String, String> {
    let index = must(tree, &["write-tree"])?;
    must(tree, &["add", "-A"])?;
    let work = must(tree, &["write-tree"])?;
    must(tree, &["read-tree", &index])?;
    Ok(work)
}
