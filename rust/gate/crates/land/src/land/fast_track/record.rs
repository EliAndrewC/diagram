// A TICK WAITS FOR ITS TASK'S RECORD (490 T68's repair r631): the plan gate judges a ticked task at HEAD by its row of the feature's
// `plan-review.json`, so a tick laid onto `develop` while the row stands on `staging` alone makes the next snapshot red. WHY: 490 T03's
// close-out record was filed beside `docs/process/claims-index.json` and waited; its tick, filed alone 20 s later, did not, and
// lane-598 was refused (2026-12-18). A DECISION: the tick waits for the promotion that brings the record, rather than the row laid
// alone - the filing the row came in was held off `develop` for what it carries beside it.
//
// AND FOR ITS PLAN SECTION (489 T95), the other thing that gate reads: a hand-in's tick stands on `staging` alone, but the next
// filing's rollover archives its box (477 T588), so that filing's lay carries the tick, and not what the hand-in did to the section,
// which the filing's base holds already. WHY: 490 T59, withdrawn as already built, came onto `develop` ticked beside the unfilled
// stub its withdrawal took out (01641c0f9d, 2026-12-18), and lane-593 was refused. The same decision: the filing waits.

use std::path::Path;

use l7r_base::plan_text::{blocks, leading_tasks};
use l7r_records::features::tasks::{all_text_at, ticked_ids};
use serde_json::Value;

use super::super::carry::pick::open_plan_at;
use super::super::taken_ids::features;
use super::super::unfinished::git;

// The feature `dir`'s record as `at` holds it, Null where it holds none.
fn record(tree: &Path, at: &str, dir: &str) -> Result<Value, String> {
    // where `at` holds the feature, either layout (498 T03)
    let home = l7r_gate_core::spec_dir::rel_at(tree, at, dir);
    let (rc, text) = git(tree, &["show", &format!("{at}:{home}/plan-review.json")])?;
    Ok(if rc == 0 {
        serde_json::from_str(&text).unwrap_or_default()
    } else {
        Value::Null
    })
}

// `task`'s own blocks of `plan`, "" for none; the tick's archive markers, which stand for the sections a neighbor moved, left out.
fn section(plan: &str, task: &str) -> String {
    let own = blocks(plan)
        .into_iter()
        .filter(|(key, ..)| leading_tasks(key.trim_start_matches('#').trim()).contains(&task));
    let text: String = own.map(|(_, body, _)| body).collect();
    let lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with("<!-- plan-archive:"));
    lines.collect::<Vec<_>>().join("\n")
}

// Each task `to`, a commit laid on `from`, ticks where `from` did not, and what of it waits on `held` (`staging`): its row in the
// record, where `held` has one and `to` has not as it stands there, or its open plan section, where the two hold it otherwise (one
// of them not at all). A task with no row on `staging` and no section apart waits for nothing.
//
// # Errors
// A git call that fails.
pub(super) fn awaited(
    tree: &Path,
    from: &str,
    held: &str,
    to: &str,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in features(tree, from, to)? {
        let before = ticked_ids(&all_text_at(tree, from, &dir));
        let after = ticked_ids(&all_text_at(tree, to, &dir));
        let [staging, laid] = [record(tree, held, &dir)?, record(tree, to, &dir)?];
        let plan = |at: &str| {
            let home = l7r_gate_core::spec_dir::rel_at(tree, at, &dir);
            open_plan_at(tree, at, &format!("{home}/"))
        };
        let [staging_plan, laid_plan] = [plan(held), plan(to)];
        for id in after.difference(&before) {
            let row = &staging["tasks"][id];
            if !row.is_null() && *row != laid["tasks"][id] {
                out.push(format!(
                    "specs/{dir} {id}, whose plan-review.json row staging holds and develop lacks"
                ));
            } else if section(&staging_plan, id) != section(&laid_plan, id) {
                out.push(format!(
                    "specs/{dir} {id}, whose plan section there is not staging's"
                ));
            }
        }
    }
    Ok(out)
}
