// THE SMALL CHANGES THAT LANDED AND CHANGE A PROCESS RULE, and those whose filing checklist stood in place of the plan review, kept beside the
// fixes made by hand so that the same run judges their rule at the first look. No builder waits for that verdict: the GM's limit let a small
// change off its review, and the rule's review had put the wait back. One that changes no rule is judged by nobody, at the GM's word: its
// field changes and adds none, and its commit touches no card, since a field that says `serves` stood over a changed card in 25 of 137.
//
// What is read is the hand-in's own commit once it is on `develop`, its task's file in it: a commit read sooner may be put onto another tip
// and get a new id.

use std::path::Path;

use karo_gate_core::plan::git_line;
use karo_records::features::task_file;
use serde_json::json;

use super::super::super::checklist::{judged_landed, says_small_change};
use super::super::super::questions::{is_speed_up, should::sum_of};
use super::super::super::rule::{alters, is_card};
use super::super::super::rule_first::split;
use super::super::{passed_over, PASSED_OVER};
use super::{all, answers_for, commits, kept_at, put, Commit};

// Where the closed task file `path` may have stood closed before a commit: there, and for a feature's task under the other of `specs/open/`
// and `specs/closed/` too, since the hand-in that closes a feature moves all its closed tasks. None where `path` is no closed task's.
fn closed_at(path: &str) -> Option<Vec<String>> {
    let (stage, rest) = path.strip_prefix("specs/")?.split_once('/')?;
    rest.strip_suffix(".md")?;
    if rest.starts_with("features/") {
        let both = ["open", "closed"].map(|s| format!("specs/{s}/{rest}"));
        return rest.contains("/tasks/closed/").then(|| both.into());
    }
    (stage == "closed").then(|| vec![path.to_owned()])
}

// What is judged of a task that a commit closed with no reviewer.
struct Closed {
    // its process rule and the answers on it
    rule: String,
    answers: String,
    // whether it was a filing checklist that let it off
    listed: bool,
    // a speed-up's sum with its task's id, "" for any other
    sum: String,
}

// What is judged of the task whose file is `path`, where `c` closed it, no reviewer read it first and it changes a process rule: that rule,
// and a speed-up's sum.
fn closed_by(root: &Path, c: &Commit, path: &str) -> Option<Closed> {
    let places = closed_at(path)?;
    let text = git_line(root, &["show", &format!("{}:{path}", c.id)]);
    let was = |p: &String| git_line(root, &["show", &format!("{}^:{p}", c.id)]);
    // one closed before is only written in again, or moved
    let closed = judged_landed(&text) && places.iter().all(|p| was(p).is_empty());
    let header = task_file::split(&text).ok()?.0;
    let field = |key: &str| header.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let rule = field("rule").unwrap_or_default();
    let mapped = field("kind").is_none_or(|k| k.contains("/map"));
    let ours = !mapped && !rule.is_empty() && (alters(rule) || c.files.iter().any(|p| is_card(p)));
    if !closed || !ours {
        return None;
    }
    let sum = if field("type").is_some_and(is_speed_up) {
        let said = sum_of(&text);
        format!(
            "{}: {}",
            field("id")?,
            if said.is_empty() { "none given" } else { said }
        )
    } else {
        String::new()
    };
    Some(Closed {
        rule: rule.to_owned(),
        answers: split(&text).1,
        listed: !says_small_change(&text),
        sum,
    })
}

// Keep the answers of each such change, with its sum where it is a speed-up, that the commits `from..to` handed in, to be judged as a hand
// fix's are. One kept already stays, with its verdict.
//
// # Errors
// A row that could not be written.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
pub fn keep_landed(root: &Path, common: &Path, from: &str, to: &str) -> Result<(), String> {
    let had = all(common);
    for c in commits(root, &[&format!("{from}..{to}")]) {
        if !c.handed_in || had.iter().any(|row| answers_for(row, &c)) {
            continue;
        }
        let closed: Vec<Closed> = (c.files.iter())
            .filter_map(|p| closed_by(root, &c, p))
            .collect();
        if closed.is_empty() {
            continue;
        }
        let of = |part: fn(&Closed) -> &str, by: &str| {
            let said = closed.iter().map(part).filter(|s| !s.is_empty());
            said.collect::<Vec<_>>().join(by)
        };
        let rule = of(|c| &c.rule, "; ");
        let answers = of(|c| &c.answers, "\n");
        let checklist = closed.iter().any(|c| c.listed);
        let row = json!({"commit": c.id, "subject": c.subject, "authored": c.authored, "kept": super::super::super::now_utc(),
            "rule": rule, "answers": format!("The rule: {rule}\n\n{answers}"), "small": true, "checklist": checklist, "sum": of(|c| &c.sum, "\n\n"), PASSED_OVER: passed_over(root, &c.subject)});
        put(&kept_at(root, &c.id), &row).map_err(|_| format!("{} was not kept", c.id))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
