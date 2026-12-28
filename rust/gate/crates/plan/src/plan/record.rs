// Writing a plan review's verdict. A verdict is derived from its rulings, kept per block, and declined unless the caller declares
// itself the reviewer. Nothing tells the reviewer's shell from any other, so the declaration is recorded rather than proven.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_check_rounds::checks::planhold::reviewer;
use l7r_check_rounds::checks::store::holds_path;
use l7r_check_rounds::checks::{load, state_path};
use l7r_hooks::guards::house_style_hooks::americanize_json;
use l7r_os::iso::now;
use l7r_records::features::review_record::{self, PLAN_REVIEW};
use serde_json::{json, Map, Value};

use super::approach::{checklist, owe};
use super::elsewhere::hint;
use super::history::{keep, History};
use super::rule_first;
use super::sections::{
    block_digest, blocks, digest, heading_text, leading_task, re, task_sections, TASK_ID,
};
use super::status::{
    block_status, kept_across, reviewed_blocks, text_of, unwritten, written_only, REMOVED,
};
use super::today;

// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub(super) const REVIEWER: &str = "spec-fidelity";
const ACCEPTS: [&str; 2] = ["accept", "process-fault"];

// Why a recording was declined (exit 2) or refused (exit 1).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Declined(String),
    Refused(String),
}

fn refused<T>(why: impl Into<String>) -> Result<T, Stop> {
    Err(Stop::Refused(why.into()))
}

fn decision_id(d: &Value) -> &str {
    text_of(d, "id").unwrap_or("?")
}

// CLEAR unless a narrowing decision stands ruled NOT LEGITIMATE; refuses a malformed decision.
pub(super) fn derive_verdict(decisions: &[Value]) -> Result<&'static str, Stop> {
    for d in decisions {
        let class = d.get("class").unwrap_or(&Value::Null);
        let ruling = d.get("ruling").unwrap_or(&Value::Null);
        if class != "within" && class != "narrowing" {
            return refused(format!(
                "decision {}: class must be one of ('within', 'narrowing'), not {}",
                decision_id(d),
                crate::checks::py_repr(class)
            ));
        }
        if class == "narrowing" && ruling != "LEGITIMATE" && ruling != "NOT LEGITIMATE" {
            return refused(format!("decision {}: a narrowing decision needs a ruling from ('LEGITIMATE', 'NOT LEGITIMATE')", decision_id(d)));
        }
        if class == "within" && !ruling.is_null() {
            return refused(format!(
                "decision {}: a decision within what was asked carries no ruling",
                decision_id(d)
            ));
        }
        if text_of(d, "id").is_none_or(str::is_empty)
            || text_of(d, "summary").is_none_or(str::is_empty)
        {
            return refused("every decision needs an id and a summary");
        }
    }
    Ok(
        if decisions
            .iter()
            .any(|d| d.get("ruling").is_some_and(|r| r == "NOT LEGITIMATE"))
        {
            "BLOCKED"
        } else {
            "CLEAR"
        },
    )
}

// Each decision in the house style: every string at any depth corrected as a JSON record takes it (`americanize_json`), the keys as
// written. The id is corrected too, since it is prose that nothing matches on, and a British spelling left in one would fail the
// style check of the committed record; a class, a ruling or a digest holds no word the correction reaches.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub(super) fn house_style(decisions: Option<&Value>) -> Option<Vec<Value>> {
    Some(
        decisions?
            .as_array()?
            .iter()
            .map(americanize_json)
            .collect(),
    )
}

pub(super) fn feature_name(spec_dir: &Path) -> String {
    spec_dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

// A record in the older form, a copy of the whole plan in it, converted: each block under its verdict, the task entries without
// their text, no copy of the plan.
pub(super) fn slim_record(review: &Value) -> Value {
    let mut out: Map<String, Value> = review
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| *k != "plan_text")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if !out.contains_key("blocks") && text_of(review, "plan_text").is_some() {
        let when = review.get("reviewed").cloned().unwrap_or(json!(""));
        let converted: Map<String, Value> = reviewed_blocks(review)
            .into_iter()
            .map(|(k, e)| {
                (
                    k,
                    json!({"sha256": e["sha256"], "verdict": e["verdict"], "reviewed": when}),
                )
            })
            .collect();
        out.insert("blocks".to_owned(), Value::Object(converted));
    }
    if let Some(tasks) = out.get_mut("tasks").and_then(Value::as_object_mut) {
        for entry in tasks.values_mut().filter_map(Value::as_object_mut) {
            entry.remove("section_text");
        }
    }
    Value::Object(out)
}

// The feature's record as it stands, and the one a verdict is written into.
pub(super) fn starting_record(spec_dir: &Path) -> (Value, Value) {
    review_record::value(spec_dir).map_or_else(
        || (json!({}), json!({"feature": feature_name(spec_dir)})),
        |was| {
            let out = slim_record(&was);
            (was, out)
        },
    )
}

