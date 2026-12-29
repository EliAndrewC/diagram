// A PLAN REVIEW'S VERDICTS, KEPT OUTSIDE GIT: one record a feature (and one for the standalone tasks), `karo-plan-reviews/<feature>.json` of
// the git common directory, which every tree of the repository reads and writes, so that recording a verdict changes no tracked file. WHY:
// the record was a checked-in file that many tasks share, and 148 of the 183 hand-in conflicts of 2026-12-24T12Z to 12-25T16Z named one.
//
// A TREE WRITES ONLY WHAT IT CHANGED ([`store`]): the record as it stands is read again under a lock and takes the keys the caller
// changed, so of two builders recording at once neither loses the other's. AN ENTRY REPLACED OR TAKEN OUT IS KEPT under `earlier`, a
// replaced one where its digest is another text's: two trees can hold different texts of one block, and a verdict on the one leaves the other's standing. The reader
// takes the entry at its own plan's digest (the plan crate's `status/kept.rs`).
//
// Outside a repository there is no common directory: the file beside the plan is the record.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

// The record's directory in the git common directory.
pub const DIR: &str = "karo-plan-reviews";
// The record's name where there is no repository, beside the plan.
pub const FILE: &str = "plan-review.json";
// The replaced entries, by map and key, each a list.
pub const EARLIER: &str = "earlier";
// The map of the process rules judged of tasks that no plan review reads.
pub const RULES: &str = "process_rules";
// The maps written key by key, and the field an entry of each keeps its text's digest in.
pub const KEYED: &[(&str, &str)] = &[
    ("blocks", "sha256"),
    ("tasks", "section_sha256"),
    (RULES, "answers_sha256"),
    (SECONDS, "answers_sha256"),
    (PLAN_SECONDS, "section_sha256"),
];
// The second verdicts on a process rule, by task: one change in five is read by Opus too, on the answers that the first read judged.
pub const SECONDS: &str = "second_reads";
// The agent that reviews the plan section of one task. A feature's plan, a landed change and a batch are `spec-fidelity`'s.
pub const PLAN_REVIEW: &str = "plan-review";
// The second verdicts on a task's section, by task: one in ten is read by Opus too, until enough are kept.
pub const PLAN_SECONDS: &str = "second_plan_reads";
// The agent that judges a process rule, apart from the plan's reviewer.
pub const RULE_CHECK: &str = "rule-check";
// The log of the verdicts on a process rule, a row a task and verdict: what a later verdict on the same answers would have replaced.
pub const RULE_ROUNDS: &str = "rule_rounds";
// The names a moved task had before, oldest first, as `9001 T05` or `S12`, in each verdict on its process rule.
pub const MOVED_FROM: &str = "moved_from";
// Who writes a clear row of its own: the round arbiter, whose accept ends the rounds before it.
pub const ARBITER: &str = "round-arbiter";
// Who clears a block whose findings named no harm, once each is mended: no review, so no round of any count.
pub const SETTLER: &str = "make decide";
// What a row of [`RULE_ROUNDS`] holds where the rule was judged alone, with no plan review.
pub const ALONE: &str = "alone";
// How the dispatch on a rule alone names itself, after its task: `make decide` writes it, and the review-round guard counts by it.
pub const ALONE_ASKED: &str = "(its process rule alone";
// What follows the task in the round trigger of such a review: `S1154-rule`.
pub const RULE_SUBJECT: &str = "-rule";
// The logs, each row kept.
const LOGS: [&str; 2] = ["block_reviews", RULE_ROUNDS];
// The fields of a round that say which review wrote it, by its agent's id, and which text it judged, one digest of its blocks.
pub const REVIEWER: &str = "reviewer";
pub const TEXT: &str = "text_sha256";
// A writer holds the lock for one read and one write, so a wait this long is a hung holder.
// PROCESS: GUESS
const WAIT: f64 = 30.0;

// Where feature directory `dir`'s record stands.
#[must_use]
pub fn path(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    karo_text::layout::common_dir(dir).map_or_else(
        || dir.join(FILE),
        |common| common.join(DIR).join(format!("{name}.json")),
    )
}

// The record's text, or None where the feature has none.
#[must_use]
pub fn text(dir: &Path) -> Option<String> {
    std::fs::read_to_string(path(dir)).ok()
}

// The record parsed, or None where there is none or it is no JSON.
#[must_use]
pub fn value(dir: &Path) -> Option<Value> {
    serde_json::from_str(&text(dir)?).ok()
}

// The rounds that `task`'s process rule, judged alone, has had in `record` since the round arbiter last accepted it, oldest first. One verdict
// recorded twice stands as two rows alike but for the day, and is one round.
#[must_use]
pub fn alone_rounds<'v>(record: &'v Value, task: &str) -> Vec<&'v Value> {
    let all = record.get(RULE_ROUNDS).and_then(Value::as_array);
    let own = all.into_iter().flatten().filter(|r| r["task"] == task);
    let mut out: Vec<&Value> = Vec::new();
    for row in own {
        let alike = |r: &&Value| {
            let same = |key: &str| r[key] == row[key];
            same("by") && same("answers_sha256") && same("blocked")
        };
        if row["by"] == ARBITER {
            out.clear();
        } else if row[ALONE] == true && !out.last().is_some_and(alike) {
            out.push(row);
        }
    }
    out
}

