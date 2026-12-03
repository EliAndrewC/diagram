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

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::Facts;

/// The one feature that has `task` - the caller's log's feature lacks it - where line `e`'s brief names that task bare; None otherwise.
pub(super) fn place(facts: &mut Facts, task: &str, e: &Map<String, Value>) -> Option<String> {
    let brief = facts.brief(e);
    if !brief
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w == task)
    {
        return None;
    }
    // every feature that has it is another than the log's: the caller asks only of a task its log's feature lacks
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

/// The answers so far, by task id: the one feature that has it, or none.
pub(super) type Known = HashMap<String, Option<String>>;
