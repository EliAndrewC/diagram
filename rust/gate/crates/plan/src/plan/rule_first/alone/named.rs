// AN EARLIER ATTEMPT LEFT OUT OF THE ANSWERS, SETTLED BY NAMING IT. Where all that a verdict blocked on is earlier attempts left out, each of
// which, as the reviewer says of it (`left_out`, [`fault`]), asks nothing more of the work, `make decide` clears the rule itself once
// answer 2 names them, and no reviewer runs again.
//
// WHY: of the 13 blocks of the first twenty process changes 11 were for a left-out attempt, and none asked for a change to the code
// (2026-12-27, 529 T08). WHAT IS GIVEN UP, on the GM's word of that day: nobody judges the words added.
// So nothing else may change with them: the rule, the rest of a section whose plan was reviewed, and every other answer but the third, which
// holds the reasons, stand as they were judged ([`mended`]). A rule judged alone is settled by [`settle`], a plan review by [`settle_plan`].
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::review_record::{self, RULES};
use serde_json::{json, Value};

use super::super::super::history::History;
use super::super::super::lint::task_line::line_of;
use super::super::super::record::{settled, starting_record, store, Stop};
use super::super::super::rule;
use super::super::super::sections::{block_digest, blocks, digest, re, strip_archive};
use super::super::super::status::text_of;
use super::super::super::{once, today};
use super::super::{rounds, split, FOUND};
use super::{answers_sha, last};

// The criterion's id of a block for an attempt left out.
const ATTEMPTS: &str = "Attempts";
// The field of that decision: each attempt left out, and whether it asks more of the work.
pub(in crate::plan) const LEFT_OUT: &str = "left_out";
// The form of it, as the MANIFEST and a refusal give it.
pub(in crate::plan) const FORM: &str =
    "\"left_out\": [{\"attempt\": \"<its task, or its date>\", \"asks_more\": <true or false>}]";
// Who cleared a rule so settled.
const SETTLER: &str = "make decide";
// The words that say of an entry that it is no earlier attempt at this trouble.
const OTHER: &str = "another trouble";

// A task or a reviewer's note as an answer names it, and a day.
static NAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bS\d+[a-z]?\b|\b\d{3} T\d+[a-z]?\b|\bRN-\d+\b"));
static DAY: LazyLock<Regex> = LazyLock::new(|| re(r"\b20\d\d-\d\d-\d\d\b"));
// A feature's task as a task's file writes it, `F529.T05`, where an answer says `529 T05`.
static DOTTED: LazyLock<Regex> = LazyLock::new(|| re(r"\bF(\d{3})\.(?=T\d)"));
// The number that opens a question, and the words that open its answer.
static ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+)\. "));
const ANSWER: &str = "**Answer**";

// All that `of` finds in `text`.
fn all(of: &Regex, text: &str) -> BTreeSet<String> {
    let text = DOTTED.replace_all(text, "$1 ");
    let found = of.find_iter(&text).map_while(Result::ok);
    found.map(|m| m.as_str().to_owned()).collect()
}

// The names by which `attempt` is known: its tasks and notes, or, where it has none, its day.
fn names(attempt: &str) -> BTreeSet<String> {
    let own = all(&NAME, attempt);
    if own.is_empty() {
        all(&DAY, attempt)
    } else {
        own
    }
}

// Does `text` name `attempt`?
fn mentions(text: &str, attempt: &str) -> bool {
    let mut told = all(&NAME, text);
    told.extend(all(&DAY, text));
    !names(attempt).is_disjoint(&told)
}

// `answer` less each sentence, or point of a list, that calls what it names another trouble: what is left names earlier attempts.
fn as_attempts(answer: &str) -> String {
    let flowing = answer.replace("\n- ", ". ").replace('\n', " ");
    let sentences = flowing.split(". ");
    let own: Vec<&str> = sentences.filter(|s| !s.contains(OTHER)).collect();
    own.join("\n")
}

// The answers on a process change in `section`, each under its question's number, its spaces made one; what stands under no question is 0's.
fn answers(section: &str) -> BTreeMap<usize, String> {
    let mut out: BTreeMap<usize, String> = BTreeMap::new();
    let mut n = 0;
    for line in split(&strip_archive(section)).1.lines() {
        let opened = ITEM.captures(line).ok().flatten();
        if let Some(found) = opened.and_then(|c| c[1].parse().ok()) {
            n = found;
        } else if line.starts_with('#') || line.starts_with("**") {
            n = 0;
        }
        let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !words.is_empty() {
            *out.entry(n).or_default() += &format!("{words}\n");
        }
    }
    for (_, text) in out.iter_mut().filter(|(n, _)| **n != 0) {
        *text = text.split_once(ANSWER).unwrap_or(("", text)).1.to_owned();
    }
    out
}