// What `out` changes of `was` written into the feature's record, outside git ([`review_record::store`]).
pub(super) fn store(spec_dir: &Path, was: &Value, out: &Value) -> Result<(), Stop> {
    review_record::store(spec_dir, was, out).or_else(refused)
}

// A round's row with the review that writes it and the digest of the text it judged, its blocks' keys and digests: a verdict that the same
// review records again on that text then takes the row's place (`review_record`). A row whose review is not known names none.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.recorded_again_one_round
fn signed(spec_dir: &Path, mut row: Value, judged: &Map<String, Value>) -> Value {
    let keys: Vec<&str> = judged.keys().map(String::as_str).collect();
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    let holds = state_path(&root.to_string_lossy()).map(|p| load(&holds_path(&p)));
    let by = holds.and_then(|h| reviewer(&h, &root, &feature_name(spec_dir), &keys, now()));
    if let Some(by) = by {
        let mut text: Vec<String> = judged.iter().map(|(k, sha)| format!("{k} {sha}")).collect();
        text.sort();
        row[review_record::REVIEWER] = json!(by);
        row[review_record::TEXT] = json!(digest(text.join("\n").as_bytes()));
    }
    row
}

// A decision preflight's verdict on one task's section, kept under `tasks.<id>`. A review sent before the section had an agent of its own is
// recorded by `spec-fidelity`.
pub(super) fn record_task(
    spec_dir: &Path,
    task: &str,
    review: &Value,
    declared: &str,
    when: Option<&str>,
) -> Result<Value, Stop> {
    if ![PLAN_REVIEW, REVIEWER].contains(&declared) {
        return Err(Stop::Declined(format!("declined: only the `{PLAN_REVIEW}` subagent records a decision preflight (AS={PLAN_REVIEW})")));
    }
    let plan = super::once::text(&spec_dir.join("plan.md"));
    if let Some(section) = task_sections(&plan).get(task) {
        more_said(review, section)?;
    }
    task_judged(spec_dir, task, review, declared, when)
}

// A verdict on `text` that blocks says of each decision it refuses whether that asks more of the work.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review
pub(super) fn more_said(review: &Value, text: &str) -> Result<(), Stop> {
    rule_first::alone::named::fault(review, text).map_or(Ok(()), refused)
}

// `review`, a BLOCKED plan review of `task` that its answers settled, recorded CLEAR by `by`, no reviewer: a section's, or its blocks'.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewer_records
pub(super) fn settled(spec_dir: &Path, task: &str, review: &Value, by: &str) -> Result<(), Stop> {
    if review["blocks"].is_object() {
        judged_blocks(spec_dir, review, by, None)?;
    } else {
        task_judged(spec_dir, task, review, by, None)?;
    }
    Ok(())
}

// [`record_task`], whoever judged it.
fn task_judged(
    spec_dir: &Path,
    task: &str,
    review: &Value,
    declared: &str,
    when: Option<&str>,
) -> Result<Value, Stop> {
    let plan = super::once::text(&spec_dir.join("plan.md"));
    let sections = task_sections(&plan);
    let Some(section) = sections.get(task).cloned() else {
        return refused(format!("plan.md has no section naming {task} - a task's decisions go under a heading that names it"));
    };
    // a section several tasks share is one text judged once, so its verdict is that of every task its heading lists whose whole
    // section is this text
    let title = section
        .lines()
        .next()
        .unwrap_or_default()
        .trim_start_matches('#')
        .trim();
    let shared: Vec<&str> = l7r_os::plan_text::leading_tasks(title)
        .into_iter()
        .filter(|t| *t != task && sections.get(*t) == Some(&section))
        .collect();
    let sha = text_of(review, "section_sha256")
        .filter(|s| !s.is_empty())
        .or(text_of(review, "plan_sha256"))
        .unwrap_or("");
    if sha != digest(section.as_bytes()) {
        let holds = |p: &str| {
            task_sections(p)
                .get(task)
                .is_some_and(|s| digest(s.as_bytes()) == sha)
        };
        let there = hint(spec_dir, &format!("TASK={task}"), &holds);
        return refused(format!("section_sha256 does not match {task}'s section - it changed while it was being reviewed, or this is not the tree it was reviewed in{there}"));
    }
    let Some(decisions) = house_style(review.get("decisions")) else {
        return refused("decisions must be a list");
    };
    let verdict = derive_verdict(&decisions)?;
    let found = found(spec_dir, review, [title, task].into_iter())?;
    let day = when.map_or_else(today, str::to_owned);
    let (was, mut out) = starting_record(spec_dir);
    let mut entry = json!({"section_sha256": sha, "reviewed": day, "declared": declared, "decisions": decisions, "verdict": verdict});
    if let Some(found) = found {
        entry[rule_first::FOUND] = found;
    }
    rule_first::rounds::keep(&mut out, spec_dir, &entry, (declared, &day));
    let inside: Map<String, Value> = blocks(&plan)
        .into_iter()
        .filter(|(_, b, _)| !b.trim().is_empty() && section.contains(b.trim()))
        .map(|(k, b, _)| (k, Value::from(block_digest(&b))))
        .collect();
    out.as_object_mut().into_iter().for_each(|o| {
        let tasks = o.entry("tasks").or_insert(json!({}));
        let again = tasks.get(task).is_some_and(|was| undated(was) == undated(&entry));
        tasks[task] = entry.clone();
        for t in &shared {
            tasks[*t] = entry.clone();
        }
        // A BLOCKED section is a round of its blocks too: the review-round guard counts a task's plan rounds from `block_reviews`,
        // so without this row a section blocked again and again would never reach the cap. The blocks' own verdicts stay unwritten
        // (only a CLEAR is their review, below). The same entry recorded again (section and decisions, on whatever
        // day) is the same round, not another.
        if verdict != "CLEAR" && !again {
            let mut keys: Vec<&String> = inside.keys().collect();
            keys.sort();
            let mut named: Vec<&str> = vec![task];
            named.extend(shared.iter().copied());
            let row = json!({"reviewed": day, "blocks": keys, "verdict": verdict, "decisions": decisions, "tasks": named});
            let row = signed(spec_dir, row, &inside);
            if let Some(rows) = o.entry("block_reviews").or_insert(json!([])).as_array_mut() {
                rows.push(row);
            }
        }
    });
    store(spec_dir, &was, &out)?;
    // the section's text is kept, committed or not, so that the next round's bundle can show it as it was judged
    keep(
        &spec_dir.join("plan.md"),
        &[(sha.to_owned(), section.clone())],
    );
    // a CLEAR section is its blocks' review too: the reviewer read every block of it
    if verdict == "CLEAR" {
        let named = json!({"blocks": inside, "decisions": decisions});
        judged_blocks(spec_dir, &named, declared, when)?;
    }
    Ok(entry)
}

