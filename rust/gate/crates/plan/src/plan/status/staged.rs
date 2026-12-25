// STAGING'S VERDICTS READ AS THE TREE'S OWN: `make plan-delta` in a builder's tree takes, from the feature's review record on staging, each
// block's and each task section's verdict whose digest matches the plan's text here, where the tree's own record holds none at that digest.
// WHY: a builder's tree starts at develop, and a sibling task's review lands on staging first, so a tree that read its own record alone
// would send its reviewer the sibling's blocks and the plan's shared decisions, and could be BLOCKED on them. A matching digest is the same
// text another review ruled on; only plan-delta reads it, and nothing is written to the tree's record.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::super::sections::{block_digest, blocks, digest, task_sections};
use super::{text_of, RECORD};

// Where a builder's hand-in lands (`hand-in-base` staged): the branch a sibling task's review reaches first.
const STAGING: &str = "refs/heads/staging";

// `review` (the tree's record, as JSON) with staging's matching verdicts read in ([`overlay`]); as it was where staging holds no
// record of the feature or it is no JSON.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.staged_verdicts_read
pub(super) fn with_staged(spec_dir: &Path, review: &str, plan: &[u8]) -> String {
    let (Ok(mut own), Some(staged)) = (
        serde_json::from_str::<Value>(review),
        staged_record(spec_dir),
    ) else {
        return review.to_owned();
    };
    overlay(&mut own, &staged, &String::from_utf8_lossy(plan));
    own.to_string()
}

// The feature's record as staging holds it, read from `spec_dir`'s repository.
fn staged_record(spec_dir: &Path) -> Option<Value> {
    let mut asked = Command::new("git");
    asked
        .arg("-C")
        .arg(spec_dir)
        .args(["show", &format!("{STAGING}:./{RECORD}")]);
    let done = l7r_base::spawn::output(&mut asked)
        .ok()
        .filter(|d| d.status.success())?;
    serde_json::from_slice(&done.stdout).ok()
}

// Into `own`, each of `staged`'s `blocks` entries whose `sha256` is that block's digest in `plan`, and each of its `tasks` entries
// whose `section_sha256` is that section's: where `own` holds no entry at that digest, its own verdict there standing.
pub(super) fn overlay(own: &mut Value, staged: &Value, plan: &str) {
    for (key, body, _) in blocks(plan) {
        take(own, staged, "blocks", &key, "sha256", &block_digest(&body));
    }
    for (task, section) in task_sections(plan) {
        let at = digest(section.as_bytes());
        take(own, staged, "tasks", &task, "section_sha256", &at);
    }
}

// `staged[part][key]` into `own[part][key]` where its `field` is `at` and `own`'s is not.
fn take(own: &mut Value, staged: &Value, part: &str, key: &str, field: &str, at: &str) {
    let Some(theirs) = staged.get(part).and_then(|p| p.get(key)) else {
        return;
    };
    let mine = own.get(part).and_then(|p| p.get(key));
    if text_of(theirs, field) != Some(at) || mine.is_some_and(|m| text_of(m, field) == Some(at)) {
        return;
    }
    if !own.get(part).is_some_and(Value::is_object) {
        own[part] = Value::Object(serde_json::Map::new());
    }
    own[part][key] = theirs.clone();
}
