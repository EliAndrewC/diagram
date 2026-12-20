// THE CHANGES THE TIER REVIEW LEAVES OUT (490 T28, moved from 485 T12; 485 plan D5): past review-tier `builder` the batched review
// leaves out every change whose every task runs a procedure replacing the plan review (`[procedure: <name>]`, its file saying
// `replaces: plan review`), its close-out recorded or not - that task's judgment is its close-out (`make procedure-close`), which
// the tick, the push (`plan`'s `procedure::push_rows`, 485 T82) and the landing's first pass hold it on at every tier. A change with a
// task of the default beside one, or naming no task (a fix-up's, an integrate repair's), is reviewed as before. Each one left out is
// named by one line at the bundle's end, so the reader sees what the batch holds beside what it judges.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`

use std::fmt::Write as _;
use std::path::Path;

use super::Shown;

// `shown` split into the changes the review reads and those it leaves out, each in its order, their tasks' lines read in `tree`.
pub(super) fn left_out(tree: &Path, shown: Vec<Shown>) -> (Vec<Shown>, Vec<Shown>) {
    shown.into_iter().partition(|s| !replaces(tree, s))
}

// Whether every task of `s`'s hand-in runs a procedure replacing the plan review, each read by its own feature (`<feature>:<task>`).
fn replaces(tree: &Path, s: &Shown) -> bool {
    let c = &s.change;
    !c.tasks.is_empty()
        && c.tasks.iter().all(|t| {
            let (feature, task) = l7r_base::names::own(&c.feature, t);
            l7r_gate_plan::plan::resolve_feature(feature, tree)
                .is_some_and(|dir| l7r_gate_plan::plan::replaces_plan_review(&dir, task))
        })
}

// The bundle's closing section naming each change of `left`, empty where none.
pub(super) fn text(left: &[Shown]) -> String {
    if left.is_empty() {
        return String::new();
    }
    let mut out = "## Changes left out\n\nEach task of these runs a procedure that replaces the plan review (490 T28, 485 plan D5): its close-out, recorded by `make procedure-close`, is its judgment, held at the tick, the push and the landing's first pass. File no finding on them.\n\n".to_owned();
    for s in left {
        let c = &s.change;
        let _ = writeln!(
            out,
            "- {} - {} (feature {}, tasks {})",
            &c.commit[..c.commit.len().min(10)],
            s.subject,
            c.feature,
            c.tasks.join(", ")
        );
    }
    out
}

#[cfg(test)]
mod tests;
