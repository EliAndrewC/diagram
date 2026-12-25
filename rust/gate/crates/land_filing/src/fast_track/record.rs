// A tick waits until `develop` would hold its task's record row and open plan section as `staging` has them. The plan gate judges a
// ticked task by its row of the feature's `plan-review.json` and by that section, so a tick laid beside a missing row or an outdated
// section makes the next snapshot red.
//
// The row can be missing because the filing it came in was held off `develop` for what it carries beside it, while the tick was filed
// alone. The section can be outdated because a hand-in ticks on `staging` alone: the next filing's rollover archives the ticked box, so
// that filing's change carries the tick, but not what the hand-in did to the section, which the filing's base holds already.
//
// The filing then waits for the promotion that brings both. The row is not laid alone, since the filing it came in was held off
// `develop` for a reason.

use std::path::Path;

use l7r_base::plan_text::{blocks, leading_tasks};
use l7r_records::features::tasks::{all_text_at, ticked_ids};
use serde_json::Value;

use super::super::carry::pick::open_plan_at;
use super::super::taken_ids::{features, number};
use super::super::unfinished::git;

// The feature `dir`'s record as `at` holds it, Null where it holds none.
fn record(tree: &Path, at: &str, dir: &str) -> Result<Value, String> {
    // where `at` holds the feature, in either layout of `specs/`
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

// Each task that `to`, a commit laid on `from`, ticks where `from` did not, with what of it waits on `held` (`staging`). That is its
// row in the record, where `held` has one and `to` does not hold the same, or its open plan section, where the two hold it differently
// or only one holds it. A task with no row on `staging` and no difference in its section waits for nothing.
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
pub fn awaited(tree: &Path, from: &str, held: &str, to: &str) -> Result<Vec<String>, String> {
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
                    "{} {id}, whose plan-review.json row staging holds and develop lacks",
                    number(&dir)
                ));
            } else if section(&staging_plan, id) != section(&laid_plan, id) {
                out.push(format!(
                    "{} {id}, whose plan section there is not staging's",
                    number(&dir)
                ));
            }
        }
    }
    Ok(out)
}
