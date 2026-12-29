// THE PROCESS RULE, JUDGED BY AN AGENT OF ITS OWN: `rule-check`, on Sonnet. The plan's reviewer is handed none of it. Every task whose rule is
// judged owes that verdict before its hand-in ([`owed`]), beside its plan review where it has one.
//
// ONE IN FIVE IS READ TWICE, by the task's number, until [`PAIRS`] are kept: the same agent on Opus, on the same answers ([`second_owed`]).
// Where either blocks, both are what the next round answers ([`standing`]), and that round is the first agent's alone.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart
//
// ONE CHANGE IN FIVE IS JUDGED, by its task's number ([`in_lot`]): the setting `rule-judged-one-in`, 1 for every one. The others owe their
// answers and no verdict. WHY: the rule's part of a review alone found a serious fault in some 2% of its rounds, under the GM's bar of 5%.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged
//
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
use karo_lane_facts::knobs;
use karo_records::features::review_record::{
    self, ALONE, ARBITER, MOVED_FROM, RULES, RULE_CHECK, RULE_ROUNDS, SECONDS,
};
use serde_json::{json, Value};

use super::super::lint::task_line::line_of;
use super::super::questions::six_answered;
use super::super::record::{
    derive_verdict, feature_name, house_style, starting_record, store, Stop, REVIEWER,
};
use super::super::rule::{self, Said};
use super::super::sections::{digest, re, strip_archive};
use super::super::status::text_of;
use super::super::{bundle, checklist, inside, procedure, today};
use super::{findings, marked, rounds, split, FOUND};

pub(in crate::plan) mod mended;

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
    // the project's log of its attempts is a record wherever its names place it
    let record = checklist::attempts_log(path) || RECORD.is_match(path).unwrap_or(false);
    checklist::lands_code(path) || !record
}

// Is `line`'s work, with `section` and the files `changed`, a change of our process, as far as its own words and files show?
fn changes_process(line: &str, section: &str, changed: &[String]) -> bool {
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

// The section of the task that `task` was built inside, by its own line there: its answers stand in it, and its own section is a stub. One handed
// in with another by `ALSO=` alone has a section of its own, and is judged by that.
fn host_of(spec_dir: &Path, task: &str) -> Option<inside::Host> {
    inside::built_inside(spec_dir, task).filter(|h| h.what != inside::ALSO)
}

// The text that holds the answers of `task` on its process rule: its host's section where it was built inside one, else its own.
pub(in crate::plan) fn answered_in(spec_dir: &Path, task: &str) -> String {
    let own = || super::super::once::sections(spec_dir).get(task).cloned();
    let host = host_of(spec_dir, task).map(|h| h.section);
    host.or_else(own).unwrap_or_default()
}

// The digest that a verdict on the process rule of `task` holds where it judged the task's own answers as they stand in `spec_dir`; none for a
// task that is not there, or was built inside another.
#[must_use]
pub fn answers_now(spec_dir: &Path, task: &str) -> Option<String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task)?;
    let own = host_of(spec_dir, task).is_none();
    own.then(|| answers_sha(line, &answered_in(spec_dir, task)))
}

// Why `task` of `spec_dir` has its process rule still to be judged, by its `section` and the files its work `changed`: None where it changes
// nothing of our process, and where the verdict stands for these answers. A task built inside another is asked by its host's section, whose
// `make decide` prints its dispatch, and of nothing where that host waits for no verdict itself.
#[must_use]
pub fn owed(
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: &[String],
) -> Option<String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| super::judged(l))?;
    let root = karo_records::features::lookup::place_of(spec_dir).0;
    if !knobs::review_tier_at(&root).at_builder() {
        return None;
    }
    let host = host_of(spec_dir, task);
    let unasked = |h: &inside::Host| {
        checklist::judged_landed(&h.section) || procedure::replaces_review(spec_dir, &h.task)
    };
    if host.as_ref().is_some_and(unasked) {
        return None;
    }
    let decided = host.as_ref().map_or(task, |h| h.task.as_str());
    let own = section.unwrap_or_default();
    let section = host.as_ref().map_or(own, |h| h.section.as_str());
    let unread = checklist::unreviewed(section) || procedure::replaces_review(spec_dir, task);
    if unread && !changes_process(line, section, changed) {
        return None;
    }
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
    if checklist::judged_landed(section) {
        return unanswered(task, line, section);
    }
    let record = review_record::value(spec_dir).unwrap_or_default();
    // one judged already, under the name of old or before the setting moved, still answers its verdict
    if standing(&record, task).is_none() && !in_lot(&root, drawn_by(&record, task)) {
        return unanswered(task, line, section);
    }
    let sha = answers_sha(line, section);
    let row = standing(&record, task).filter(|r| text_of(r, "answers_sha256") == Some(&sha));
    let verdict = row
        .as_ref()
        .and_then(|r| text_of(r, "verdict"))
        .unwrap_or_default();
    let ruled = row.as_ref().is_some_and(|r| r["declared"] == ARBITER);
    let second = !ruled && second_owed(spec_dir, &record, task);
    if verdict == "CLEAR" && !second || verdict.is_empty() && cleared_in_plan(&record, task, &sha) {
        return None;
    }
    let stands = if verdict == "CLEAR" {
        "is not read by Opus yet, as one change in five is"
    } else if verdict.is_empty() {
        "is not judged yet"
    } else {
        "was judged BLOCKED"
    };
    let feature = feature_name(spec_dir);
    let number = feature.split('-').next().unwrap_or_default();
    Some(format!("{task} changes our process, so its process rule is judged by `{RULE_CHECK}`, apart from any plan review, and it {stands}: mend what the verdict names in its answers, if any, then make decide F={number} T={decided}, and dispatch what it prints"))
}

