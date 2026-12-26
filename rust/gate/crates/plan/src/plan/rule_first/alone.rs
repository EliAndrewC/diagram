// THE PROCESS RULE OF WORK THAT HAS NO PLAN REVIEW. A task whose procedure replaces the review, one whose filing checklist stands in its
// place, one of wording alone and a small change are read by no reviewer before they land, and each may change how our process behaves. So
// `make decide` prints a dispatch for the rule alone, the verdict is recorded beside the plan's, under its own map, and the hand-in and the
// tick ask for it ([`owed`]).
//
// Who owes it: work whose task names a rule, or whose answer to the first question on a process change does, and any other that lands code
// or changes what our people and agents are told to do ([`shapes_process`]), "no rule" being judged like any other answer. What is left out can
// change nothing of our process: records, measurements and prose that asks nothing.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::review_record::{self, RULES};
use serde_json::{json, Value};

use super::super::lint::task_line::line_of;
use super::super::record::{
    derive_verdict, feature_name, house_style, starting_record, store, Stop, REVIEWER,
};
use super::super::rule::{self, Said};
use super::super::sections::{digest, re};
use super::super::status::text_of;
use super::super::{bundle, checklist, procedure, today};
use super::{findings, marked, rounds, split, FOUND};

// What is judged of `task`, by its `line` and its `section`: the rule it names and its answers, in one digest.
pub(super) fn answers_sha(line: &str, section: &str) -> String {
    let field = rule::of_line(line).unwrap_or_default();
    digest(format!("{field}\n{}", split(section).1).as_bytes())
}

// What can change nothing of our process: the specs, the run records (`dev/` too), test fixtures, the maps and their pop-ups, the research pages, the logs, and under
// `docs/process/` what is kept of the past: audits, notes, ledgers, and a decision's reasons, history, measurements, assessments and list of citations. Whatever else a decision's
// directory holds is judged: its card, its reviewer's criterion, its own checklist, and the `ident.json` that hands the criterion on.
static RECORD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:specs/|dev/|tests/(?:.+/)?fixtures/|pool/.+/|research/[^/]+/|map-data/interactive/assets/|\.tooling/logs/|docs/(?:records|generated)/|docs/process/(?:audits/|reviewer-notes[./]|coverage|claims-|conversion-figures\.md$|[A-Z][A-Z0-9_]*/(?:(?:why|history)\.md$|measurements\.jsonl$|refs\.json$|(?:history|measurements|assessments)/)))",
    )
});

// Can a change to `path` change our process? Code can, and any page that is no record, since somebody is told to follow it: a page of a kind
// not foreseen here is judged and not passed over.
#[must_use]
pub fn shapes_process(path: &str) -> bool {
    checklist::lands_code(path) || !RECORD.is_match(path).unwrap_or(false)
}

// Is `line`'s work, with `section` and the files `changed`, a change of our process, as far as its own words and files show?
fn changes_process(line: &str, section: &str, changed: &[String]) -> bool {
    let named = matches!(
        rule::of_line(line).map(rule::read),
        Some(Ok(Said::Rules(_)))
    );
    named || !marked(&split(section).1).is_empty() || changed.iter().any(|p| shapes_process(p))
}

// Why `task` of `spec_dir`, which owes no plan review, has its process rule still to be judged, by its `section` and the files its work
// `changed`: None where a plan review reads it, where it changes nothing of our process, and where the verdict stands for these answers.
#[must_use]
pub fn owed(
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: &[String],
) -> Option<String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| super::judged(l))?;
    let section = section.unwrap_or_default();
    let unread = checklist::unreviewed(section) || procedure::replaces_review(spec_dir, task);
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    let tier = l7r_lane_facts::knobs::review_tier_at(&root);
    if !unread || !tier.at_builder() || !changes_process(line, section, changed) {
        return None;
    }
    let record = review_record::value(spec_dir).unwrap_or_default();
    let row = record.get(RULES).and_then(|r| r.get(task));
    let row = row.filter(|r| text_of(r, "answers_sha256") == Some(&answers_sha(line, section)));
    let verdict = row.and_then(|r| text_of(r, "verdict")).unwrap_or_default();
    if verdict == "CLEAR" {
        return None;
    }
    let stands = if verdict.is_empty() {
        "is not judged yet"
    } else {
        "was judged BLOCKED"
    };
    let feature = feature_name(spec_dir);
    let number = feature.split('-').next().unwrap_or_default();
    Some(format!("{task} changes our process and owes no plan review, so its process rule is judged alone, and it {stands}: mend what the verdict names in its answers, if any, then make decide F={number} T={task}, and dispatch what it prints"))
}

// `make decide`'s dispatch on the process rule of `task` alone.
pub(in crate::plan) fn prompt(
    spec_dir: &Path,
    out_root: &Path,
    task: &str,
    section: &str,
) -> Result<String, String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let feature = feature_name(spec_dir);
    let how = format!("THIS TASK OWES NO PLAN REVIEW. Of all the above, judge its process rule and nothing else: no aim, no other decision, no question list.\nRecord it: the JSON is `{{\"answers_sha256\": \"{}\", \"decisions\": [...], \"{FOUND}\": [...]}}`, written under /tmp, then `make -C {} plan-verdict F={} TASK={task} RULE=1 FILE=<it> AS={REVIEWER}`.", answers_sha(line, section), bundle::tree_of(spec_dir), feature.split('-').next().unwrap_or_default());
    bundle::prompt_of(spec_dir, out_root, task, Some(&how))
}

// A judgment's decisions and the verdict they derive; one with none has judged nothing.
pub(in crate::plan) fn ruled(
    review: &Value,
    declared: &str,
) -> Result<(Value, &'static str), Stop> {
    if declared != REVIEWER {
        return Err(Stop::Declined(format!("declined: only the `{REVIEWER}` subagent records a verdict on a process rule (AS={REVIEWER})")));
    }
    let decisions = house_style(review.get("decisions")).filter(|d| !d.is_empty());
    let decisions = decisions.ok_or_else(|| {
        Stop::Refused(
            "decisions must hold the ruling on the process rule, one at the least".to_owned(),
        )
    })?;
    let verdict = derive_verdict(&decisions)?;
    Ok((Value::Array(decisions), verdict))
}

// The verdict on the process rule of `task` alone, kept in the plan review's record.
pub(in crate::plan) fn record(
    spec_dir: &Path,
    task: &str,
    review: &Value,
    declared: &str,
) -> Result<Value, Stop> {
    let (decisions, verdict) = ruled(review, declared)?;
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default().to_owned();
    let plan = super::super::once::text(&spec_dir.join("plan.md"));
    let section = super::super::sections::task_sections(&plan)
        .remove(task)
        .unwrap_or_default();
    let sha = answers_sha(&line, &section);
    if text_of(review, "answers_sha256") != Some(&sha) {
        return Err(Stop::Refused(format!("answers_sha256 does not match {task}'s rule and answers - they changed while they were judged, or this is not the tree they were judged in")));
    }
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    let found = findings(&root, "HEAD", review, &[(task.to_owned(), line)])?;
    let row = json!({"answers_sha256": sha, "reviewed": today(), "declared": declared, FOUND: found, "decisions": decisions, "verdict": verdict});
    let (was, mut out) = starting_record(spec_dir);
    out[RULES][task] = row.clone();
    rounds::keep(&mut out, spec_dir, &row, (declared, &today()));
    store(spec_dir, &was, &out)?;
    Ok(row)
}

#[cfg(test)]
mod tests;
