//! The re-file's BY A BARE ID rule (feature 471 T23): a line whose task is no task of its log's feature, of a dispatch whose brief
//! names that task bare (`Plan review T580 section`), moved to the one feature other than its log's that has the task.
//!
//! WHY. A brief naming a task but no feature number gives the writer no feature, so it filed the dispatch's lines by feature.json's
//! fallback, the bare id as their task: after the lane's repair rule, `make events-refile DRY=1` on 2026-12-02 still left 461's log
//! 462's T580, T568, T575, T584 and T567 (40 lines of `Plan review T<n>` dispatches) and 464's log 462's T621 (13 lines of
//! `Arbiter: T621 red twice`), each id one 462 alone has (method: each left line's agent joined to its meta description, the id
//! looked up in every `specs/*/tasks*.md`). An id several other features have (`T144`: 8) names none and is left.
//!
//! THE RULE. It holds whenever the line was written - the writer reads no other feature's tasks - but for a line written before 451
//! T56's writer only after the task-id and fallback rules place nothing. The brief must name the line's own task as a whole word;
//! the task is kept, the writer's `fallback` mark dropped. Idempotent: a moved line's task is its new log's feature's.
//!
//! BY ITS PROMPT (471 T25). Where several features have the id, the dispatch's prompt (the first record of its agent's transcript)
//! may name it with its feature (`ask:463-t144-land-ledger`, `463 T121's parked-clone refusal`, `470 T48 (commit ...)`): the one
//! feature so named that has the id takes the line. WHY: `Carry out the T144 ledger ruling` and `Arbiter: T144 land ledger refusal`
//! left 231 lines in `_unassigned` (8 features have a T144) and 475's log held `message-check T121's ...` and `Measure coverage peaks
//! after T48` (`make events-refile DRY=1` on the mirror's logs, 2026-12-03, each left line's agent joined to its meta and prompt).

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::{Map, Value};

use super::Facts;

/// The one feature that has `task` - the caller's log's feature lacks it - where line `e`'s brief names that task bare; else the one
/// its dispatch's prompt (and the scratch files it names) names it with; else, where that prompt names it bare, the one feature that
/// has it (471 T26). None otherwise.
pub(super) fn place(facts: &mut Facts, task: &str, e: &Map<String, Value>) -> Option<String> {
    let brief = facts.brief(e);
    if let Some(one) = Some(())
        .filter(|()| bare(&brief, task))
        .and_then(|()| only(facts, task))
    {
        return Some(one);
    }
    let text = told(facts, e)?;
    by_prompt(facts, task, &text).or_else(|| {
        Some(())
            .filter(|()| bare(&text, task))
            .and_then(|()| only(facts, task))
    })
}

/// Does `text` name `task` as a whole word?
fn bare(text: &str, task: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w == task)
}

/// The one feature that has `task`, none where several or none do; every one is another than the caller's log's, which lacks it.
fn only(facts: &mut Facts, task: &str) -> Option<String> {
    if let Some(known) = facts.bare.get(task) {
        return known.clone();
    }
    let specs = facts.specs.clone();
    let having: Vec<&String> = specs
        .iter()
        .filter(|f| facts.has(f, task))
        .take(2)
        .collect();
    let one = match having[..] {
        [f] => Some(f.clone()),
        _ => None,
    };
    facts.bare.insert(task.to_owned(), one.clone());
    one
}

/// The prompt of line `e`'s dispatch, each scratch file it names appended (471 T26: `message-check T129's rewording` was told only
/// `Judge the two guard messages in <scratchpad>/msg-t129.md`, whose text names `463 T129`); None where no dispatch is on disk.
fn told(facts: &mut Facts, e: &Map<String, Value>) -> Option<String> {
    let (_, aid) = facts.dispatch(e);
    if aid.is_empty() {
        return None;
    }
    let sid = super::text_m(e, "sid");
    let dir = facts
        .subagents
        .entry(sid.clone())
        .or_insert_with(|| super::by_builder::subagents(&facts.projects, &sid))
        .clone()?;
    let mut text = prompt(&dir.join(format!("agent-{aid}.jsonl")));
    let files: Vec<String> = super::re(r"(/[\w./-]*/scratchpad/[\w./-]+\.(?:md|txt))")
        .captures_iter(&text)
        .map_while(std::result::Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    for f in files {
        text.push('\n');
        text.push_str(&std::fs::read_to_string(f).unwrap_or_default());
    }
    Some(text)
}

/// The one feature that has `task` among those `text` names it with (`463-t144`, `463 T144`, `463:T144`).
fn by_prompt(facts: &mut Facts, task: &str, text: &str) -> Option<String> {
    let pattern = super::re(&format!(
        r"(?i)\b(\d{{3}})[- :]{}\b",
        fancy_regex::escape(task)
    ));
    let numbers: BTreeSet<String> = pattern
        .captures_iter(text)
        .map_while(std::result::Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    let features: Vec<String> = numbers.iter().filter_map(|n| facts.named(n)).collect();
    let mut named = features.into_iter().filter(|f| facts.has(f, task));
    match (named.next(), named.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

/// The text of a transcript's first record, its prompt; "" where none is read. The reading of `set_down_hooks`'s `prompt_text`,
/// which the guard keeps private: copied, not shared, so this measure needs no guard edit.
fn prompt(transcript: &Path) -> String {
    let mut first = String::new();
    if let Ok(file) = std::fs::File::open(transcript) {
        let _ = BufReader::new(file).read_line(&mut first);
    }
    let record: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
    let content = &record["message"]["content"];
    content
        .as_str()
        .or_else(|| content.as_array()?.iter().find_map(|b| b["text"].as_str()))
        .unwrap_or_default()
        .to_owned()
}

/// The answers so far, by task id: the one feature that has it, or none.
pub(super) type Known = HashMap<String, Option<String>>;
