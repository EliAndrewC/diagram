// A BLOCK FOR ANSWERS ALONE, SETTLED BY MENDING THEM. Where all that a verdict blocked on is earlier attempts left out, or answers to a question
// list, and as the reviewer says of each ([`fault`]) none asks anything more of the work, `make decide` clears the rule or the section itself
// once answer 2 names those attempts and each of those answers has changed, and no reviewer runs again.
//
// WHY: of the 13 blocks of the first twenty process changes 11 were for a left-out attempt, and none asked for a change to the code
// (2026-12-27, 529 T08); of 95 blocked plan reviews of 2026-12-28, 54 refused nothing but answers (S2583). WHAT IS GIVEN UP, on the GM's word
// of each day: nobody judges the words written.
// So nothing else may change with them: the rule, the rest of a section whose plan was reviewed, and every answer not named, but the third
// where an attempt was left out, which holds the reasons, stand as they were judged ([`mended`]). A rule judged alone is settled by
// [`settle`], a plan review by [`settle_plan`].
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::review_record::{self, RULES, RULE_ROUNDS};
use serde_json::{json, Value};

use super::super::super::history::History;
use super::super::super::lint::task_line::line_of;
use super::super::super::questions::list_of;
use super::super::super::record::{settled, starting_record, store, Stop};
use super::super::super::rule;
use super::super::super::sections::{block_digest, blocks, digest, re, strip_archive, typo_only};
use super::super::super::status::text_of;
use super::super::super::{once, today};
use super::super::{rounds, FOUND};
use super::{answers_sha, standing};

// The criterion's id of a block for an attempt left out.
const ATTEMPTS: &str = "Attempts";
// The field of that decision: each attempt left out, and whether it asks more of the work.
pub(in crate::plan) const LEFT_OUT: &str = "left_out";
// The form of it, as the MANIFEST and a refusal give it.
pub(in crate::plan) const FORM: &str =
    "\"left_out\": [{\"attempt\": \"<its task, or its date>\", \"asks_more\": <true or false>}]";
// What a verdict must say of every other decision it refuses, as each MANIFEST and a refusal give it.
pub(in crate::plan) const MORE: &str = "`\"asks_more\": true` where something must change in what is built or decided, or in a figure that the work reports or rests on, where another rule must be named, or where something must be looked into before that can be said, and wherever what must change is no answer to a question list; `\"asks_more\": false, \"answers\": [\"Hook 3\"]` where the answers named, each by its list and number, are all that must be put right or filled in";
// The list of the six questions on a process change.
const CHANGE: &str = "Process change";
// The word by which an answer disputes its verdict.
const DISPUTED: &str = "disputed:";
// Who cleared a rule so settled.
pub(super) const SETTLER: &str = "make decide";
// The words that say of an entry that it is no earlier attempt at this trouble.
const OTHER: &str = "another trouble";

// A task, `529 T05` or `F529.T05`, or a reviewer's note as an answer names it, and a day.
static NAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bS\d+[a-z]?\b|\bF?\d{3}[ .]T\d+[a-z]?\b|\bRN-\d+\b"));
static DAY: LazyLock<Regex> = LazyLock::new(|| re(r"\b20\d\d-\d\d-\d\d\b"));
// The number that opens a question, and the words that open its answer.
static ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+)\. "));
const ANSWER: &str = "**Answer**";