// One process change in how many has its rule judged, for the repository of `root`: 1, every one, where the setting does not read.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged
pub(in crate::plan) fn one_in(root: &Path) -> u32 {
    let set = knobs::common_of(root).map_or(1, |c| knobs::count(&c, knobs::RULE_JUDGED_ONE_IN, 1));
    u32::try_from(set.max(1)).unwrap_or(1)
}

// Does `every` divide the number in the task's name `name`? One with no number is drawn by none.
fn divides(name: &str, every: u32) -> bool {
    let number: String = name.chars().filter(char::is_ascii_digit).collect();
    number.parse::<u32>().is_ok_and(|n| n % every == 0)
}

// Is the rule of the task first judged as `name` one of those judged?
fn in_lot(root: &Path, name: &str) -> bool {
    let every = one_in(root);
    every == 1 || divides(name, every)
}

// One task in this many has its rule read twice, by its number.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart
const EVERY: u32 = 5;
// How many tasks are read twice before it ends: the GM's order, 2026-12-28 (S2592).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart
const PAIRS: usize = 100;

// The second verdicts, those of `map`, kept in every feature's record beside that of `spec_dir`.
fn pairs(spec_dir: &Path, map: &str) -> usize {
    let here = review_record::path(spec_dir);
    let all = here.parent().and_then(|d| std::fs::read_dir(d).ok());
    let texts = all.into_iter().flatten().flatten().filter_map(|f| {
        let json = f.path().extension().is_some_and(|e| e == "json");
        // the records are large, and most hold none
        let text = json.then(|| std::fs::read_to_string(f.path()).ok())??;
        text.contains(map).then_some(text)
    });
    let kept = |t: String| {
        serde_json::from_str::<Value>(&t).ok()?[map]
            .as_object()
            .map(|o| o.len())
    };
    texts.filter_map(kept).sum()
}

// The name by whose number `task` is drawn for a second read: the first it had, where it was judged before it was moved, so that a move draws no
// task anew.
fn drawn_by<'v>(record: &'v Value, task: &'v str) -> &'v str {
    let mut rows = record[RULE_ROUNDS].as_array().into_iter().flatten();
    let first = rows.find_map(|r| r[MOVED_FROM][0].as_str().filter(|_| r["task"] == task));
    // one whose plan alone was reviewed has the name in that review
    let first = first.or_else(|| record["tasks"][task][MOVED_FROM]["task"].as_str());
    first.and_then(|f| f.split(' ').next_back()).unwrap_or(task)
}

// Is the rule of `task` still to be read a second time, on Opus? Once a task, whatever its answers become.
fn second_owed(spec_dir: &Path, record: &Value, task: &str) -> bool {
    drawn(spec_dir, record, task, (SECONDS, EVERY, PAIRS))
}

// Is `task` one of the `every` by its number, with no second verdict in `map`, which holds fewer than `most` yet?
pub(in crate::plan) fn drawn(
    spec_dir: &Path,
    record: &Value,
    task: &str,
    (map, every, most): (&str, u32, usize),
) -> bool {
    divides(drawn_by(record, task), every)
        && record[map][task].is_null()
        && pairs(spec_dir, map) < most
}

