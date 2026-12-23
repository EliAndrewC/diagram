// A repair's hand-in owes its review again. A change ejected by a revert keeps its record, its plan section standing on the branch,
// so its repair's builder could hand in the reverted code's section and its verdict unchanged. The first pass refuses a hand-in of
// a task whose newest earlier hand-in the lane's log reads ejected (`l7r_lane::lane_log::ejected_task`, asked of the pool's log,
// which this hand-in is not yet on) while the task's plan section in the applied tree is that ejected commit's, unchanged. A
// changed section's verdict is void by its text, the review record's own rule, so no verdict given to the reverted code passes the
// repair's.
//
// A task whose procedure replaces the plan review is asked about its close-out instead ([`close_out_again`]): its section is a
// stub, never rewritten, and the procedure's close-out stands for its review.
//
// This is asked only at the builder's review tier (`review-tier` = `builder`): past it no builder writes a plan section, the
// repair's review is the tier's batched one over its own `Decisions:` list, and an unchanged stub would refuse every repair. It is
// asked at `hand-in-base` `staged` too, beside the asks of the record and the Decisions list, since it is about the commit itself.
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

// The rule for a task whose procedure replaces the plan review. The procedure's close-out follows the hand-in, so a close-out row
// standing at the repair's hand-in was given to the ejected change's code, and is the reason it is owed again. None where no row is
// recorded: the tick holds the task until its close-out is. `task` is of the feature's directory `d`.
fn close_out_again(d: &Path, task: &str) -> Option<String> {
    if l7r_gate_plan::plan::procedure_owed(d, task).is_some() {
        return None;
    }
    // where the feature stands, whichever layout of `specs/` that is
    let record = format!(
        "{}/plan-review.json",
        l7r_records::features::lookup::place_of(d).1
    );
    Some(format!("{task} runs a procedure that replaces the plan review: its close-out row in {record} was given to the ejected change's code, so the repair owes the procedure's close-out again - drop the row (jq 'del(.tasks.{task})' {record} > {record}.new && mv {record}.new {record}), run make builder-done again, and the session runs the close-out after the hand-in"))
}

// The reason a task of `asked` owes its review again, or none; `d` is the feature's spec directory in the applied tree,
// `at_builder` whether the review tier is the builder's.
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
        // a task of another feature (`464:T82` in a repair filed under 462) is asked of its own feature's ejection, and its section
        // read from that feature's plan
        let (feature, task) = l7r_base::names::own(&key, task);
        let d = if feature == key {
            d.to_path_buf()
        } else {
            l7r_gate_task_base::place::spec_dir(asked.tree, feature)?
        };
        let name = d.file_name()?.to_string_lossy().into_owned();
        // each side's whole plan, its rolled-over parts too, the ejected commit's read at that commit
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