// A task's recorded verdict without its day: a verdict recorded again on a later day is the same verdict.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.recorded_again_one_round
fn undated(entry: &Value) -> Value {
    let mut entry = entry.clone();
    entry.as_object_mut().map(|e| e.shift_remove("reviewed"));
    entry
}

// What `review` says its reviewer found of the process rules of the tasks that `headings` open ([`rule_first::findings`]).
fn found<'h>(
    spec_dir: &Path,
    review: &Value,
    headings: impl Iterator<Item = &'h str>,
) -> Result<Option<Value>, Stop> {
    // the rule has an agent of its own, so a plan review holds none; one sent before it had holds what it found
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart
    if review[rule_first::FOUND].is_null() {
        return Ok(None);
    }
    let boxes = super::once::text(&spec_dir.join("tasks.md"));
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    rule_first::findings(&root, "HEAD", review, &rule_first::tasks(&boxes, headings))
}

// A whole plan's verdict: a verdict per block, and no copy of the plan.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub(super) fn record(
    spec_dir: &Path,
    review: &Value,
    declared: &str,
    when: Option<&str>,
) -> Result<Value, Stop> {
    if declared != REVIEWER {
        return Err(Stop::Declined(format!("declined: only the `{REVIEWER}` subagent records a plan review (AS={REVIEWER}). Nothing distinguishes the shells, so this is a declaration, recorded - not a proof.")));
    }
    let Ok(bytes) = super::once::plan_bytes(spec_dir).ok_or(()) else {
        return refused(format!(
            "{} has no plan.md to have reviewed",
            feature_name(spec_dir)
        ));
    };
    if text_of(review, "plan_sha256") != Some(digest(&bytes).as_str()) {
        return refused("plan_sha256 does not match plan.md - the plan changed while it was being reviewed (P1), so this review is of a plan that no longer exists; review it again");
    }
    let Some(decisions) = house_style(review.get("decisions")) else {
        return refused(
            "decisions must be a list (empty when the spec settles everything the plan decides)",
        );
    };
    let verdict = derive_verdict(&decisions)?;
    let text = String::from_utf8_lossy(&bytes);
    let unwritten = unwritten(&text);
    let all = blocks(&text);
    let mut headings: Vec<&str> = all.iter().map(|(k, ..)| k.as_str()).collect();
    headings.retain(|k| {
        let of = l7r_os::plan_text::leading_tasks(k.trim_start_matches('#').trim());
        of.iter().all(|t| !unwritten.contains(*t))
    });
    let found = found(spec_dir, review, headings.into_iter())?;
    if let Some(said) = review
        .get("verdict")
        .filter(|v| !v.is_null() && *v != verdict)
    {
        return refused(format!(
            "the input says {} but its rulings make it {verdict} (P2)",
            said.as_str().unwrap_or("")
        ));
    }
    let earlier = review_record::value(spec_dir).unwrap_or(json!({}));
    let kept = slim_record(&json!({"tasks": earlier.get("tasks").cloned().unwrap_or(json!({}))}));
    let day = when.map_or_else(today, str::to_owned);
    let per_block: Map<String, Value> = all
        .into_iter()
        .map(|(k, b, _)| {
            (
                k,
                json!({"sha256": block_digest(&b), "verdict": verdict, "reviewed": day}),
            )
        })
        .collect();
    let mut out = Map::new();
    out.insert("feature".to_owned(), Value::from(feature_name(spec_dir)));
    out.insert("plan_sha256".to_owned(), review["plan_sha256"].clone());
    if kept["tasks"].as_object().is_some_and(|t| !t.is_empty()) {
        out.insert("tasks".to_owned(), kept["tasks"].clone());
    }
    out.insert("blocks".to_owned(), Value::Object(per_block));
    // the work with no plan section to review keeps its own judgment
    for map in [
        review_record::RULES,
        review_record::RULE_ROUNDS,
        review_record::SECONDS,
        review_record::PLAN_SECONDS,
    ] {
        if let Some(kept) = earlier.get(map) {
            out.insert(map.to_owned(), kept.clone());
        }
    }
    if let Some(found) = found {
        out.insert(rule_first::FOUND.to_owned(), found);
    }
    out.insert("reviewed".to_owned(), Value::from(day.clone()));
    out.insert("declared".to_owned(), Value::from(declared));
    out.insert("decisions".to_owned(), Value::Array(decisions));
    out.insert("verdict".to_owned(), Value::from(verdict));
    let entry = Value::Object(out);
    let mut out = entry.clone();
    rule_first::rounds::keep(&mut out, spec_dir, &entry, (declared, &day));
    store(spec_dir, &earlier, &out)?;
    Ok(out)
}