// Was the rule of `task` cleared on the answers `sha` by a plan review, as each was before it had an agent of its own?
fn cleared_in_plan(record: &Value, task: &str, sha: &str) -> bool {
    let rows = record[RULE_ROUNDS].as_array().into_iter().flatten();
    let mut own = rows.filter(|r| r["task"] == task && r["answers_sha256"] == sha);
    let last = own.next_back();
    last.is_some_and(|r| r[ALONE] != true && r["blocked"].as_array().is_some_and(Vec::is_empty))
}

// The verdict on the rule of `task` that `record` holds, whatever answers it judged: the first read's, with what the second blocked on the
// same answers put to it. One that the round arbiter wrote ends both. Where `make decide` cleared the first, what that one refused is mended,
// and a second read's block of the mended answers stands alone.
pub(super) fn standing(record: &Value, task: &str) -> Option<Value> {
    let mut row = record.get(RULES)?.get(task)?.clone();
    let second = &record[SECONDS][task];
    let same = second["answers_sha256"] == row["answers_sha256"];
    let settled = row["declared"] == review_record::SETTLER;
    if same && (settled || row["declared"] == RULE_CHECK) && second["verdict"] == "BLOCKED" {
        if settled {
            if let Some(all) = row["decisions"].as_array_mut() {
                all.retain(|d| d["ruling"] != "NOT LEGITIMATE");
            }
            row["declared"] = json!(RULE_CHECK);
        }
        let more = second["decisions"].as_array().into_iter().flatten();
        let more = more.filter(|d| d["ruling"] == "NOT LEGITIMATE").cloned();
        if let Some(all) = row["decisions"].as_array_mut() {
            all.extend(more);
        }
        row["verdict"] = json!("BLOCKED");
    }
    Some(row)
}

// What the dispatch on a rule alone says beside a plan review's.
pub(in crate::plan) struct Alone {
    // the order given, and how the verdict is recorded
    pub how: String,
    // the verdict before, with what it judged; empty on a first round
    pub before: String,
    // is this round a look at the answers to that verdict?
    pub later: bool,
    // which read it is, by which its bundle is told from the plan review's and from the other read's
    pub apart: &'static str,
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
                "- {} ({}, {}): {} {}{}\n",
                of("id"),
                of("class"),
                of("ruling"),
                of("summary"),
                of("why"),
                mended::harm(d).map_or_else(String::new, |h| format!(" HARM: {h}"))
            )
        })
        .collect();
    let of = |key: &str| text_of(last, key).unwrap_or("(not kept)");
    format!(
        "The verdict: {}.\n\n{}{decisions}\nThe `rule` field it judged: {}\n\nThe section it judged:\n\n{}\n",
        of("verdict"),
        mended::told(last),
        of("rule"),
        of("section")
    )
}

// `make decide`'s dispatches on the process rule of `task`, each under a line that names its agent: the first read's where it is owed, and the
// second's, which is a first round always.
pub(in crate::plan) fn prompt(
    spec_dir: &Path,
    out_root: &Path,
    task: &str,
    section: &str,
) -> Result<String, String> {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let record = review_record::value(spec_dir).unwrap_or_default();
    let last = standing(&record, task);
    let sha = answers_sha(line, section);
    let read = |l: &Value| text_of(l, "answers_sha256") == Some(&sha) && l["verdict"] == "CLEAR";
    let mut out = String::new();
    if !last.as_ref().is_some_and(read) {
        let asked = dispatch(
            spec_dir,
            out_root,
            (task, line, section),
            last.as_ref(),
            Read::First,
        )?;
        out += &format!("AGENT: {RULE_CHECK}\n{asked}\n");
    }
    if second_owed(spec_dir, &record, task) {
        let asked = dispatch(
            spec_dir,
            out_root,
            (task, line, section),
            None,
            Read::Second,
        )?;
        out += &format!("AGENT: {RULE_CHECK} MODEL: opus\n{asked}\n");
    }
    Ok(out.trim_end().to_owned())
}

// The field by which a second read's verdict says that it is one.
const READ: &str = "read";

// Which read of a rule: the agent's own, or the one that a change in five gets on Opus beside it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::plan) enum Read {
    First,
    Second,
}

