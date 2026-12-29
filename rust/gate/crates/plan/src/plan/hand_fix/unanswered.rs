// WHICH COMMITS ARE FIXES MADE BY HAND WITH NO ANSWERS KEPT, for the two that ask: `make file-staged`, which stops on them
// (`land_filing`'s `file_staged/hand_answers.rs`), and the day's list of those that went round it (`looks/asking/strays.rs`).
//
// The answers are kept by the commit's id, and a filing that replays the commit onto another tip gives it a new one. What a pick keeps is
// the author's time and the message's first line, so a row holds both, answers for a commit of the same two, and is moved to the commit
// that was filed ([`follow`]).

use std::path::Path;

use karo_gate_core::plan::git_line;
use karo_text::regex;
use serde_json::{json, Value};

use super::{all, kept_at, put};

pub mod small;

// What a tool of the lane, or a step that has its own record, writes as a commit's subject. A tool's commit in a form not listed here is
// taken for a fix made by hand, and the filing stops on it: add its form.
const BY_TOOL: &str = r"^(eject|file-staged|chore|arbiter): |^fix-up r\d|^withdrawn as |^ticked as |^r\d+: |\brepair r\d|\bformat fix round\b|^process-looks: |^builder-steps: |\bat the md-size bar \(make file-staged, ";
// The form of `git log --name-only` that [`commits`] reads.
const FORM: &str = "--format=%x1e%H%x1f%at%x1f%s%x1f%(trailers:key=Ledger-rows,separator=%x2C)%x1f";

// A commit as the log shows it: its id, its author's time, its subject, the hand-in's trailer and its files.
struct Commit {
    id: String,
    authored: String,
    subject: String,
    handed_in: bool,
    files: Vec<String>,
}

// The commits `git log` gives for `which`, merges left out.
fn commits(root: &Path, which: &[&str]) -> Vec<Commit> {
    let mut args = vec!["log", "--no-merges", "--name-only", FORM];
    args.extend(which);
    let log = git_line(root, &args);
    let read = |entry: &str| {
        let [id, authored, subject, trailer, files] =
            entry.split('\u{1f}').collect::<Vec<_>>().try_into().ok()?;
        // git writes an empty line before a commit's files, and an empty path would pass for a page
        let files = files.lines().filter(|p| !p.is_empty()).map(str::to_owned);
        Some(Commit {
            id: id.to_owned(),
            authored: authored.to_owned(),
            subject: subject.to_owned(),
            handed_in: !trailer.trim().is_empty(),
            files: files.collect(),
        })
    };
    log.split('\u{1e}').filter_map(read).collect()
}

// Whether the kept row `row` holds the answers of `c`, by its id or by what a pick keeps of it.
fn answers_for(row: &Value, c: &Commit) -> bool {
    row["commit"] == c.id.as_str()
        || (row["authored"] == c.authored.as_str() && row["subject"] == c.subject.as_str())
}

// The commits of `which`, `git log`'s own words for them, that change a file `asked` holds of and that no hand-in, no tool of the lane and
// no answers kept under `common` account for: each its id and subject.
// PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit
#[must_use]
pub fn unanswered(
    root: &Path,
    common: &Path,
    which: &[&str],
    asked: &dyn Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let kept = all(common);
    let by_tool = regex::build(BY_TOOL).ok();
    let by_tool = |s: &str| {
        by_tool
            .as_ref()
            .is_some_and(|r| r.is_match(s).unwrap_or(false))
    };
    commits(root, which)
        .into_iter()
        .filter(|c| !c.handed_in && !by_tool(&c.subject))
        .filter(|c| c.files.iter().any(|p| asked(p)))
        .filter(|c| !kept.iter().any(|row| answers_for(row, c)))
        .map(|c| (c.id, c.subject))
        .collect()
}

// The answers kept for a commit that a filing replayed, moved to the commit it became in `from..to`. One that is in `to` itself stays.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept
pub fn follow(root: &Path, common: &Path, from: &str, to: &str) {
    let filed = commits(root, &[&format!("{from}..{to}")]);
    for mut row in all(common) {
        let old = row["commit"].as_str().unwrap_or_default().to_owned();
        let Some(new) = filed.iter().find(|c| answers_for(&row, c)) else {
            continue;
        };
        if new.id == old || git_line(root, &["merge-base", &old, to]) == old {
            continue;
        }
        row["commit"] = json!(new.id);
        if put(&kept_at(root, &new.id), &row).is_ok() {
            let _ = std::fs::remove_file(kept_at(root, &old));
        }
    }
}

#[cfg(test)]
mod tests;
