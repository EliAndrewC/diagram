// THE REPAIR'S HAND-IN OWES ITS REVIEW AGAIN (feature 461 T136, plan D21 step 3's rule (iv)): a change ejected by a revert keeps its
// record - its plan section stands on the branch (D21 step 3) - so its repair's builder could hand in the reverted code's section
// and its verdict unchanged. The first pass refuses a hand-in of a task whose newest EARLIER hand-in the lane's log reads ejected
// (`l7r_lane::lane_log::ejected_task`, asked of the pool's log without this hand-in, which is not yet on it) while the task's plan
// section in the applied tree is that ejected commit's, unchanged; a changed section's verdict is void by its text (the review
// record's own rule), so no verdict given to the reverted code passes the repair's.
//
// A task whose procedure replaces the plan review (485 T19) is asked of its close-out instead ([`close_out_again`]): its section is a
// stub, never rewritten, and the procedure's close-out stands for its review.
//
// Asked only at the builder's review tier (`review-tier` = `builder`, 461 T171): past it no builder writes a plan section, the
// repair's review is the tier's batched one over its own `Decisions:` list, and an unchanged stub would refuse every repair - a
// decision where D21 is silent, the easier route that keeps the rule's purpose. Asked at `hand-in-base` `staged` too, beside the
// record's and the Decisions list's asks, being the commit's own.
//
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged

use std::path::Path;

use l7r_base::plan_text::task_sections;
use l7r_lane::lane_log;
use l7r_records::features::archive::plan_parts;

use super::Asked;

// Whether `task`'s section of the plan `now` is `then`'s, unchanged (whitespace at its ends aside): none in `then` is no section to
// carry, never unchanged.
#[must_use]
pub(super) fn unchanged(now: &str, then: &str, task: &str) -> bool {
    let of = |text: &str| task_sections(text).remove(task);
    match (of(now), of(then)) {
        (Some(a), Some(b)) => a.trim() == b.trim(),
        _ => false,
    }
}

// Rule (iv) of a task whose procedure replaces the plan review (485 T19; 483 T59's repair r488, 2026-12-13): its section is a stub
// the repair never rewrites, and its review is the procedure's close-out, which follows the hand-in - so a close-out row standing at
// the repair's hand-in (`task` of the feature's directory `d`, named `name`) was given to the ejected change's code: the reason it
// is owed again; none recorded, none, the tick holding the task until its close-out is.
fn close_out_again(d: &Path, task: &str) -> Option<String> {
    if l7r_gate_plan::plan::procedure_owed(d, task).is_some() {
        return None;
    }
    // where the feature stands, either layout (498 T03)
    let record = format!(
        "{}/plan-review.json",
        l7r_records::features::lookup::place_of(d).1
    );
    Some(format!("{task} runs a procedure that replaces the plan review: its close-out row in {record} was given to the ejected change's code, so the repair owes the procedure's close-out again - drop the row (jq 'del(.tasks.{task})' {record} > {record}.new && mv {record}.new {record}), run make builder-done again, and the session runs the close-out after the hand-in"))
}

// Rule (iv)'s reason for `asked`, the feature's spec directory `d` in the applied tree, or none; `at_builder` the review tier's
// reading.
pub fn refusal(asked: &Asked, d: &Path, at_builder: bool) -> Option<String> {
    if !at_builder {
        return None;
    }
    let common = super::super::common_dir(asked.tree).ok()?;
    let lane = lane_log::lines_of(&lane_log::write::path(&common));
    if lane.is_empty() {
        return None;
    }
    let pool = lane_log::lines_of(&common.join(l7r_base::names::POOL_LOG));
    let all = lane_log::hand_ins(&pool);
    let name = d.file_name()?.to_string_lossy().into_owned();
    let key: String = name.chars().take_while(char::is_ascii_digit).collect();
    asked.tasks.iter().find_map(|task| {
        // a task of another feature (`464:T82` of a repair filed under 462, 464 T129 f71) is asked of its own feature's ejection,
        // and its section read from that feature's plan
        let (feature, task) = l7r_base::names::own(&key, task);
        let d = if feature == key {
            d.to_path_buf()
        } else {
            l7r_gate_task_base::place::spec_dir(asked.tree, feature)?
        };
        let name = d.file_name()?.to_string_lossy().into_owned();
        // each side's whole plan, its rolled-over parts too (477 T329), the ejected commit's read at it
        let now = plan_parts::full(&d);
        let (h, repair) = lane_log::ejected_task(&all, &lane, feature, task)?;
        if l7r_gate_plan::plan::replaces_plan_review(&d, task) {
            return close_out_again(&d, task);
        }
        let home = l7r_gate_core::spec_dir::rel_at(asked.tree, &h.commit, &name);
        let at = |rel: &str| {
            let spec = format!("{}:{home}/{rel}", h.commit);
            let (rc, text) = super::super::unfinished::git(asked.tree, &["show", &spec]).ok()?;
            (rc == 0).then_some(text)
        };
        at(plan_parts::PLAN)?;
        let then = plan_parts::full_at(&at, asked.tree, &h.commit, &home);
        if !unchanged(&now, &then, task) {
            return None;
        }
        let short = h.commit.get(..10).unwrap_or(&h.commit);
        let r = if repair.is_empty() { String::new() } else { format!(" (repair {repair})") };
        Some(format!("{task}'s plan section is the ejected change {short}'s, unchanged{r} - its verdict was given to the code the revert took out, so the repair owes its review again: rewrite the section for the repair's code (what changed and why), ask its plan review, then run make builder-done again"))
    })
}

#[cfg(test)]
mod tests;