// All that `of` finds in `text`, a task once, whichever way it is named.
fn all(of: &Regex, text: &str) -> BTreeSet<String> {
    let found = of.find_iter(text).map_while(Result::ok);
    found
        .map(|m| m.as_str().trim_start_matches('F').replace('.', " "))
        .collect()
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

// An answer's place: its list, and its question's number. What stands under no question is a list's 0, and what stands in no list is ""'s.
type Place = (String, usize);

// What `section` says at each place, its spaces made one. A list's second block, copied there for another task, is a list of its own.
fn answers(section: &str) -> BTreeMap<Place, String> {
    let mut out: BTreeMap<Place, String> = BTreeMap::new();
    let mut at: Place = (String::new(), 0);
    for line in strip_archive(section).lines() {
        let opened = ITEM.captures(line).ok().flatten();
        if line.starts_with('#') {
            at = (list_of(line).unwrap_or_default().to_owned(), 0);
            while !at.0.is_empty() && out.contains_key(&at) {
                at.0 += " again";
            }
        } else if let Some(found) = opened.and_then(|c| c[1].parse().ok()) {
            at.1 = if at.0.is_empty() { 0 } else { found };
        } else if line.starts_with("**") {
            at.1 = 0;
        }
        let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !words.is_empty() {
            *out.entry(at.clone()).or_default() += &format!("{words}\n");
        }
    }
    for (_, text) in out.iter_mut().filter(|((_, n), _)| *n != 0) {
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

// The answers that `decision` says are all that must change, by their places; None where it asks more of the work, or does not say so whole.
fn worded(decision: &Value) -> Option<Vec<Place>> {
    let rows = decision["answers"].as_array().filter(|r| !r.is_empty())?;
    let one = |r: &Value| {
        let (list, n) = r.as_str()?.rsplit_once(' ')?;
        Some((list.to_owned(), n.parse().ok().filter(|n| *n > 0)?))
    };
    let all: Option<Vec<Place>> = rows.iter().map(one).collect();
    all.filter(|_| decision["asks_more"] == false)
}

// What a bundle's MANIFEST asks of each decision its reviewer refuses, by which the block may be settled with no second review.
pub(in crate::plan) fn asked() -> String {
    format!("Each one ruled NOT LEGITIMATE, but `{ATTEMPTS}`, says whether it asks more of the work, or the verdict is refused: {MORE}. Where\nnone asks more, `{SETTLER}` clears the block once those answers have changed, and no reviewer reads the new words: in doubt, `true`.")
}

// What is wrong with `review` of a plan that says `text`: it blocks for an attempt left out and does not say of each whether it asks more, or
// for something else and does not say so of that, or names an answer that is not there.
pub(in crate::plan) fn fault(review: &Value, text: &str) -> Option<String> {
    let there = answers(text);
    for decision in against(review) {
        if decision["id"] == ATTEMPTS {
            if left_out(decision).is_none() {
                return Some(format!("the decision `{ATTEMPTS}` must say of each attempt left out whether it asks more of the work, a change to what is built or decided and not to the answers alone: add {FORM} to it, each attempt by its task (`S1509`, `529 T05`), or its date if it has none"));
            }
        } else if decision["asks_more"] != true
            && !worded(decision).is_some_and(|all| all.iter().all(|p| there.contains_key(p)))
        {
            let id = text_of(decision, "id").unwrap_or("?");
            return Some(format!("the decision `{id}` is NOT LEGITIMATE and must say whether it asks more of the work: {MORE}. A name there is a list's as its heading has it, and a question it holds"));
        }
    }
    None
}

// What a verdict that blocked for answers alone wants of them.
struct Wanted<'v> {
    // the attempts to be named
    names: Vec<&'v str>,
    // the answers to be changed
    places: Vec<Place>,
}

impl Wanted<'_> {
    // What was done, once it was.
    fn told(&self) -> String {
        let mut all = Vec::new();
        if !self.names.is_empty() {
            all.push(format!("answer 2 now names {}", self.names.join(", ")));
        }
        if !self.places.is_empty() {
            all.push(format!("{} changed", listed(&self.places)));
        }
        all.join("; ")
    }
}

fn listed(places: &[Place]) -> String {
    let all: Vec<String> = places.iter().map(|(l, n)| format!("{l} {n}")).collect();
    all.join(", ")
}

// What `verdict` blocked for, where that is answers alone and none asks more of the work.
fn wanted(verdict: &Value) -> Option<Wanted<'_>> {
    let (mut names, mut places) = (Vec::new(), Vec::new());
    for decision in against(verdict) {
        if decision["id"] == ATTEMPTS {
            let rows = left_out(decision).filter(|r| r.iter().all(|(_, more)| !more))?;
            names.extend(rows.iter().map(|(attempt, _)| *attempt));
        } else {
            places.extend(worded(decision)?);
        }
    }
    places.sort();
    places.dedup();
    (!names.is_empty() || !places.is_empty()).then_some(Wanted { names, places })
}

// Whether all that `verdict` blocked for is a name that the answers lack, which asks nothing more of the work.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
#[must_use]
pub fn names_alone(verdict: &Value) -> bool {
    wanted(verdict).is_some_and(|w| w.places.is_empty())
}

// Does `now` say what `was` said, but for the answers that `wanted` names? Where it wants attempts named, the second and the third on a
// process change may change too, and name what they named, in the second as earlier attempts still.
fn else_as_judged(
    wanted: &Wanted<'_>,
    was: &BTreeMap<Place, String>,
    now: &BTreeMap<Place, String>,
) -> bool {
    let of = |all: &BTreeMap<Place, String>, at| all.get(at).cloned().unwrap_or_default();
    let told = |text: &str| {
        let mut out = all(&NAME, text);
        out.extend(all(&DAY, text));
        out
    };
    let kept = |was: &str, now: &str| told(was).is_subset(&told(now));
    let mut every = was.keys().chain(now.keys());
    every.all(|at| {
        let (was, now) = (of(was, at), of(now, at));
        let named = wanted.places.contains(at);
        let open = named || !wanted.names.is_empty();
        match at.1 {
            2 if at.0 == CHANGE && open => {
                kept(&was, &now) && kept(&as_attempts(&was), &as_attempts(&now))
            }
            3 if at.0 == CHANGE && open => named || kept(&was, &now),
            _ => named || was == now,
        }
    })
}