// The tasks a block's key lists before the words `after` matches: `### T1, T2 Decisions` lists two. None where the key is no such heading.
fn listed_before(key: &str, after: &str) -> Vec<String> {
    re(&format!(
        r"^#{{2,4}}\s+([ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)*)\s+{after}"
    ))
    .captures(key)
    .ok()
    .flatten()
    .map_or_else(Vec::new, |c| {
        c[1].split(',').map(|t| t.trim().to_owned()).collect()
    })
}

// (task, block key) for each task of a Decisions block re-reviewed after an earlier CLEAR on it and changed by more than a typo, but
// for a task whose Approach block, re-answered, is among those reviewed. A bundle's block is each listed task's.
// PROCESS: TASK_APPROACH_ANSWERED.trigger_owes
fn redecided_tasks(
    plan: &Path,
    before: &Value,
    named: &Map<String, Value>,
) -> Vec<(String, String)> {
    let history = History::new(plan, "HEAD");
    let text = std::fs::read_to_string(plan).unwrap_or_default();
    let bodies = blocks(&text);
    let answered: BTreeSet<String> = named
        .keys()
        .flat_map(|k| listed_before(k, r"Approach\b.*re-answered"))
        .collect();
    let mut out = Vec::new();
    for (key, sha) in named {
        let owing: Vec<String> = listed_before(key, r"Decisions\b")
            .into_iter()
            .filter(|task| !answered.contains(task))
            .collect();
        let prior = before.get(key).unwrap_or(&Value::Null);
        let was = text_of(prior, "sha256");
        if owing.is_empty()
            || text_of(prior, "verdict") != Some("CLEAR")
            || was.is_none()
            || was == sha.as_str()
        {
            continue;
        }
        let body = bodies
            .iter()
            .find(|(k, ..)| k == key)
            .map_or("", |(_, b, _)| b.as_str());
        if history
            .block(key, was.unwrap_or(""))
            .is_none_or(|old| !kept_across(&old, body))
        {
            out.extend(owing.into_iter().map(|task| (task, key.clone())));
        }
    }
    out
}

// Each named block is in plan.md at the digest the review read.
fn check_named(
    spec_dir: &Path,
    named: &Map<String, Value>,
    now: &[(String, String, usize)],
) -> Result<(), Stop> {
    for (key, sha) in named {
        if key.starts_with(REMOVED) && sha == "removed" {
            continue;
        }
        let want = sha.as_str().unwrap_or("");
        // a block absent or changed here may stand in another worktree, so the refusal names the tree that holds it
        let holds = |p: &str| {
            blocks(p)
                .iter()
                .any(|(k, b, _)| k == key && block_digest(b) == want)
        };
        let there = || hint(spec_dir, "BLOCKS=1", &holds);
        let Some((_, body, _)) = now.iter().find(|(k, ..)| k == key) else {
            return refused(format!(
                "plan.md has no block {}{}",
                crate::checks::py_repr(&Value::from(key.as_str())),
                there()
            ));
        };
        if block_digest(body) != want {
            let short: String = want.chars().take(12).collect();
            return refused(format!(
                "{} changed while it was being reviewed - its digest is not {short}{}",
                crate::checks::py_repr(&Value::from(key.as_str())),
                there()
            ));
        }
    }
    Ok(())
}

