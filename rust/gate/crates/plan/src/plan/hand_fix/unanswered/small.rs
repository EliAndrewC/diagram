// THE SMALL CHANGES THAT LANDED, and those whose filing checklist stood in place of the plan review, kept beside the fixes made by hand so that the same run judges their process rule at the first look. No
// builder waits for that verdict: the GM's limit let a small change off its review, and the rule's review had
// put the wait back.
//
// What is read is the hand-in's own commit once it is on `develop`, its task's file in it: a commit read sooner may be put onto another tip
// and get a new id.

use std::path::Path;

use l7r_gate_core::plan::git_line;
use l7r_records::features::task_file;
use serde_json::json;

use super::super::super::checklist::{judged_landed, says_small_change};
use super::super::super::rule_first::{alone::changes_process, split};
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

// The rule and the answers of the task whose file is `path`, where `c` closed it as a change to our process that no reviewer read first, and
// whether it was a filing checklist that let it off.
fn closed_by(root: &Path, c: &Commit, path: &str) -> Option<(String, String, bool)> {
    let places = closed_at(path)?;
    let text = git_line(root, &["show", &format!("{}:{path}", c.id)]);
    let was = |p: &String| git_line(root, &["show", &format!("{}^:{p}", c.id)]);
    // one closed before is only written in again, or moved
    let closed = judged_landed(&text) && places.iter().all(|p| was(p).is_empty());
    let header = task_file::split(&text).ok()?.0;
    let field = |key: &str| header.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let rule = field("rule")?;
    let ours = changes_process(&format!("[rule: {rule}]"), &text, &c.files);
    let listed = !says_small_change(&text);
    (closed && ours && !field("kind")?.contains("/map"))
        .then(|| (rule.to_owned(), split(&text).1, listed))
}

// Keep the answers of each such process change that the commits `from..to` handed in, to be judged as a hand fix's are. One kept already
// stays, with its verdict.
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
        let closed = c.files.iter().filter_map(|p| closed_by(root, &c, p));
        let (mut rules, mut answers, mut checklist) = (Vec::new(), Vec::new(), false);
        for (rule, said, listed) in closed {
            rules.push(rule);
            answers.push(said);
            checklist |= listed;
        }
        let rule = rules.join("; ");
        let row = json!({"commit": c.id, "subject": c.subject, "authored": c.authored, "kept": super::super::super::now_utc(),
            "rule": rule, "answers": format!("The rule: {rule}\n\n{}", answers.join("\n")), "small": true, "checklist": checklist});
        if !rules.is_empty() {
            put(&kept_at(root, &c.id), &row).map_err(|_| format!("{} was not kept", c.id))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
