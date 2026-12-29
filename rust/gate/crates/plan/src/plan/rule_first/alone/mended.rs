// A FINDING EARNS ANOTHER ROUND BY THE HARM IT NAMES. Of each decision a reviewer refuses it says, in the field `harm`, what would go wrong if
// the work shipped as it is, and for whom. One with no harm named is to be fixed and gone on from: the builder mends it, says how in a line of
// the section ([`MENDED`]), and `make decide` or `make plan-delta` clears the block with no second review. One with a harm gets a second look,
// at that finding alone ([`second_look`]), and past that the round arbiter (`review_round_hooks`).
//
// WHY: the GM, 2026-12-28: "fixing and moving on without another round is fine for things that are not showstopper". WHAT IS GIVEN UP: nobody
// judges the mend of a finding that named no harm.
//
// A rule judged alone is settled by [`settle`], a plan review by [`settle_plan`].
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review

use std::path::Path;

use karo_records::features::review_record::{self, RULES};
use serde_json::{json, Map, Value};

use super::super::super::history::History;
use super::super::super::lint::task_line::line_of;
use super::super::super::record::{settled, starting_record, store, Stop};
use super::super::super::rule;
use super::super::super::sections::{block_digest, blocks, digest};
use super::super::super::status::text_of;
use super::super::super::{once, second, today};
use super::super::{rounds, FOUND};
use super::{answers_sha, standing};

// What opens the line that says how a finding was mended.
const MENDED: &str = "**Mended.**";
// The criterion's id of a block for an attempt left out, and those of a block for the rule named.
const ATTEMPTS: &str = "Attempts";
const OF_RULE: [&str; 2] = ["Process rule", "No rule"];
// Who cleared a block so settled.
const SETTLER: &str = review_record::SETTLER;

// What a reviewer's MANIFEST says of the decisions it refuses.
pub(in crate::plan) const ASKED: &str = "Each one ruled NOT LEGITIMATE is one of two kinds. SHOULD NOT SHIP: add `\"harm\": \"<what would go wrong if it shipped as it is, and for whom>\"`:\na tool that answers wrongly, a fault left standing or hidden, work lost, something the GM asked for that he would not get. FIX AND GO ON: all\nelse, with no `harm`: wording, an answer or a figure put wrong that changes nothing built or decided, an attempt or a pointer left out, an edge\ncase. The builder mends it, says how in a line, and no reviewer looks again. Never put a harm on what is only words: one with a harm costs a\nsecond round.";

// The decisions of `verdict` that block.
fn against(verdict: &Value) -> impl Iterator<Item = &Value> {
    let all = verdict["decisions"].as_array().into_iter().flatten();
    all.filter(|d| d["ruling"] == "NOT LEGITIMATE")
}

// What `decision` says would go wrong, where it says so.
pub(in crate::plan) fn harm(decision: &Value) -> Option<&str> {
    text_of(decision, "harm")
        .map(str::trim)
        .filter(|h| !h.is_empty())
}

fn id_of(decision: &Value) -> &str {
    text_of(decision, "id").unwrap_or("?")
}

// Of a verdict that blocks, which findings should not ship and which are to be fixed and gone on from; "" of a clear one. The reviewer reads
// it as its verdict is kept, and so sees a harm it forgot to name.
pub(in crate::plan) fn kinds(verdict: &Value) -> String {
    let of = |ships: bool| {
        let own = against(verdict).filter(|d| harm(d).is_none() == ships);
        let ids: Vec<&str> = own.map(id_of).collect();
        if ids.is_empty() {
            "none".to_owned()
        } else {
            ids.join("; ")
        }
    };
    if against(verdict).next().is_none() {
        return String::new();
    }
    format!(
        "should not ship: {}\nfix and go on, no harm named, so no later round: {}\n",
        of(false),
        of(true)
    )
}

// Whether all that `verdict` blocked for is an earlier attempt that the answers lack, with no harm named.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
#[must_use]
pub fn names_alone(verdict: &Value) -> bool {
    against(verdict).next().is_some()
        && against(verdict).all(|d| d["id"] == ATTEMPTS && harm(d).is_none())
}