// What changed from `was`, the record as the caller read it, to `now`, written into the record as it stands.
//
// # Errors
//
// The record is not a JSON object, its lock is not got, or it cannot be written; nothing is written then.
pub fn store(dir: &Path, was: &Value, now: &Value) -> Result<(), String> {
    let to = path(dir);
    let said = |why: String| format!("{}: {why}", to.display());
    if to == dir.join(FILE) {
        return std::fs::write(&to, printed(now)).map_err(|e| said(e.to_string()));
    }
    let lock = karo_os::tool::flock_within(&to.with_extension("lock"), WAIT)
        .map_err(|e| said(e.to_string()))?
        .ok_or_else(|| said(format!("its lock was held for {WAIT} s")))?;
    let written = written(dir, &to, was, now).map_err(said);
    karo_os::tool::flock_released(&lock);
    written
}

// [`store`] under its lock, through a file beside the record.
fn written(dir: &Path, to: &Path, was: &Value, now: &Value) -> Result<(), String> {
    let mut stands = match text(dir) {
        Some(text) => serde_json::from_str::<Value>(&text)
            .ok()
            .filter(Value::is_object)
            .ok_or("the record is not a JSON object, so it is left as it is")?,
        None => json!({}),
    };
    changed(&mut stands, was, now);
    let beside = to.with_extension("tmp");
    std::fs::write(&beside, printed(&stands))
        .and_then(|()| std::fs::rename(&beside, to))
        .map_err(|e| e.to_string())
}

fn printed(record: &Value) -> String {
    format!("{record:#}\n")
}

fn object(v: &Value, key: &str) -> Map<String, Value> {
    v.get(key)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

// `stands` with each change from `was` to `now` made in it: the maps of [`KEYED`] by key, the rounds by row, any other field whole.
fn changed(stands: &mut Value, was: &Value, now: &Value) {
    let of = |v: &Value| v.as_object().cloned().unwrap_or_default();
    let (before, after) = (of(was), of(now));
    let apart = |k: &str| LOGS.contains(&k) || KEYED.iter().any(|(map, _)| *map == k);
    for (key, value) in after.iter().filter(|(k, _)| !apart(k)) {
        if before.get(key) != Some(value) {
            stands[key.as_str()] = value.clone();
        }
    }
    if let Some(all) = stands.as_object_mut() {
        all.retain(|k, _| apart(k) || !before.contains_key(k) || after.contains_key(k));
    }
    for &(map, field) in KEYED {
        let (old, new) = (object(was, map), object(now, map));
        for (key, entry) in new.iter().filter(|(k, e)| old.get(*k) != Some(*e)) {
            put(stands, (map, field), key, entry);
        }
        for key in old.keys().filter(|k| !new.contains_key(*k)) {
            drop_kept(stands, (map, field), key);
        }
    }
    for log in LOGS {
        logged(stands, was, now, log);
    }
}

// The rows of `log` that `now` holds past those of `was`, put into `stands`.
fn logged(stands: &mut Value, was: &Value, now: &Value, log: &str) {
    let rows = |v: &Value| {
        let all = v.get(log).and_then(Value::as_array).cloned();
        all.unwrap_or_default()
    };
    // the rounds are a log: a row past those the caller read is its own, the same words twice being two rounds
    // but where one review wrote both
    let own: Vec<Value> = rows(now).into_iter().skip(rows(was).len()).collect();
    if !own.is_empty() {
        let mut all = rows(stands);
        for row in own {
            put_round(&mut all, row);
        }
        stands[log] = Value::Array(all);
    }
}

// `row` among the rounds `all`: in the place of the one the same review wrote on the same text, as when a reviewer records its verdict
// again to correct it, else a round of its own. A row that names no review is always its own.
fn put_round(all: &mut Vec<Value>, row: Value) {
    let of = |r: &Value| Some((r.get(REVIEWER)?.clone(), r.get(TEXT)?.clone()));
    let before = of(&row).and_then(|it| all.iter().position(|r| of(r).as_ref() == Some(&it)));
    match before {
        Some(at) => all[at] = row,
        None => all.push(row),
    }
}

// `entry` as `record[map][key]`; the entry it replaces kept under [`EARLIER`] where it is on another text, and one kept there on this text
// dropped, since this verdict replaces it.
fn put(record: &mut Value, (map, field): (&str, &str), key: &str, entry: &Value) {
    let digest = |e: &Value| e.get(field).cloned();
    let was = object(record, map).get(key).cloned();
    let mut kept: Vec<Value> = earlier(record, map, key).to_vec();
    let held = !kept.is_empty();
    kept.extend(was.filter(|w| digest(w).is_some()));
    kept.retain(|e| digest(e) != digest(entry));
    if held || !kept.is_empty() {
        record[EARLIER][map][key] = Value::Array(kept);
    }
    record[map][key] = entry.clone();
}

// `record[map][key]` taken out, and kept under [`EARLIER`]: a block one tree's plan no longer has may stand in another's.
fn drop_kept(record: &mut Value, (map, field): (&str, &str), key: &str) {
    let taken = record.get_mut(map).and_then(Value::as_object_mut);
    let Some(was) = taken.and_then(|m| m.shift_remove(key)) else {
        return;
    };
    let mut kept: Vec<Value> = earlier(record, map, key).to_vec();
    kept.retain(|e| e.get(field) != was.get(field));
    kept.push(was);
    record[EARLIER][map][key] = Value::Array(kept);
}

// The replaced entries of `record[map][key]`, the oldest first.
#[must_use]
pub fn earlier<'v>(record: &'v Value, map: &str, key: &str) -> &'v [Value] {
    record
        .get(EARLIER)
        .and_then(|e| e.get(map)?.get(key)?.as_array())
        .map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests;
