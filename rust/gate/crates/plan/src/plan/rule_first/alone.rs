// THE PROCESS RULE OF WORK THAT HAS NO PLAN REVIEW. A task whose procedure replaces the review, one whose filing checklist stands in its
// place, one of wording alone and a small change are read by no reviewer before they land, and each may change how our process behaves. So
// for the first and the third `make decide` prints a dispatch for the rule alone, the verdict is recorded beside the plan's, under its own map, and the hand-in and the
// tick ask for it ([`owed`]).
//
// Who owes it: work whose task names a rule, or whose answer to the first question on a process change does, and any other that lands code
// or changes what our people and agents are told to do ([`shapes_process`]), "no rule" being judged like any other answer. What is left out can
// change nothing of our process: records, measurements and prose that asks nothing.
//
// A SMALL CHANGE AND A FILING CHECKLIST WAIT FOR NO VERDICT: their six answers are asked for here, and their rule is judged once they have landed
// (`hand_fix/unanswered/small.rs`).
//
// A LATER ROUND IS NO NEW REVIEW ([`Alone::later`]). WHY: each round was given to a reviewer who was not told of the verdict before and searched
// anew, so it blocked on attempts that the first could have named: 5 of the 6 second or later blocks of 7 tasks (2026-12-26, their transcripts).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::review_record::{self, ALONE, ARBITER, RULES};
use serde_json::{json, Value};

use super::super::lint::task_line::line_of;
use super::super::questions::six_answered;
use super::super::record::{
    derive_verdict, feature_name, house_style, starting_record, store, Stop, REVIEWER,
};
use super::super::rule::{self, Said};
use super::super::sections::{digest, re, strip_archive};
use super::super::status::text_of;
use super::super::{bundle, checklist, procedure, today};
use super::{findings, marked, rounds, split, FOUND};

pub(in crate::plan) mod named;

// What is judged of a task, by its `line` and its `section`: the rule it names and its answers, in one digest. What another task's work leaves
// behind the answers is none of them: the blank line a newer task's section brings, and the line of an archived one (`strip_archive`). They end
// in one blank line always, not in none, so that a verdict given with a section behind it, as most are, still stands.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review
pub(super) fn answers_sha(line: &str, section: &str) -> String {
    let field = rule::of_line(line).unwrap_or_default();
    let answers = split(&strip_archive(section)).1;
    let end = if answers.is_empty() { "" } else { "\n\n" };
    digest(format!("{field}\n{}{end}", answers.trim_end()).as_bytes())
}

// What can change nothing of our process: the specs, the run records (`dev/` too), test fixtures, the maps and their pop-ups, the research pages and the log of sources tried, the logs, and under
// `docs/process/` what is kept of the past: audits, notes, ledgers, and a decision's reasons, history, measurements, assessments and list of citations. Whatever else a decision's
// directory holds is judged: its card, its reviewer's criterion, its own checklist, and the `ident.json` that hands the criterion on.
static RECORD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:specs/|dev/|tests/(?:.+/)?fixtures/|pool/.+/|research/(?:[^/]+/|source-attempts\.jsonl$)|map-data/interactive/assets/|\.tooling/logs/|docs/(?:records|generated)/|docs/process/(?:audits/|reviewer-notes[./]|coverage|claims-|conversion-figures\.md$|[A-Z][A-Z0-9_]*/(?:(?:why|history)\.md$|measurements\.jsonl$|refs\.json$|(?:history|measurements|assessments)/)))",
    )
});

// Can a change to `path` change our process? Code can, and any page that is no record, since somebody is told to follow it: a page of a kind
// not foreseen here is judged and not passed over.
#[must_use]
pub fn shapes_process(path: &str) -> bool {
    checklist::lands_code(path) || !RECORD.is_match(path).unwrap_or(false)
}

// Is `line`'s work, with `section` and the files `changed`, a change of our process, as far as its own words and files show?
pub(in crate::plan) fn changes_process(line: &str, section: &str, changed: &[String]) -> bool {
    let named = matches!(
        rule::of_line(line).map(rule::read),
        Some(Ok(Said::Rules(_)))
    );
    named || !marked(&split(section).1).is_empty() || changed.iter().any(|p| shapes_process(p))
}

// Why `task`, a small change or one with a filing checklist, may not go on: nobody reads it before it lands, so what its later judge reads is asked for now.
fn unanswered(task: &str, line: &str, section: &str) -> Option<String> {
    let said = rule::of_line(line).and_then(|given| rule::read(given).ok());
    let whole = matches!(said, Some(Said::None(_)))
        || matches!(said, Some(Said::Rules(_))) && six_answered(section).is_some();
    (!whole).then(|| format!("{task} changes our process, and its field `rule` or its questions on a process change are not answered: make decide says which, answer them"))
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
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
    if checklist::judged_landed(section) {
        return unanswered(task, line, section);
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

// What the dispatch on a rule alone says beside a plan review's.
pub(in crate::plan) struct Alone {
    // the order given, and how the verdict is recorded
    pub how: String,
    // the verdict before, with what it judged; empty on a first round
    pub before: String,
    // is this round a look at the answers to that verdict?
    pub later: bool,
}

// The last verdict on the rule of `task` that `record` holds, whatever answers it judged.
fn last<'r>(record: &'r Value, task: &str) -> Option<&'r Value> {
    record.get(RULES)?.get(task)
}