// A review of changed blocks: the verdict its decisions derive is each named block's. The return also holds what is owed
// afterwards.
pub(super) fn record_blocks(
    spec_dir: &Path,
    review: &Value,
    declared: &str,
    when: Option<&str>,
) -> Result<Value, Stop> {
    // a caller that is not the reviewer is declined before it is asked for anything
    if declared != REVIEWER {
        return Err(Stop::Declined(format!(
            "declined: only the `{REVIEWER}` subagent records a plan review (AS={REVIEWER})"
        )));
    }
    let named = review.get("blocks").and_then(Value::as_object);
    let own = |k: &str| named.is_some_and(|n| n.contains_key(k));
    let all = blocks(&super::once::text(&spec_dir.join("plan.md"))).into_iter();
    let judged: String = all.filter(|(k, ..)| own(k)).map(|(_, b, _)| b).collect();
    more_said(review, &judged)?;
    let keys = named.into_iter().flatten();
    let found = found(spec_dir, review, keys.map(|(k, _)| k.as_str()))?;
    let mut review = review.clone();
    // only what was asked for and is whole is kept
    review[rule_first::FOUND] = json!(found);
    judged_blocks(spec_dir, &review, declared, when)
}

// [`record_blocks`], whoever judged them, the reviewer's own search shown already.
fn judged_blocks(
    spec_dir: &Path,
    review: &Value,
    declared: &str,
    when: Option<&str>,
) -> Result<Value, Stop> {
    let Some(named) = review
        .get("blocks")
        .and_then(Value::as_object)
        .filter(|n| !n.is_empty())
    else {
        return refused("blocks must name each block reviewed: {\"<heading line>\": \"<sha256>\"}");
    };
    let plan = spec_dir.join("plan.md");
    let text = super::once::text(&plan);
    let now = blocks(&text);
    check_named(spec_dir, named, &now)?;
    let Some(decisions) = house_style(review.get("decisions")) else {
        return refused("decisions must be a list (empty when the blocks decide nothing)");
    };
    let verdict = derive_verdict(&decisions)?;
    let (was, mut out) = starting_record(spec_dir);
    let day = when.map_or_else(today, str::to_owned);
    let redecided = redecided_tasks(&plan, out.get("blocks").unwrap_or(&json!({})), named);
    let map = out
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("a record is an object"));
    let per_block = map
        .entry("blocks")
        .or_insert(json!({}))
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("blocks is an object"));
    for (key, sha) in named {
        if let Some(gone) = key.strip_prefix(REMOVED) {
            // a CLEAR removal drops the block's verdict, but not where the plan still holds a block under the same key: the removal
            // of a stub's text is no review of the filled block that took its heading
            if verdict == "CLEAR" && !now.iter().any(|(k, ..)| k == gone) {
                per_block.shift_remove(gone);
            }
        } else {
            per_block.insert(
                key.clone(),
                json!({"sha256": sha, "verdict": verdict, "reviewed": day, "declared": declared}),
            );
        }
    }
    let mut sorted: Vec<&String> = named.keys().collect();
    sorted.sort();
    let mut row =
        json!({"reviewed": day, "blocks": sorted, "verdict": verdict, "decisions": decisions});
    if let Some(found) = review.get(rule_first::FOUND).filter(|f| !f.is_null()) {
        row[rule_first::FOUND] = found.clone();
    }
    let row = signed(spec_dir, row, named);
    map.entry("block_reviews")
        .or_insert(json!([]))
        .as_array_mut()
        .unwrap_or_else(|| unreachable!("a list"))
        .push(row);
    let pairs: Vec<(String, String)> = now
        .iter()
        .filter(|(k, ..)| named.contains_key(k))
        .map(|(_, b, _)| (block_digest(b), b.clone()))
        .collect();
    keep(&plan, &pairs);
    rule_first::rounds::keep(&mut out, spec_dir, review, (declared, &day));
    store(spec_dir, &was, &out)?;
    let root = &l7r_records::features::lookup::place_of(spec_dir).0;
    let owed: Vec<String> = if checklist(root, None).is_some() {
        redecided
            .iter()
            .map(|(t, key)| {
                owe(
                    root,
                    &feature_name(spec_dir),
                    t,
                    &format!("re-decided:{key}"),
                    "A",
                    None,
                )
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut got = json!({"verdict": verdict, "blocks": sorted, "decisions": decisions});
    if !owed.is_empty() {
        got["approach_owed"] = json!(owed);
    }
    Ok(got)
}

// What an accept recorded: the blocks recorded CLEAR, the tasks whose verdict it now is, and whether its question was the whole
// plan.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Accepted {
    pub blocks: Vec<String>,
    pub tasks: Vec<String>,
    pub whole: bool,
    // The named tasks whose section is still the `make task-add` template: no verdict is recorded for them.
    pub unwritten: Vec<String>,
    // The tasks whose process rule, judged alone, it recorded CLEAR.
    pub rules: Vec<String>,
}

impl Accepted {
    // What is said of [`Accepted::rules`], or "".
    #[must_use]
    pub fn rules_said(&self) -> String {
        if self.rules.is_empty() {
            return String::new();
        }
        let tasks = self.rules.join(" and ");
        format!("arbiter-ruled: the process rule of {tasks} recorded CLEAR, declared round-arbiter - the verdict the hand-in and the tick read; a change to the `rule` field or its answers owes a new one\n")
    }
}

// The tasks a plan round's question names, read from its trigger alone, never from its prose, which may mention tasks it does not
// ask about: a round trigger's `#<task>` (a repair's `#<task>-r<m>`), the task whose rounds the review-round guard counts (`review_round_hooks`), or the task
// ids of an ask's subject (`ask:451-T79-third-plan-round`; `ask:427-plan-T07-T11`, T07 to T11).
fn named_tasks(trigger: &str) -> Vec<String> {
    let words = trigger
        .strip_prefix("round:spec-fidelity|plan:")
        .map_or_else(
            || trigger.strip_prefix("ask:").unwrap_or(trigger),
            |unit| {
                unit.split_once('#')
                    .map_or("", |(_, t)| t.split('@').next().unwrap_or(""))
            },
        );
    task_ids(words)
}

// The task ids `words` name, in either case and each once, written as tasks.md writes them: "t383" is T383. An id missed here is
// costly, because an accept whose trigger names no task is read as the whole plan's and clears every block that is owed. The ask's
// filing reads ids here too. A range, two plain ids joined by one hyphen (`T07-T11`), names every task from the first to the last,
// each padded as the first is; one that spans more than [`RANGE_MAX`], or runs backward, is read as its two ends.
#[must_use]
pub fn task_ids(words: &str) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    let mut push = |id: String| {
        if !named.contains(&id) {
            named.push(id);
        }
    };
    let mut last: Option<(usize, String, &str)> = None;
    for m in ANY_CASE_ID.find_iter(words).map_while(Result::ok) {
        let (letter, digits) = m.as_str().split_at(1);
        let kind = letter.to_ascii_uppercase();
        if let Some((_, _, lo)) =
            last.filter(|(end, k, _)| &words[*end..m.start()] == "-" && *k == kind)
        {
            for id in range_between(&kind, lo, digits) {
                push(id);
            }
        }
        push(format!("{kind}{}", digits.to_ascii_lowercase()));
        last = digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| (m.end(), kind, digits));
    }
    named
}

