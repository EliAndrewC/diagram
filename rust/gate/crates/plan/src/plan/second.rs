// A TASK'S SECTION READ TWICE. Its plan review runs on Sonnet (`plan-review`), moved there ahead of its trial. One task in ten, by its number,
// is read by the same agent on Opus too, blind to the first verdict, until [`READS`] are kept, so that what Sonnet lets by can be counted.
//
// A block by either holds the work, since a fault that Opus found would else be built. The round after it is the first read's alone, told of
// what Opus blocked on.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial

use std::borrow::Cow;
use std::path::Path;

use karo_records::features::review_record::{self, PLAN_REVIEW, PLAN_SECONDS};
use serde_json::{json, Value};

use super::history::History;
use super::record::{derive_verdict, house_style, starting_record, store, Stop};
use super::rule_first::alone::drawn;
use super::sections::digest;
use super::status::{task_current, text_of};
use super::{bundle, once, today};

// One task in this many, and how many second reads are kept in all: one in ten of the first 100 reviews, the GM's order, 2026-12-28.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial
const EVERY: u32 = 10;
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial
const READS: usize = 10;

// The task that a section's one verdict is recorded under: the first that its heading lists, else `task`.
fn lead_of(section: &str, task: &str) -> String {
    let title = section.lines().next().unwrap_or_default();
    let all = karo_os::plan_text::leading_tasks(title.trim_start_matches('#').trim());
    all.first().map_or(task, |t| *t).to_owned()
}

// Is `task`'s section still to be read by Opus?
fn unread(spec_dir: &Path, record: &Value, task: &str) -> bool {
    drawn(spec_dir, record, task, (PLAN_SECONDS, EVERY, READS))
}

// Why a task whose `section` has its plan review may not go on: Opus has not read it and is to, or blocked this very text, whatever the
// first read said. A verdict that `plan-review` did not give (the round arbiter's, one from before the move) asks for no second.
#[must_use]
pub fn owed(spec_dir: &Path, task: &str, section: Option<&str>) -> Option<String> {
    let task = lead_of(section?, task);
    let record = review_record::value(spec_dir)?;
    if record["tasks"][&task]["declared"] != PLAN_REVIEW {
        return None;
    }
    let second = &record[PLAN_SECONDS][&task];
    let why = if unread(spec_dir, &record, &task) {
        "is not read by Opus yet, as one in ten is: make decide prints the dispatch".to_owned()
    } else if blocks(spec_dir, second, &task) {
        let ids: Vec<&str> = second["decisions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["ruling"] == "NOT LEGITIMATE")
            .filter_map(|d| text_of(d, "id"))
            .collect();
        format!("was judged BLOCKED by Opus, the second read of it ({}): mend the section, then make decide for its next round", ids.join("; "))
    } else {
        return None;
    };
    Some(format!("{task}'s plan section {why}"))
}

// Does `second` block the section of `task` as it stands? By the rule that keeps a CLEAR verdict across a typo, so that a typo ends no block.
fn blocks(spec_dir: &Path, second: &Value, task: &str) -> bool {
    if second["verdict"] != "BLOCKED" {
        return false;
    }
    let mut as_clear = second.clone();
    as_clear["verdict"] = json!("CLEAR");
    let plan = spec_dir.join("plan.md");
    let history = History::new(&plan, "HEAD");
    let alone = json!({"tasks": {task: as_clear}});
    task_current(&alone, &once::text(&plan), task, Some(&history))
}

// `make decide`'s dispatches on the section of `task`, each under the line that names its agent: the first read's unless its verdict
// `stands`, and the second's where it is owed. `note` ends each.
pub(super) fn prompts(
    spec_dir: &Path,
    out_root: &Path,
    task: &str,
    (stands, note): (bool, &str),
) -> Result<String, String> {
    let record = review_record::value(spec_dir).unwrap_or_default();
    let mut out = Vec::new();
    if !stands {
        let asked = bundle::task_prompt(spec_dir, out_root, task, false)?;
        out.push(format!("AGENT: {PLAN_REVIEW}\n{asked}{note}"));
    }
    if unread(spec_dir, &record, task) {
        let asked = bundle::task_prompt(spec_dir, out_root, task, true)?;
        out.push(format!("AGENT: {PLAN_REVIEW} MODEL: opus\n{asked}{note}"));
    }
    Ok(out.join("\n"))
}

// What Opus blocked on in `task`'s section, where it read the very text that the first read judged last: findings that no round has answered.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round
pub(super) fn beside(record: &Value, task: &str) -> Vec<Value> {
    let second = &record[PLAN_SECONDS][task];
    let same = second["section_sha256"] == record["tasks"][task]["section_sha256"];
    if !same || second["verdict"] != "BLOCKED" {
        return Vec::new();
    }
    let all = second["decisions"].as_array().into_iter().flatten();
    all.filter(|d| d["ruling"] == "NOT LEGITIMATE")
        .cloned()
        .collect()
}

// `review`, the record, with Opus's block of `task`'s section among the rounds before.
pub(super) fn told<'r>(review: &'r Value, task: &str) -> Cow<'r, Value> {
    let second = &review[PLAN_SECONDS][task];
    if second["verdict"] != "BLOCKED" {
        return Cow::Borrowed(review);
    }
    let mut out = review.clone();
    let mut row = second.clone();
    row["tasks"] = json!([task]);
    if out["block_reviews"].is_null() {
        out["block_reviews"] = json!([]);
    }
    if let Some(rows) = out["block_reviews"].as_array_mut() {
        rows.push(row);
    }
    Cow::Owned(out)
}

// Opus's verdict on the section of `task`, kept beside the first read's and counted as no round.
pub(super) fn record(
    spec_dir: &Path,
    task: &str,
    review: &Value,
    declared: &str,
) -> Result<Value, Stop> {
    if declared != PLAN_REVIEW {
        return Err(Stop::Declined(format!("declined: only the `{PLAN_REVIEW}` subagent records a second read of a section (AS={PLAN_REVIEW})")));
    }
    let section = once::sections(spec_dir)
        .get(task)
        .cloned()
        .unwrap_or_default();
    let sha = digest(section.as_bytes());
    if text_of(review, "section_sha256") != Some(&sha) {
        return Err(Stop::Refused(format!("section_sha256 does not match {task}'s section - it changed while it was being reviewed, or this is not the tree it was reviewed in")));
    }
    let decisions = house_style(review.get("decisions"))
        .ok_or_else(|| Stop::Refused("decisions must be a list".to_owned()))?;
    let verdict = derive_verdict(&decisions)?;
    let (was, mut out) = starting_record(spec_dir);
    let row = json!({"section_sha256": sha, "reviewed": today(), "declared": declared, "decisions": decisions, "verdict": verdict});
    out[PLAN_SECONDS][task] = row.clone();
    store(spec_dir, &was, &out)?;
    Ok(row)
}

#[cfg(test)]
mod tests;
