// A TICK WAITS FOR ITS TASK'S RECORD (490 T68's repair r631): the plan gate judges a ticked task at HEAD by its row of the feature's
// `plan-review.json`, so a tick laid onto `develop` while the row stands on `staging` alone makes the next snapshot red. WHY: 490 T03's
// close-out record was filed beside `docs/process/claims-index.json` and waited; its tick, filed alone 20 s later, did not, and
// lane-598 was refused (2026-12-18). A DECISION: the tick waits for the promotion that brings the record, rather than the row laid
// alone - the filing the row came in was held off `develop` for what it carries beside it.

use std::path::Path;

use l7r_shared::speckit::tasks::{all_text_at, ticked_ids};
use serde_json::Value;

use super::super::taken_ids::features;
use super::super::unfinished::git;

// The feature `dir`'s record as `at` holds it, Null where it holds none.
fn record(tree: &Path, at: &str, dir: &str) -> Result<Value, String> {
    let (rc, text) = git(
        tree,
        &["show", &format!("{at}:specs/{dir}/plan-review.json")],
    )?;
    Ok(if rc == 0 {
        serde_json::from_str(&text).unwrap_or_default()
    } else {
        Value::Null
    })
}

// Each task `to`, a commit laid on `from`, ticks where `from` did not, whose row in the record `held` (`staging`) has and `to` has
// not as it stands there. A task with no row on `staging` waits for nothing.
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
        for id in after.difference(&before) {
            let row = &staging["tasks"][id];
            if !row.is_null() && *row != laid["tasks"][id] {
                out.push(format!("specs/{dir} {id}"));
            }
        }
    }
    Ok(out)
}