// The decisions of `verdict` that block.
fn against(verdict: &Value) -> impl Iterator<Item = &Value> {
    let all = verdict["decisions"].as_array().into_iter().flatten();
    all.filter(|d| d["ruling"] == "NOT LEGITIMATE")
}

// The attempts that `decision` says were left out, each with whether it asks more of the work; None where the field is not whole.
fn left_out(decision: &Value) -> Option<Vec<(&str, bool)>> {
    let rows = decision[LEFT_OUT].as_array().filter(|r| !r.is_empty())?;
    let one = |r| {
        let attempt = text_of(r, "attempt").filter(|a| !names(a).is_empty())?;
        Some((attempt, r["asks_more"].as_bool()?))
    };
    rows.iter().map(one).collect()
}

// What is wrong with `review`: it blocks for an attempt left out and does not say of each whether it asks more.
pub(in crate::plan) fn fault(review: &Value) -> Option<String> {
    let mut own = against(review).filter(|d| d["id"] == ATTEMPTS);
    own.any(|d| left_out(d).is_none()).then(|| format!("the decision `{ATTEMPTS}` must say of each attempt left out whether it asks more of the work, a change to what is built or decided and not to the answers alone: add {FORM} to it, each attempt by its task (`S1509`, `529 T05`), or its date if it has none"))
}

// The attempts that `verdict` blocked for, where they are all it blocked for and none asks more of the work.
fn only_names(verdict: &Value) -> Option<Vec<&str>> {
    let mut out = Vec::new();
    for decision in against(verdict) {
        let rows = left_out(decision).filter(|_| decision["id"] == ATTEMPTS)?;
        if rows.iter().any(|(_, more)| *more) {
            return None;
        }
        out.extend(rows.iter().map(|(attempt, _)| *attempt));
    }
    (!out.is_empty()).then_some(out)
}

// Whether all that `verdict` blocked for is a name that the answers lack, which asks nothing more of the work.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
#[must_use]
pub fn names_alone(verdict: &Value) -> bool {
    only_names(verdict).is_some()
}

// Do the answers `now` say what `was` said, but for the second and the third, which name what they named, in the second as earlier attempts too?
fn else_as_judged(was: &BTreeMap<usize, String>, now: &BTreeMap<usize, String>) -> bool {
    let of = |all: &BTreeMap<usize, String>, n| all.get(&n).cloned().unwrap_or_default();
    let told = |text: &str| {
        let mut out = all(&NAME, text);
        out.extend(all(&DAY, text));
        out
    };
    let kept = |was: &str, now: &str| told(was).is_subset(&told(now));
    let mut every = was.keys().chain(now.keys());
    every.all(|&n| {
        let (was, now) = (of(was, n), of(now, n));
        match n {
            2 => kept(&was, &now) && kept(&as_attempts(&was), &as_attempts(&now)),
            3 => kept(&was, &now),
            _ => was == now,
        }
    })
}

// Do the answers in `now` name each attempt that `verdict`, on the text `was`, blocked for? `Ok(Some)` holds those attempts where they do and
// nothing else changed; `Ok(None)` is a reviewer's to judge.
//
// # Errors
// The attempts not named yet.
fn mended<'v>(
    task: &str,
    verdict: &'v Value,
    (was, now): (&str, &str),
) -> Result<Option<Vec<&'v str>>, String> {
    let Some(wanted) = only_names(verdict) else {
        return Ok(None);
    };
    let (was, now) = (answers(was), answers(now));
    // a text judged that holds no answer 2 has nowhere to name them
    let (Some(second), true) = (now.get(&2), was.contains_key(&2)) else {
        return Ok(None);
    };
    let lacks = |of: &str| -> Vec<&str> {
        let all = wanted.iter().copied();
        all.filter(|a| !mentions(of, a)).collect()
    };
    let missing = lacks(second);
    if !missing.is_empty() {
        return Err(format!("{task} was judged BLOCKED only for earlier attempts left out, none of which asks more of the work. Name in answer 2, as earlier attempts, {}, with why each was not enough in answer 3, change nothing else, and run this again: the block is then clear, with no second review. One that is no earlier attempt: name it there after the words `{OTHER}:`, and a reviewer judges it", missing.join(", ")));
    }
    let whole = lacks(&as_attempts(second)).is_empty() && else_as_judged(&was, &now);
    Ok(whole.then_some(wanted))
}

// What is said of `task`, cleared once its answers named `attempts`.
fn done(task: &str, attempts: &[&str]) -> String {
    format!("{SETTLER}: {task} is CLEAR: its answers now name each earlier attempt it was blocked for ({}), and none asks more of the work, so no reviewer judges it again. A block changed beside it is still owed its own review (make plan-delta)\n", attempts.join(", "))
}

fn why_of(stop: Stop) -> String {
    match stop {
        Stop::Refused(why) | Stop::Declined(why) => why,
    }
}

