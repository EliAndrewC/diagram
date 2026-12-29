// The wording fix that an accept on a plan review asked for, taken into the verdicts it recorded.

use std::path::Path;

use karo_records::features::review_record;
use serde_json::Value;

use super::super::history::History;
use super::super::rule_first;
use super::super::sections::task_sections;
use super::super::status::{section_current, splits_of};
use super::{arbiter_accept, named_tasks};

// The verdicts the accept on `trigger` recorded are of the sections' digests, so the fix it asked for voids them. They are recorded
// again at today's words, but only where each stands with the fix undone (NEW back to OLD, at one place or at all): an accept covers
// that fix and no other edit. Returns what was recorded again, nothing where no verdict is recorded or each still stands.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
pub(in crate::plan) fn arbiter_nit(
    spec_dir: &Path,
    trigger: &str,
    old: &str,
    new: &str,
) -> Result<Vec<String>, String> {
    let Some(review) = review_record::value(spec_dir) else {
        return Ok(Vec::new());
    };
    let path = spec_dir.join("plan.md");
    let plan = super::super::once::text(&path);
    let history = History::new(&path, "HEAD");
    let sections = task_sections(&plan);
    let splits = splits_of(&plan, Some(&history));
    let mut voided = Vec::new();
    for task in named_tasks(trigger) {
        let Some(section) = sections.get(&task) else {
            continue;
        };
        let undone: Vec<String> = section
            .match_indices(new)
            .map(|(at, _)| format!("{}{old}{}", &section[..at], &section[at + new.len()..]))
            .chain([section.replace(new, old)])
            .collect();
        let clear = review["tasks"][&task]["verdict"] == "CLEAR";
        let planned = |s: &str| section_current(&review, &plan, &task, s, Some(&history), &splits);
        let ruled = |s: &str| rule_first::alone::holds(&review, spec_dir, &task, s);
        for (what, recorded, stands) in [
            ("plan verdict", clear, &planned as &dyn Fn(&str) -> bool),
            (
                "process rule",
                rule_first::alone::cleared(&review, &task),
                &ruled,
            ),
        ] {
            if !recorded || stands(section) {
                continue;
            }
            if !undone.iter().any(|s| stands(s)) {
                return Err(format!("{task}'s {what} was not of this section with NEW put back to OLD: it holds more than the fix, and the accept covers the fix alone - undo the other edits, then the same command"));
            }
            voided.push(format!("{task}'s {what}"));
        }
    }
    if !voided.is_empty() {
        arbiter_accept(spec_dir, trigger, None).map_err(|stop| format!("{stop:?}"))?;
    }
    Ok(voided)
}