// The widest range of tasks that is read as one: a wider one is likelier a typo than a question.
const RANGE_MAX: u32 = 100;

// The ids strictly between the plain ids `lo` and `hi`, padded as `lo` is, or none where `hi` is no plain id past `lo` within reach.
fn range_between(kind: &str, lo: &str, hi: &str) -> Vec<String> {
    let (Ok(a), Ok(b)) = (lo.parse::<u32>(), hi.parse::<u32>()) else {
        return Vec::new();
    };
    if b <= a || b - a > RANGE_MAX {
        return Vec::new();
    }
    ((a + 1)..b)
        .map(|n| format!("{kind}{n:0w$}", w = lo.len()))
        .collect()
}

static ANY_CASE_ID: std::sync::LazyLock<fancy_regex::Regex> =
    std::sync::LazyLock::new(|| re(r"(?i)\b([ST]\d+[a-z]?)\b"));

// The offsets of `task`'s section in `plan`, as `task_sections` joins it: each heading whose title opens with the id, to the next heading
// at its level or above; or, with none, the first heading that names it.
fn section_spans(plan: &str, task: &str) -> Vec<(usize, usize)> {
    let heads: Vec<(usize, usize, String)> = l7r_os::plan_text::HEAD
        .captures_iter(plan)
        .map_while(Result::ok)
        .map(|c| {
            let at = c.get(0).map_or(0, |g| g.start());
            let level = c.get(1).map_or(0, |g| g.as_str().len());
            (at, level, c.get(2).map_or("", |g| g.as_str()).to_owned())
        })
        .collect();
    let span = |i: usize| {
        let (at, level, _) = &heads[i];
        let end = heads[i + 1..]
            .iter()
            .find(|(_, lv, _)| lv <= level)
            .map_or(plan.len(), |(a, ..)| *a);
        (*at, end)
    };
    let own: Vec<(usize, usize)> = (0..heads.len())
        .filter(|i| leading_task(heads[*i].2.trim()) == Some(task))
        .map(span)
        .collect();
    if !own.is_empty() {
        return own;
    }
    (0..heads.len())
        .find(|i| {
            TASK_ID
                .find_iter(&heads[*i].2)
                .map_while(Result::ok)
                .any(|m| m.as_str() == task)
        })
        .map(span)
        .into_iter()
        .collect()
}

