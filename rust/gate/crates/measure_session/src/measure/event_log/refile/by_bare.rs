// The re-file's BY A BARE ID rule: a line whose task is no task of its log's feature, and whose dispatch's brief names no feature (`Plan
// review T580 section`), moved to the feature that the task's id in the brief or the prompt points to.
//
// WHY. Such a brief gives the writer no feature, so it filed the dispatch's lines by feature.json's fallback, with the bare id as their
// task: one feature's plan reviews stood in the log of whichever feature was started last. Often only one feature has the id, and then
// the id alone says where the line belongs.
//
// THE RULE, its readings in order:
// - The brief names the line's own task as a whole word, and one feature alone has it.
// - The dispatch's prompt (the first record of its agent's transcript), or a scratch file the prompt names, names the task with its
//   feature (`463-t144`, `463 T144`), and one feature so named has it. This settles an id that several features have.
// - The prompt or its scratch file names the task bare, and one feature alone has it.
//
// It comes last, after the dispatcher's brief. It holds whenever the line was written, since the writer reads no other feature's tasks;
// but a line written since [`super::WRITER_SINCE`] whose brief names another feature is left by the brief rule and does not reach it. The
// task is kept and the writer's `fallback` mark dropped. A moved line's task is its new log's feature's, so a second run leaves it.

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::{Map, Value};

use super::Facts;

// The one feature line `e`'s brief or prompt places `task` in, by the readings above; None where none of them settles it. The caller's
// log's feature lacks the task, so the answer is always another.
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

// Does `text` name `task` as a whole word?
fn bare(text: &str, task: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w == task)
}

// The one feature that has `task`, none where several or none do.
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

// The prompt of line `e`'s dispatch, with the text of each scratch file it names: some prompts say only which file to judge, and the file
// names the task. None where no dispatch is on disk.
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

// The one feature that has `task` among those `text` names it with (`463-t144`, `463 T144`, `463:T144`).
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

// The text of a transcript's first record, its prompt; "" where none is read. The same reading as the guard's
// `karo_event_log::agents::prompt_text`.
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

// The answers so far, by task id: the one feature that has it, or none.
pub(super) type Known = HashMap<String, Option<String>>;
