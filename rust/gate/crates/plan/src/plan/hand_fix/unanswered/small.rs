// THE SMALL CHANGES THAT LANDED, kept beside the fixes made by hand so that the same run judges their process rule at the first look. No
// builder waits for that verdict: the GM's limit let a small change off its review, and the rule's review had put the wait back.
//
// What is read is the hand-in's own commit once it is on `develop`, its task's file in it: a commit read sooner may be put onto another tip
// and get a new id.

use std::path::Path;

use l7r_gate_core::plan::git_line;
use l7r_records::features::task_file;
use serde_json::json;

use super::super::super::checklist::says_small_change;
use super::super::super::rule_first::{alone::changes_process, split};
use super::{all, answers_for, commits, kept_at, put, Commit};

// The rule and the answers of the task whose file is `path`, where `c` closed it as a small change to our process.
fn closed_by(root: &Path, c: &Commit, path: &str) -> Option<(String, String)> {
    let at = |rev: &str| git_line(root, &["show", &format!("{rev}:{path}")]);
    path.strip_prefix("specs/closed/")?.strip_suffix(".md")?;
    let text = at(&c.id);
    // one closed before is only written in again
    let closed = says_small_change(&text) && at(&format!("{}^", c.id)).is_empty();
    let header = task_file::split(&text).ok()?.0;
    let field = |key: &str| header.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let rule = field("rule")?;
    let ours = changes_process(&format!("[rule: {rule}]"), &text, &c.files);
    (closed && ours && !field("kind")?.contains("/map")).then(|| (rule.to_owned(), split(&text).1))
}

// Keep the answers of each small process change that the commits `from..to` handed in, to be judged as a hand fix's are. One kept already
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
        let (rules, answers): (Vec<_>, Vec<_>) = closed.unzip();
        let rule = rules.join("; ");
        let row = json!({"commit": c.id, "subject": c.subject, "authored": c.authored, "kept": super::super::super::now_utc(),
            "rule": rule, "answers": format!("The rule: {rule}\n\n{}", answers.join("\n")), "small": true});
        if !rules.is_empty() {
            put(&kept_at(root, &c.id), &row).map_err(|_| format!("{} was not kept", c.id))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