// Does a verdict on the rule that `line` now names look at the answers to `last` alone? Not where a rule is named that `last` never met: its
// history was not searched.
fn later(last: &Value, line: &str) -> bool {
    let known = last.to_string();
    let named = match rule::of_line(line).map(rule::read) {
        Some(Ok(Said::Rules(all))) => all,
        _ => Vec::new(),
    };
    !last[FOUND].is_null() && named.iter().all(|n| known.contains(&n.cited()))
}

// `last` as the next reviewer reads it: each decision, then the field and the section it judged.
fn told(last: &Value) -> String {
    let decisions: String = last["decisions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| {
            let of = |key: &str| text_of(d, key).unwrap_or("-");
            format!(
                "- {} ({}, {}): {} {}\n",
                of("id"),
                of("class"),
                of("ruling"),
                of("summary"),
                of("why")
            )
        })
        .collect();
    let of = |key: &str| text_of(last, key).unwrap_or("(not kept)");
    format!(
        "The verdict: {}.\n\n{}{decisions}\nThe `rule` field it judged: {}\n\nThe section it judged:\n\n{}\n",
        of("verdict"),
        named::told(last),
        of("rule"),
        of("section")
    )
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
    let record = review_record::value(spec_dir).unwrap_or_default();
    let last = last(&record, task);
    let later = last.is_some_and(|l| later(l, line));
    let search = if later {
        String::new()
    } else {
        format!(", \"{FOUND}\": [...]")
    };
    let how = format!("THIS TASK OWES NO PLAN REVIEW. Of all the above, judge its process rule and nothing else: no aim, no other decision, no question list.\nRecord it: the JSON is `{{\"answers_sha256\": \"{}\", \"decisions\": [...]{search}}}`, written under /tmp, then `make -C {} plan-verdict F={} TASK={task} RULE=1 FILE=<it> AS={REVIEWER}`.", answers_sha(line, section), bundle::tree_of(spec_dir), feature.split('-').next().unwrap_or_default());
    let alone = Alone {
        how,
        before: last.map(told).unwrap_or_default(),
        later,
    };
    bundle::prompt_of(spec_dir, out_root, task, Some(&alone))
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
    if let Some(why) = named::fault(review) {
        return Err(Stop::Refused(why));
    }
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
    let (was, mut out) = starting_record(spec_dir);
    // a later round searches nothing again: the search of the one before stands
    let mut review = review.clone();
    if let Some(last) = last(&was, task).filter(|l| review[FOUND].is_null() && later(l, &line)) {
        review[FOUND] = last[FOUND].clone();
    }
    let field = rule::of_line(&line).unwrap_or_default().to_owned();
    let found = findings(&root, "HEAD", &review, &[(task.to_owned(), line)])?;
    let row = json!({"answers_sha256": sha, "reviewed": today(), "declared": declared, FOUND: found, "decisions": decisions, "verdict": verdict, "rule": field, "section": section});
    out[RULES][task] = row.clone();
    let mut kept = row.clone();
    kept[ALONE] = json!(true);
    rounds::keep(&mut out, spec_dir, &kept, (declared, &today()));
    store(spec_dir, &was, &out)?;
    Ok(row)
}

// The round arbiter's accept as the verdict on the process rule of each of `tasks` that was judged alone, recorded in `out` CLEAR for the
// answers as they stand: the verdict that [`owed`] reads. The one before is kept beside it, and its search with it, since a later round
// searches nothing. Which tasks those are; one never judged alone, or CLEAR on these answers already, is none.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
pub(in crate::plan) fn accept(
    out: &mut Value,
    spec_dir: &Path,
    tasks: &[String],
    trigger: &str,
    day: &str,
) -> Vec<String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let plan = super::super::once::text(&spec_dir.join("plan.md"));
    let sections = super::super::sections::task_sections(&plan);
    let mut done = Vec::new();
    for task in tasks {
        let Some(was) = last(out, task).cloned() else {
            continue;
        };
        let line = line_of(&boxes, task).unwrap_or_default();
        let section = sections.get(task).map_or("", String::as_str);
        let sha = answers_sha(line, section);
        if text_of(&was, "answers_sha256") == Some(&sha) && was["verdict"] == "CLEAR" {
            continue;
        }
        let summary = format!("the round arbiter accepted {task}'s process rule as it stands");
        out[RULES][task] = json!({"answers_sha256": sha, "reviewed": day, "declared": ARBITER, FOUND: was[FOUND], "decisions": [{"id": trigger, "class": "within", "summary": summary}], "verdict": "CLEAR", "rule": rule::of_line(line).unwrap_or_default(), "section": section, "accepted_over": was});
        done.push(task.clone());
    }
    done
}

#[cfg(test)]
mod tests;
