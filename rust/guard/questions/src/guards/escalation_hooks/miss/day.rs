// The end of a day's answers to the GM's corrections (`make question-day`), run by the lane's runner once its helper has ended. A
// correction nobody answered files its task by itself, and one page says what became of each. The page is made from the record and never by
// the helper, so what the helper left or answered wrongly is on it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::owed_due::stamp;
use serde_json::{json, Value};

use super::super::owed::{dir, no, now, ok, record, rows, write_rows};
use super::{file, file_task, given_of, told, DAY, LISTS};

// How long a correction may stand unanswered before it files its own task, in days.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
const LEFT_DAYS: u64 = 2;

// The pages' folder, and in it the name of the page the session was not told of yet.
fn pages(common: &Path) -> PathBuf {
    common.join("karo-question-misses")
}

const UNSAID: &str = "unsaid";

fn is(row: &Value, state: &str) -> bool {
    field(row, "state") == state
}

// Files one task for every row of `all` left open too long, and answers them with it. One and not one a row: a helper that failed for two
// days would leave dozens. What the filing said, where there was one.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
fn file_left(clone: &Path, all: &mut [Value]) -> Option<String> {
    let before = stamp(now().saturating_sub(LEFT_DAYS * DAY));
    let left = |r: &Value| is(r, "open") && field(r, "utc") < before.as_str();
    let left: Vec<usize> = (0..all.len()).filter(|&i| left(&all[i])).collect();
    if left.is_empty() {
        return None;
    }
    let ids: Vec<String> = left.iter().map(|i| format!("#{}", i + 1)).collect();
    let ids = ids.join(", ");
    let title = format!("the GM's corrections {ids}, by make question-misses, were given no question of {LISTS}/ in {LEFT_DAYS} days: name the question that should have caught each, and add or reword what the lists lack");
    match file_task(clone, &title, "the rows it names, all of them read") {
        Ok(task) => {
            for i in left {
                all[i]["state"] = json!("task");
                all[i]["task"] = json!(task);
                all[i]["answered"] = json!(stamp(now()));
            }
            Some(format!("{ids} stood unanswered for {LEFT_DAYS} days: {task} is filed for them"))
        }
        Err(why) => Some(format!("{ids} stood unanswered for {LEFT_DAYS} days and their task could not be filed, so they stay open: {why}")),
    }
}

// The page: what was answered from `since` on, those of one cause together, what is still open, and `notes` at its head.
fn page(all: &[Value], since: &str, notes: &[String]) -> String {
    let rows = || (1usize..).zip(all);
    let new = |r: &Value| field(r, "answered") >= since;
    let mut out = format!("# The GM's corrections, answered from {since} on\n");
    for note in notes {
        let _ = write!(out, "\n{note}\n");
    }
    out.push_str("\n## The question that should have caught it, or its task\n\n");
    for (id, r) in rows().filter(|(_, r)| is(r, "named") || is(r, "task")) {
        let to = id.to_string();
        let same = |(_, j): &(usize, &Value)| is(j, "joined") && field(j, "to") == to;
        let same: Vec<_> = rows().filter(same).filter(|(_, j)| new(j)).collect();
        if !new(r) && same.is_empty() {
            continue;
        }
        let _ = writeln!(out, "- {}\n  -{}", told(id, r), given_of(r));
        for (j, row) in same {
            let _ = writeln!(out, "  - the same cause: {}", told(j, row));
        }
    }
    out.push_str("\n## Held to correct nothing: is that so?\n\n");
    for (id, r) in rows().filter(|(_, r)| is(r, "none") && new(r)) {
        let _ = writeln!(out, "- {}\n  -{}", told(id, r), given_of(r));
    }
    out.push_str("\n## Still open\n\n");
    for (id, r) in rows().filter(|(_, r)| is(r, "open")) {
        let _ = writeln!(out, "- {}", told(id, r));
    }
    out
}

// `make question-day`: the rows left too long filed, and the page of what was answered from `since` on written. `failed` says why the
// helper gave no whole answer, where it gave none.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(super) fn close(clone: &Path, since: &str, failed: &str) -> Reply {
    let refused = |why: &str| no(&format!("make question-day: {why}"));
    if karo_os::iso::parse(since).is_none() {
        return refused(&format!(
            "SINCE=\"{since}\" is no time, as 2026-12-26T02:00:00Z"
        ));
    }
    let mut all = rows(&file(clone));
    let mut notes = Vec::new();
    if !failed.is_empty() {
        notes.push(format!(
            "The helper did not finish: {failed}. What it left open is taken up the next day."
        ));
    }
    if let Some(filed) = file_left(clone, &mut all) {
        record("escalation", "answered", &filed, "question-unnamed");
        notes.push(filed);
        if !write_rows(&file(clone), &all) {
            return refused("the record could not be written");
        }
    }
    let common = dir(clone);
    let at = pages(&common).join(format!("{}.md", stamp(now()).replace(':', "")));
    let put = |path: &Path, text: &str| karo_os::file_swap::put(path, text.as_bytes()).is_ok();
    let made = std::fs::create_dir_all(pages(&common)).is_ok();
    let shown = at.display().to_string();
    if !(made && put(&at, &page(&all, since, &notes)) && put(&pages(&common).join(UNSAID), &shown))
    {
        return refused(&format!("{shown} could not be written"));
    }
    ok(shown)
}

// The line that gives the session the page it was not told of yet, once.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
pub(crate) fn page_said(common: &Path) -> Option<String> {
    let mark = pages(common).join(UNSAID);
    let page = std::fs::read_to_string(&mark).ok()?;
    std::fs::remove_file(&mark).ok()?;
    Some(format!("What the GM corrected of late, and the question of our lists that each is answered with: {page}\nRead it once. An answer that is wrong: file the task that puts it right. Say nothing of this to him."))
}