// The lines of `text` that say how a finding was mended, each whole however it is wrapped, without what opens it.
fn mends(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(said) = line.strip_prefix(MENDED) {
            out.push(said.trim().to_owned());
            open = true;
        } else if line.is_empty() || line.starts_with("**") || line.starts_with('#') {
            open = false;
        } else if let Some(last) = out.last_mut().filter(|_| open) {
            *last += &format!(" {line}");
        }
    }
    out.iter().map(|m| one_spaced(m)).collect()
}

fn one_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// Has every finding of `verdict` on the text `was` that names no harm its line in `now`? A line that `was` held already answers an earlier
// verdict. `Ok(Some)` names those mended where nothing else blocked; `Ok(None)` where a finding with a harm is a reviewer's, or none blocked.
//
// # Errors
// The findings with no line yet.
fn mended(task: &str, verdict: &Value, (was, now): (&str, &str)) -> Result<Option<String>, String> {
    let before = mends(was);
    let said: Vec<String> = mends(now)
        .into_iter()
        .filter(|m| !before.contains(m))
        .collect();
    let (serious, minor): (Vec<&Value>, Vec<&Value>) =
        against(verdict).partition(|d| harm(d).is_some());
    let told = |d: &&&Value| {
        let opens = format!("{}:", one_spaced(id_of(d)));
        let mut hows = said.iter().filter_map(|m| m.strip_prefix(&opens));
        hows.any(|how| !how.trim().is_empty())
    };
    let owed: String = minor
        .iter()
        .filter(|d| !told(d))
        .map(|d| {
            let of = |key: &str| text_of(d, key).unwrap_or_default();
            format!("\n- {}: {} {}", id_of(d), of("summary"), of("why"))
        })
        .collect();
    if !owed.is_empty() {
        return Err(format!("{task} was judged BLOCKED, and these findings name no harm, so no reviewer looks at them again. Mend each, and say how under a heading that was judged, on a line of its own, `{MENDED} <the finding's name>: <how it was mended, or why it stands>`, naming each other decision you changed with it, which nobody else reads; then run this again:{owed}"));
    }
    let ids: Vec<&str> = minor.iter().map(|d| id_of(d)).collect();
    Ok((serious.is_empty() && !ids.is_empty()).then(|| ids.join("; ")))
}

// What is said of `task`, cleared once `mended`.
fn done(task: &str, mended: &str) -> String {
    format!("{SETTLER}: {task} is CLEAR: no finding that blocked it names a harm, and each is mended ({mended}), so no reviewer judges it again, nor a decision changed beside a mend: the line that says how names each. A block that review did not judge is still owed its own (make plan-delta)\n")
}

fn why_of(stop: Stop) -> String {
    match stop {
        Stop::Refused(why) | Stop::Declined(why) => why,
    }
}

// The rule of `task`, judged alone and last ruled BLOCKED, cleared with no review where its `section` says how each finding was mended
// ([`mended`]): what to say of it. A rule named since that no finding asked for is a reviewer's.
//
// # Errors
// The findings with no line yet, or a record that cannot be written.
pub(in crate::plan) fn settle(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let boxes = once::text(&spec_dir.join("tasks.md"));
    let line = line_of(&boxes, task).unwrap_or_default();
    let field = rule::of_line(line).unwrap_or_default();
    let record = review_record::value(spec_dir).unwrap_or_default();
    let asked = |l: &Value| against(l).any(|d| OF_RULE.iter().any(|id| d["id"] == *id));
    let judged = standing(&record, task)
        .filter(|l| l["verdict"] == "BLOCKED")
        .filter(|l| text_of(l, "rule") == Some(field) || asked(l));
    let Some(judged) = judged else {
        return Ok(None);
    };
    let was = text_of(&judged, "section").unwrap_or_default();
    let Some(done_so) = mended(task, &judged, (was, section))? else {
        return Ok(None);
    };
    let (before, mut out) = starting_record(spec_dir);
    let mut row = judged.clone();
    for (key, value) in [
        ("answers_sha256", json!(answers_sha(line, section))),
        ("reviewed", json!(today())),
        ("declared", json!(SETTLER)),
        ("verdict", json!("CLEAR")),
        ("rule", json!(field)),
        ("section", json!(section)),
    ] {
        row[key] = value;
    }
    out[RULES][task] = row;
    rounds::cleared(&mut out, spec_dir, task, (SETTLER, &today()));
    store(spec_dir, &before, &out).map_err(why_of)?;
    Ok(Some(done(task, &done_so)))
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
    // what Opus found in the same text, whatever the first read said of it
    let more = second::beside(record, task);
    if row["verdict"] != "BLOCKED" && more.is_empty() {
        return None;
    }
    let whole = of_task(row) || row["verdict"] != "BLOCKED";
    let with_more = |verdict: &Value| {
        let mut out = verdict.clone();
        if let Some(all) = out["decisions"].as_array_mut() {
            all.extend(more.iter().cloned());
        }
        out
    };
    let history = History::new(&spec_dir.join("plan.md"), "HEAD");
    if whole {
        let entry = &record["tasks"][task];
        let sha = text_of(entry, "section_sha256")?;
        let was = history.section(task, sha)?;
        let to = json!({"section_sha256": digest(section.as_bytes()), FOUND: entry[FOUND]});
        return Some((with_more(entry), was, section.to_owned(), to));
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
        with_more(row),
        was,
        now,
        json!({"blocks": named, FOUND: row[FOUND]}),
    ))
}