// Is `task` one of the feature's own tasks: a box line of its open or finished tasks?
#[must_use]
pub fn feature_task(spec_dir: &Path, task: &str) -> bool {
    let all = l7r_records::features::tasks::all_text(spec_dir).unwrap_or_default();
    all.lines().any(|l| {
        TASK_BOX
            .captures(l)
            .ok()
            .flatten()
            .is_some_and(|c| &c[1] == task)
    })
}

static TASK_BOX: std::sync::LazyLock<fancy_regex::Regex> =
    std::sync::LazyLock::new(|| re(r"^\s*- \[[ xX]\] ([ST]\d+[a-z]?)\b"));

// (the named tasks with a section in plan.md, whether the question is the whole plan's), or None where it names only archived
// sections or no task of this feature. The question is the whole plan's where it names no task, or only the feature's own tasks
// that have no section yet, which the plan-stage review judged. A task of another feature has no section here either, and reading
// it so would clear this plan's blocks on a question that was not about them.
fn accept_scope(spec_dir: &Path, trigger: &str, text: &str) -> Option<(Vec<String>, bool)> {
    let done = l7r_records::features::archive::plan_done(spec_dir);
    let named = named_tasks(trigger);
    let sections = task_sections(text);
    let tasks: Vec<String> = named
        .iter()
        .filter(|t| sections.contains_key(*t))
        .cloned()
        .collect();
    let whole = named.is_empty()
        || (tasks.is_empty()
            && named
                .iter()
                .all(|t| !task_sections(&done).contains_key(t) && feature_task(spec_dir, t)));
    (whole || !tasks.is_empty()).then_some((tasks, whole))
}

// Each accepted task's verdict CLEAR at its section's digest, the reviewer's entry kept beside it as `accepted_over`.
fn write_task_verdicts(
    map: &mut Map<String, Value>,
    tasks: &[String],
    text: &str,
    decision: &Value,
    day: &str,
) {
    let sections = task_sections(text);
    let verdicts = map
        .entry("tasks")
        .or_insert(json!({}))
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("tasks is an object"));
    for t in tasks {
        let mut entry = json!({"section_sha256": digest(sections[t].as_bytes()), "reviewed": day, "declared": "round-arbiter", "decisions": [decision], "verdict": "CLEAR"});
        // the reviewer's own entry kept beside the accept (an accept over an accept carries the reviewer's forward)
        let over = verdicts.get(t).cloned().and_then(|p| {
            if text_of(&p, "declared") == Some("round-arbiter") {
                p.get("accepted_over").cloned()
            } else {
                Some(p)
            }
        });
        if let Some(over) = over {
            entry["accepted_over"] = over;
        }
        verdicts.insert(t.clone(), entry);
    }
}

// (the named tasks whose section is unwritten, the rest). An unwritten section gets no verdict, since nobody wrote the text it
// would judge. It owes its first review once written, and the rounds of its stub count for nothing (the review-round guard's
// `plan_rounds`), so it needs no reset either. A written section's `process-fault` does stand as its verdict: the CLEAR row is what
// restarts the round count, which without it would trip again.
fn split_unwritten(tasks: Vec<String>, text: &str) -> (Vec<String>, Vec<String>) {
    let blank = unwritten(text);
    tasks.into_iter().partition(|t| blank.contains(t))
}

// Past the cap on plan rounds, the round arbiter's accept stands as the verdict, recorded CLEAR at each block's present digest, but
// only for the blocks its question names. A question that names tasks (in its trigger, [`named_tasks`]) clears the owed or BLOCKED
// blocks inside those tasks' sections, and records each task's verdict CLEAR at its section's digest, declared `round-arbiter`:
// that is the verdict the tick, the push, `plan decided` and the builder-stop guard read. A question that is the whole plan's
// ([`accept_scope`]) clears every owed or BLOCKED block but those of unwritten sections, and one naming only archived sections
// records nothing. Without the limit, an accept about one task's section would clear other tasks' changed blocks, which nobody
// reviewed. Only a ruling that the feature records counts.
//
// A PROCESS RULE JUDGED ALONE has its verdict in a map of its own, which the hand-in reads, so the accept is written there too
// ([`rule_first::alone::accept`]). A trigger of such a review (`#T01-rule@3`) asks of that alone, and clears nothing of the plan.
pub(super) fn arbiter_accept(
    spec_dir: &Path,
    trigger: &str,
    when: Option<&str>,
) -> Result<Accepted, Stop> {
    accept_stands(spec_dir, trigger)?;
    let day = when.map_or_else(today, str::to_owned);
    let (was, mut out) = starting_record(spec_dir);
    let named = named_tasks(trigger);
    let rules = rule_first::alone::accept(&mut out, spec_dir, &named, trigger, &day);
    // a question on tasks with no section, whose rule was judged, is that rule's and never the whole plan's
    let text = super::once::text(&spec_dir.join("plan.md"));
    let rule_only = trigger
        .rsplit_once('@')
        .is_some_and(|(unit, _)| unit.ends_with(review_record::RULE_SUBJECT))
        || !rules.is_empty()
            && accept_scope(spec_dir, trigger, &text).is_some_and(|(_, whole)| whole);
    let mut got = if rule_only {
        Accepted::default()
    } else {
        accept_plan(&mut out, spec_dir, trigger, &day)
    };
    let mut rows = got.tasks.clone();
    rows.extend(rules.iter().filter(|t| !got.tasks.contains(t)).cloned());
    rule_first::rounds::accepted(&mut out, spec_dir, &rows, &day);
    got.rules = rules;
    if got.whole || !rows.is_empty() {
        store(spec_dir, &was, &out)?;
    }
    Ok(got)
}

