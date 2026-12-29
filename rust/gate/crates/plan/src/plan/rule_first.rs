// THE REVIEWER FINDS THE PROCESS RULE FIRST. A plan reviewer who reads which rule a task names, and what it says was tried before, tends
// to agree with it. So the bundle of a tooling task is split: what the task named and answered stands in a file of its own, [`LAST`], and is
// taken out of every other file ([`hidden`], [`split`]). The reviewer finds the rule, runs its history and searches the histories, writes
// down what it found, and only then opens that file and compares. Its verdict must hold those three findings ([`findings`]).
//
// What it judges by is the decision's own criterion ([`CRITERION`]), put in the bundle.
//
// The cards and histories it searches are the tree's, or a copy in the bundle where this same change wrote in them (`cut.rs`): its
// entry and its words on a card are the task's answer in another place. Work that has no plan review: `alone.rs`.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::plan_text::leading_tasks;
use serde_json::{json, Value};

use super::approach::tooling_line;
use super::lint::task_line::line_of;
use super::questions::CHANGE;
use super::record::Stop;
use super::rule::{self, Said};
use super::sections::re;

pub(super) mod alone;
pub(super) mod bundle;
pub(super) mod cut;
pub(super) mod rounds;

// The bundle's file that is opened last.
pub(super) const LAST: &str = "open-last.md";
// The bundle's file that holds the criterion.
pub(super) const CRITERION: &str = "rule-check.md";
// The verdict's field that holds what the reviewer found by itself.
pub(super) const FOUND: &str = "process_rule";

// A rule named with its way, `changes A_RULE.of_it`, in backticks or not.
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(serves|changes|adds) (`?[A-Z][A-Z0-9_]*\.[a-z][a-z0-9_]*`?)"));
// The task's fields that name its rule, on its line and in its file's header.
static FIELD: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m) ?\[rule(?:-confirmed)?: [^\]]*\]|^rule(?:-confirmed)?: .*\n?"));

// Whether a task's `line` is one whose process rule is judged: tooling work, or any other that names a rule.
pub(super) fn judged(line: &str) -> bool {
    tooling_line(line)
        || matches!(
            rule::of_line(line).map(rule::read),
            Some(Ok(Said::Rules(_)))
        )
}

// The tasks of `headings`, a block's or a section's each, whose rule is judged, each once with its line of `tasks`.
pub(super) fn tasks<'h>(
    tasks: &str,
    headings: impl Iterator<Item = &'h str>,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for heading in headings {
        for task in leading_tasks(heading.trim_start_matches('#').trim()) {
            let line = line_of(tasks, task).filter(|l| judged(l));
            if let Some(line) = line.filter(|_| out.iter().all(|(t, _)| t != task)) {
                out.push((task.to_owned(), line.to_owned()));
            }
        }
    }
    out
}

// `text` with the rule its task named taken out: the fields, and each marker's rule.
pub(super) fn hidden(text: &str) -> String {
    let bare = FIELD.replace_all(text, "");
    let said = format!("$1 [a rule: {LAST}]");
    MARKER.replace_all(&bare, said.as_str()).into_owned()
}

// The rules that the markers of `text` name.
pub(super) fn marked(text: &str) -> BTreeSet<String> {
    let all = MARKER.captures_iter(text).map_while(Result::ok);
    all.map(|c| c[2].trim_matches('`').to_owned()).collect()
}

// `text` less its answers to the questions on a process change, each block's heading left with a pointer, and those blocks.
pub(super) fn split(text: &str) -> (String, String) {
    let (mut kept, mut taken) = (String::new(), String::new());
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with('#') {
            inside = line.contains(" Questions: ") && line.contains(CHANGE.page());
            if inside {
                kept += &format!("{}\n\n(Its answers: `{LAST}`.)\n\n", line.trim_end());
            }
        }
        if inside { &mut taken } else { &mut kept }.push_str(line);
    }
    (kept, taken)
}

// The form of the verdict's field for `tasks`, as the MANIFEST and a refusal give it.
pub(super) fn form(tasks: &[(String, String)]) -> String {
    let rows: Vec<String> = tasks
        .iter()
        .map(|(t, _)| format!("{{\"task\": \"{t}\", \"rule\": \"<IDENT>.<rule>, or none: <why>\", \"searched\": [\"<each search's words>\"], \"attempts\": [\"<each earlier attempt found, by its task or date>\"]}}"))
        .collect();
    format!("\"{FOUND}\": [{}]", rows.join(", "))
}

// Does a card of the commit `base` hold every rule of `said`? The reviewer searches the cards as they stood before the change, so it may
// find a rule that the change renames or takes out.
fn stood(tree: &Path, base: &str, said: &Said) -> bool {
    let Said::Rules(named) = said else {
        return false;
    };
    named.iter().all(|n| {
        let text = cut::at(tree, base, &rule::card_path(&n.ident)).unwrap_or_default();
        rule::card(&text).iter().any(|(name, _)| *name == n.rule)
    })
}

// What is wrong with the `row` a verdict holds of one task, None where it is whole. No attempt found is an answer; no list of them is none.
fn fault(tree: &Path, base: &str, row: &Value) -> Option<String> {
    let words = |key: &str| {
        let list = row.get(key)?.as_array()?;
        let said = |v: &Value| v.as_str().is_some_and(|s| !s.trim().is_empty());
        list.iter().all(said).then_some(list.len())
    };
    let named = row.get("rule").and_then(Value::as_str).unwrap_or_default();
    let ways = ["serves ", "changes "];
    let named = ways
        .iter()
        .find_map(|w| named.strip_prefix(w))
        .unwrap_or(named);
    // a rule is held to a card by the same reading as a task's own field, whether or not the reviewer wrote its way
    let said = if named.trim_start().starts_with("none") {
        rule::read(named)
    } else {
        rule::read(&format!("serves {named}"))
    };
    match said {
        Err(why) => return Some(format!("the rule it found: {why}")),
        Ok(said) => {
            if let Some(why) = rule::unknown(tree, &said).filter(|_| !stood(tree, base, &said)) {
                return Some(format!("the rule it found: {why}"));
            }
        }
    }
    if words("searched").is_none_or(|n| n == 0) {
        return Some("the words it searched the histories for".to_owned());
    }
    words("attempts")
        .is_none()
        .then(|| "the earlier attempts it found, `[]` for none".to_owned())
}

// What `review`, a verdict on `tasks` in `tree`, says the reviewer found by itself before it opened the task's answers: a row a task. None
// where no task's rule is judged. `base` is the commit the change was made on.
//
// # Errors
// A finding left out, which means a search left out.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.verdict_shows_the_search
pub(super) fn findings(
    tree: &Path,
    base: &str,
    review: &Value,
    tasks: &[(String, String)],
) -> Result<Option<Value>, Stop> {
    let mut rows = Vec::new();
    for (task, _) in tasks {
        let all = review.get(FOUND).and_then(Value::as_array);
        let row = all.and_then(|a| a.iter().find(|r| r.get("task") == Some(&json!(task))));
        let why = row.map_or_else(
            || Some("no row of it".to_owned()),
            |row| fault(tree, base, row),
        );
        if let Some(why) = why {
            return Err(Stop::Refused(format!("{task}'s process rule: the verdict lacks what the reviewer found by itself ({why}). Search first, as the bundle's MANIFEST says, then add {}", form(tasks))));
        }
        rows.extend(row.cloned());
    }
    Ok((!rows.is_empty()).then_some(Value::Array(rows)))
}

#[cfg(test)]
pub(in crate::plan) mod tests;