// The rule of `task`, judged alone and last ruled BLOCKED, cleared with no review where its `section` mends that ([`mended`]): what to say of it.
//
// # Errors
// The attempts that no answer names yet, or a record that cannot be written.
pub(in crate::plan) fn settle(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let boxes = once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let field = rule::of_line(line).unwrap_or_default();
    let record = review_record::value(spec_dir).unwrap_or_default();
    let judged = last(&record, task).filter(|l| text_of(l, "rule") == Some(field));
    let Some(judged) = judged else {
        return Ok(None);
    };
    let sha = answers_sha(line, section);
    let was = text_of(judged, "section").unwrap_or_default();
    let named = mended(task, judged, (was, section))?;
    // the very answers that were judged: naming them is not what that verdict asks
    let Some(named) = named.filter(|_| text_of(judged, "answers_sha256") != Some(&sha)) else {
        return Ok(None);
    };
    let (before, mut out) = starting_record(spec_dir);
    let mut row = judged.clone();
    for (key, value) in [
        ("answers_sha256", json!(sha)),
        ("reviewed", json!(today())),
        ("declared", json!(SETTLER)),
        ("verdict", json!("CLEAR")),
        ("section", json!(section)),
    ] {
        row[key] = value;
    }
    out[RULES][task] = row;
    rounds::cleared(&mut out, spec_dir, task, (SETTLER, &today()));
    store(spec_dir, &before, &out).map_err(why_of)?;
    Ok(Some(done(task, &named)))
}

// `text` less its answers on a process change, its spaces made one.
fn beside(text: &str) -> String {
    let kept = split(&strip_archive(text)).0;
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

// The last plan review of `section`, `task`'s own, where it ruled it BLOCKED: its row, the text it judged and that text as it stands now, and the
// verdict in `record` to clear, a section's or its blocks'. A review of other tasks' blocks beside these is none.
fn reviewed(
    spec_dir: &Path,
    record: &Value,
    task: &str,
    section: &str,
) -> Option<(Value, String, String, Value)> {
    let own = blocks(section);
    let rows = record["block_reviews"].as_array()?;
    let of_task = |r: &Value| {
        let tasks = r["tasks"].as_array();
        tasks.is_some_and(|t| t.iter().any(|t| t == task))
    };
    let keys = |r: &Value| -> Vec<String> {
        let all = r["blocks"].as_array().into_iter().flatten();
        all.filter_map(Value::as_str).map(str::to_owned).collect()
    };
    let touches = |r: &&Value| of_task(r) || own.iter().any(|(k, ..)| keys(r).contains(k));
    let row = rows.iter().rev().find(touches)?;
    if row["verdict"] != "BLOCKED" {
        return None;
    }
    let history = History::new(&spec_dir.join("plan.md"), "HEAD");
    if of_task(row) {
        let entry = &record["tasks"][task];
        let sha = text_of(entry, "section_sha256")?;
        let was = history.section(task, sha)?;
        let to = json!({"section_sha256": digest(section.as_bytes()), FOUND: entry[FOUND]});
        return Some((entry.clone(), was, section.to_owned(), to));
    }
    let (mut was, mut now, mut named) = (String::new(), String::new(), json!({}));
    for key in keys(row) {
        let (_, body, _) = own.iter().find(|(k, ..)| *k == key)?;
        let sha = text_of(&record["blocks"][&key], "sha256")?;
        was += &history.block(&key, sha)?;
        now += body;
        named[&key] = json!(block_digest(body));
    }
    Some((
        row.clone(),
        was,
        now,
        json!({"blocks": named, FOUND: row[FOUND]}),
    ))
}

// The plan review of `task`, whose last verdict is BLOCKED, cleared so: the rest of its `section` stands as it was judged too.
//
// # Errors
// The attempts that no answer names yet, or a record that cannot be written.
pub(in crate::plan) fn settle_plan(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let record = review_record::value(spec_dir).unwrap_or_default();
    let Some((verdict, was, now, mut to)) = reviewed(spec_dir, &record, task, section) else {
        return Ok(None);
    };
    let named = mended(task, &verdict, (&was, &now))?;
    let same = beside(&was) == beside(&now);
    let Some(named) = named.filter(|_| same && was != now) else {
        return Ok(None);
    };
    let summary = format!("answer 2 now names {}", named.join(", "));
    to["decisions"] = json!([{"id": ATTEMPTS, "summary": summary, "class": "within"}]);
    settled(spec_dir, task, &to, SETTLER).map_err(why_of)?;
    Ok(Some(done(task, &named)))
}

// What the next reviewer is told of `verdict` where it was so settled; "" of any other.
pub(super) fn told(verdict: &Value) -> &'static str {
    if verdict["declared"] == SETTLER {
        "It was BLOCKED for the attempts below alone, and cleared by `make decide` once the answers named them: no reviewer read the words added.\n\n"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests;