// The plan review of `task`, whose last verdict is BLOCKED, cleared so.
//
// # Errors
// The findings with no line yet, or a record that cannot be written.
pub(in crate::plan) fn settle_plan(
    spec_dir: &Path,
    task: &str,
    section: &str,
) -> Result<Option<String>, String> {
    let record = review_record::value(spec_dir).unwrap_or_default();
    let Some((verdict, was, now, mut to)) = reviewed(spec_dir, &record, task, section) else {
        return Ok(None);
    };
    let Some(done_so) = mended(task, &verdict, (&was, &now))? else {
        return Ok(None);
    };
    to["decisions"] = json!([{"id": "Mended", "summary": done_so, "class": "within"}]);
    settled(spec_dir, task, &to, SETTLER).map_err(why_of)?;
    Ok(Some(done(task, &done_so)))
}

// What the MANIFEST of a plan review of the blocks `keys`, each with the task whose section it is read in, says where the last round of one of
// them named a harm, or Opus's read of that text did: that finding alone is judged again. "" where none did. A block that round did not judge
// is judged whole, as the rest of the MANIFEST says.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round
pub(in crate::plan) fn second_look(spec_dir: &Path, keys: &[(String, Option<String>)]) -> String {
    let record = review_record::value(spec_dir).unwrap_or_default();
    let rows = record["block_reviews"].as_array();
    let harmful = |d: &Value| harm(d).is_some();
    let (mut open, mut new): (Map<String, Value>, Vec<&str>) = (Map::new(), Vec::new());
    for (key, task) in keys {
        let holds = |r: &&Value| {
            let all = r["blocks"].as_array();
            all.is_some_and(|b| b.iter().any(|k| k == key))
        };
        let last = rows.into_iter().flatten().rev().find(holds);
        let blocked = last.filter(|r| r["verdict"] == "BLOCKED");
        let mut found: Vec<Value> = blocked.into_iter().flat_map(against).cloned().collect();
        if let Some(task) = task.as_ref().filter(|_| last.is_some()) {
            found.extend(second::beside(&record, task));
        }
        if !found.iter().any(harmful) {
            new.push(key);
        }
        for d in found.iter().filter(|d| harmful(d)) {
            open.insert(id_of(d).to_owned(), json!(harm(d)));
        }
    }
    if open.is_empty() {
        return String::new();
    }
    let asked: String = open
        .iter()
        .map(|(id, harm)| format!("- {id}: {}\n", harm.as_str().unwrap_or_default()))
        .collect();
    let rest = if new.is_empty() {
        "Rule on nothing else: no aim, no other decision, no other answer.".to_owned()
    } else {
        format!("Of the blocks judged then, rule on nothing else. These were not, so judge them whole, as the rest of this page says: {}.", new.join("; "))
    };
    format!("A SECOND LOOK, whatever else this page asks. The round before said that these should not ship, and what would go wrong:\n{asked}For each, by the same name: can that still happen, as the blocks now stand? If so it is NOT LEGITIMATE, its `harm` said again; a harm that\nthe mend itself brings is ruled on beside it. {rest}\n\n")
}

// What the next reviewer is told of `verdict` where it was so settled; "" of any other.
pub(super) fn told(verdict: &Value) -> &'static str {
    if verdict["declared"] == SETTLER {
        "It was BLOCKED for the findings below, none of which named a harm, and cleared by `make decide` once each was mended: no reviewer read the mends.\n\n"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests;