// Does the feature record an accept on `trigger`, a plan review's?
fn accept_stands(spec_dir: &Path, trigger: &str) -> Result<(), Stop> {
    let lines = l7r_records::features::rulings::text(spec_dir);
    let rows: Vec<Value> = lines
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let same = |r: &&Value| text_of(r, "trigger") == Some(trigger);
    if !trigger.starts_with("round:spec-fidelity|plan:")
        && !rows
            .iter()
            .filter(same)
            .any(|r| text_of(r, "review") == Some("plan"))
    {
        return refused(format!("{trigger} is not a plan review's round trigger, nor an ask about the plan review (REVIEW=plan)"));
    }
    if !rows
        .iter()
        .filter(same)
        .any(|r| text_of(r, "ruling").is_some_and(|x| ACCEPTS.contains(&x)))
    {
        return Err(Stop::Declined(format!("declined: {} holds no accept on {trigger} - only the round arbiter's ruling stands as a verdict", feature_name(spec_dir))));
    }
    Ok(())
}

// The accept on `trigger` as the plan's own verdict, written in `out`: what it recorded.
fn accept_plan(out: &mut Value, spec_dir: &Path, trigger: &str, day: &str) -> Accepted {
    let plan = spec_dir.join("plan.md");
    let text = super::once::text(&plan);
    let Some((tasks, whole)) = accept_scope(spec_dir, trigger, &text) else {
        return Accepted::default();
    };
    let (unwritten, tasks) = split_unwritten(tasks, &text);
    if tasks.is_empty() && !whole {
        return Accepted {
            unwritten,
            ..Accepted::default()
        };
    }
    let spans: Vec<(usize, usize)> = tasks.iter().flat_map(|t| section_spans(&text, t)).collect();
    let asked =
        |at: usize, len: usize| whole || spans.iter().any(|(lo, hi)| *lo <= at && at + len <= *hi);
    let (owed_keys, blocked) = block_status(out, &text, &BTreeSet::new(), None, "");
    let (owed_keys, blocked) = (
        written_only(owed_keys, &text, &BTreeSet::new()),
        written_only(blocked, &text, &BTreeSet::new()),
    );
    let cleared: Vec<(String, String)> = blocks(&text)
        .into_iter()
        .filter(|(k, b, at)| (owed_keys.contains(k) || blocked.contains(k)) && asked(*at, b.len()))
        .map(|(k, b, _)| (k, b))
        .collect();
    keep(
        &plan,
        &cleared
            .iter()
            .map(|(_, b)| (block_digest(b), b.clone()))
            .collect::<Vec<_>>(),
    );
    let map = out
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("a record is an object"));
    let per_block = map
        .entry("blocks")
        .or_insert(json!({}))
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("blocks is an object"));
    for (key, body) in &cleared {
        per_block.insert(key.clone(), json!({"sha256": block_digest(body), "verdict": "CLEAR", "reviewed": day, "declared": "round-arbiter"}));
    }
    // a block the plan no longer has goes with the question that names its task, or with the whole plan's
    for key in owed_keys.iter().filter_map(|k| k.strip_prefix(REMOVED)) {
        if whole || leading_task(&heading_text(key)).is_some_and(|t| tasks.iter().any(|x| x == t)) {
            per_block.shift_remove(key);
        }
    }
    let mut sorted: Vec<String> = cleared.into_iter().map(|(k, _)| k).collect();
    sorted.sort();
    let summary = if whole {
        "the round arbiter accepted the plan as it stands".to_owned()
    } else {
        format!(
            "the round arbiter accepted {}'s section as it stands",
            tasks.join(" and ")
        )
    };
    let decision = json!({"id": trigger, "class": "within", "summary": summary});
    let mut row = json!({"reviewed": day, "blocks": sorted, "verdict": "CLEAR", "declared": "round-arbiter", "decisions": [decision]});
    if !whole {
        row["tasks"] = json!(tasks);
    }
    map.entry("block_reviews")
        .or_insert(json!([]))
        .as_array_mut()
        .unwrap_or_else(|| unreachable!("a list"))
        .push(row);
    write_task_verdicts(map, &tasks, &text, &decision, day);
    Accepted {
        blocks: sorted,
        tasks,
        whole,
        unwritten,
        rules: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