// One dispatch on the process rule of `task`, whose verdict before is `last`.
fn dispatch(
    spec_dir: &Path,
    out_root: &Path,
    (task, line, section): (&str, &str, &str),
    last: Option<&Value>,
    read: Read,
) -> Result<String, String> {
    let feature = feature_name(spec_dir);
    let later = last.is_some_and(|l| later(l, line));
    let (which, apart, mark) = if read == Read::First {
        (1, "rule", String::new())
    } else {
        (2, "second", format!("\"{READ}\": 2, "))
    };
    let search = if later {
        String::new()
    } else {
        format!(", \"{FOUND}\": [...]")
    };
    let how = format!("ITS PROCESS RULE ALONE. Of all the above, judge its process rule and nothing else: no aim, no other decision, no question list.\nRecord it: the JSON is `{{\"answers_sha256\": \"{}\", {mark}\"decisions\": [...]{search}}}`, written under /tmp, then `make -C {} plan-verdict F={} TASK={task} RULE={which} FILE=<it> AS={RULE_CHECK}`.", answers_sha(line, section), bundle::tree_of(spec_dir), feature.split('-').next().unwrap_or_default());
    let alone = Alone {
        how,
        before: last.map(told).unwrap_or_default(),
        later,
        apart,
    };
    bundle::prompt_of(spec_dir, out_root, task, (Some(&alone), false))
}

// A judgment's decisions and the verdict they derive; one with none has judged nothing.
pub(in crate::plan) fn ruled(
    review: &Value,
    declared: &str,
) -> Result<(Value, &'static str), Stop> {
    if ![RULE_CHECK, REVIEWER].contains(&declared) {
        return Err(Stop::Declined(format!("declined: only the `{RULE_CHECK}` subagent records a verdict on a process rule (AS={RULE_CHECK})")));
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
    read: Read,
) -> Result<Value, Stop> {
    let (decisions, verdict) = ruled(review, declared)?;
    // taken for the first read's, it would replace that verdict, and the second be asked for again
    if read == Read::First && review[READ] == 2 {
        return Err(Stop::Refused(
            "this is the second read's verdict: record it with RULE=2".to_owned(),
        ));
    }
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default().to_owned();
    let section = answered_in(spec_dir, task);
    let sha = answers_sha(&line, &section);
    if text_of(review, "answers_sha256") != Some(&sha) {
        return Err(Stop::Refused(format!("answers_sha256 does not match {task}'s rule and answers - they changed while they were judged, or this is not the tree they were judged in")));
    }
    let root = karo_records::features::lookup::place_of(spec_dir).0;
    let (was, mut out) = starting_record(spec_dir);
    // a later round searches nothing again: the search of the one before stands
    let mut review = review.clone();
    let last = standing(&was, task).filter(|_| read == Read::First);
    if let Some(last) = last.filter(|l| review[FOUND].is_null() && later(l, &line)) {
        review[FOUND] = last[FOUND].clone();
    }
    let field = rule::of_line(&line).unwrap_or_default().to_owned();
    let found = findings(&root, "HEAD", &review, &[(task.to_owned(), line)])?;
    let row = json!({"answers_sha256": sha, "reviewed": today(), "declared": declared, FOUND: found, "decisions": decisions, "verdict": verdict, "rule": field, "section": section});
    if read == Read::Second {
        out[SECONDS][task] = row.clone();
        store(spec_dir, &was, &out)?;
        return Ok(row);
    }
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
    let mut done = Vec::new();
    for task in tasks {
        let Some(was) = standing(out, task) else {
            continue;
        };
        let line = line_of(&boxes, task).unwrap_or_default();
        let section = answered_in(spec_dir, task);
        let sha = answers_sha(line, &section);
        if text_of(&was, "answers_sha256") == Some(&sha) && was["verdict"] == "CLEAR" {
            continue;
        }
        let summary = format!("the round arbiter accepted {task}'s process rule as it stands");
        out[RULES][task] = json!({"answers_sha256": sha, "reviewed": day, "declared": ARBITER, FOUND: was[FOUND], "decisions": [{"id": trigger, "class": "within", "summary": summary}], "verdict": "CLEAR", "rule": rule::of_line(line).unwrap_or_default(), "section": section, "accepted_over": was});
        done.push(task.clone());
    }
    done
}

// Is a CLEAR verdict recorded on the process rule of `task`?
pub(in crate::plan) fn cleared(record: &Value, task: &str) -> bool {
    standing(record, task).is_some_and(|was| was["verdict"] == "CLEAR")
}

// Is that verdict of `task`'s answers as `section` has them?
pub(in crate::plan) fn holds(record: &Value, spec_dir: &Path, task: &str, section: &str) -> bool {
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let sha = answers_sha(line_of(&boxes, task).unwrap_or_default(), section);
    standing(record, task).is_some_and(|was| text_of(&was, "answers_sha256") == Some(&sha))
}

#[cfg(test)]
mod tests;