// Do the answers in `now` mend all that `verdict`, on the text `was`, blocked for? `Ok(Some)` says what was done where they do and nothing else
// changed; `Ok(None)` is a reviewer's to judge. Of a rule judged `alone` the answers on a process change are all that is read.
//
// # Errors
// What is not mended yet.
fn mended(
    task: &str,
    verdict: &Value,
    (was, now): (&str, &str),
    alone: bool,
) -> Result<Option<String>, String> {
    let Some(wanted) = wanted(verdict) else {
        return Ok(None);
    };
    let (mut was, mut now) = (answers(was), answers(now));
    if alone {
        was.retain(|(list, _), _| list == CHANGE);
        now.retain(|(list, _), _| list == CHANGE);
    }
    // a text judged that holds no such answer has nowhere to mend it
    let second = (CHANGE.to_owned(), 2);
    let needed = (!wanted.names.is_empty()).then_some(&second);
    let mut needed = wanted.places.iter().chain(needed);
    if !needed.all(|p| was.contains_key(p) && now.contains_key(p)) {
        return Ok(None);
    }
    let said = |p: &Place| now.get(p).map_or("", String::as_str);
    if wanted.places.iter().any(|p| said(p).contains(DISPUTED)) {
        return Ok(None);
    }
    let lacks = |of: &str| -> Vec<&str> {
        let all = wanted.names.iter().copied();
        all.filter(|a| !mentions(of, a)).collect()
    };
    let missing = lacks(said(&second));
    let mut same = wanted.places.clone();
    same.retain(|p| typo_only(&was[p], said(p)));
    let mut owed = String::new();
    if !missing.is_empty() {
        owed += &format!("Name in answer 2, as earlier attempts, {}, with why each was not enough in answer 3. One that is no earlier attempt: name it there after the words `{OTHER}:`, and a reviewer judges it. ", missing.join(", "));
    }
    if !same.is_empty() {
        owed += &format!("Mend as the verdict says: {}. One that is right as it stands: say why in it after the word `{DISPUTED}`, and a reviewer judges it. ", listed(&same));
    }
    if !owed.is_empty() {
        return Err(format!("{task} was judged BLOCKED only for its answers, none of which asks more of the work. {owed}Change nothing else, and run this again: the block is then clear, with no second review"));
    }
    let whole = lacks(&as_attempts(said(&second))).is_empty();
    Ok((whole && else_as_judged(&wanted, &was, &now)).then(|| wanted.told()))
}

// What is said of `task`, cleared once `mended`.
fn done(task: &str, mended: &str) -> String {
    format!("{SETTLER}: {task} is CLEAR: it was blocked for its answers alone, none of which asks more of the work, and they are mended ({mended}), so no reviewer judges it again. A block changed beside it is still owed its own review (make plan-delta)\n")
}

fn why_of(stop: Stop) -> String {
    match stop {
        Stop::Refused(why) | Stop::Declined(why) => why,
    }
}

// The rule of `task`, judged alone and last ruled BLOCKED, cleared with no review where its `section` mends that ([`mended`]): what to say of it.
//
// # Errors
// What the answers do not mend yet, or a record that cannot be written.
pub(in crate::plan) fn settle(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let boxes = once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let field = rule::of_line(line).unwrap_or_default();
    let record = review_record::value(spec_dir).unwrap_or_default();
    // a block alone is settled: a row once cleared so keeps the decisions that refused it
    let judged = standing(&record, task)
        .filter(|l| l["verdict"] == "BLOCKED" && text_of(l, "rule") == Some(field));
    let Some(judged) = judged else {
        return Ok(None);
    };
    let sha = answers_sha(line, section);
    let was = text_of(&judged, "section").unwrap_or_default();
    let done_so = mended(task, &judged, (was, section), true)?;
    // the very answers that were judged: naming them is not what that verdict asks
    let Some(done_so) = done_so.filter(|_| text_of(&judged, "answers_sha256") != Some(&sha)) else {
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
    Ok(Some(done(task, &done_so)))
}

// Does the line of `task` name the rule that its last verdict judged? One with no row kept of it is taken to.
fn rule_stands(spec_dir: &Path, record: &Value, task: &str) -> bool {
    let rows = record[RULE_ROUNDS].as_array().into_iter().flatten();
    let last = rows.filter(|r| r["task"] == task).last();
    let boxes = once::text(&spec_dir.join("tasks.md"));
    let field = line_of(&boxes, task).and_then(rule::of_line);
    last.is_none_or(|r| r["rule"] == field.unwrap_or_default())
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
// What the answers do not mend yet, or a record that cannot be written.
pub(in crate::plan) fn settle_plan(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let record = review_record::value(spec_dir).unwrap_or_default();
    let Some((verdict, was, now, mut to)) = reviewed(spec_dir, &record, task, section) else {
        return Ok(None);
    };
    let done_so = mended(task, &verdict, (&was, &now), false)?;
    let stands = rule_stands(spec_dir, &record, task);
    let Some(done_so) = done_so.filter(|_| stands && was != now) else {
        return Ok(None);
    };
    to["decisions"] = json!([{"id": "Answers", "summary": done_so, "class": "within"}]);
    settled(spec_dir, task, &to, SETTLER).map_err(why_of)?;
    Ok(Some(done(task, &done_so)))
}

// What the next reviewer is told of `verdict` where it was so settled; "" of any other.
pub(super) fn told(verdict: &Value) -> &'static str {
    if verdict["declared"] == SETTLER {
        "It was BLOCKED for its answers alone, as below, and cleared by `make decide` once they were mended: no reviewer read the words written.\n\n"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests;
