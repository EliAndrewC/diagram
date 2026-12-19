// THE ROUNDS BEFORE (467 T15): a plan review's bundle names every round its tasks' blocks have had. WHY: T87's section went five MODE 4
// rounds on 2026-11-21 and each round's `earlier.md` said "every block here is new" - the section a round judged was never committed,
// so its text was found nowhere, and the record's rounds were not shown at all - though rounds 1 to 4 had judged it (found by T87's
// third builder, `.git/l7r-handoffs/T87-b2.md`). The reviewer now reads each round's verdict and the narrowings it ruled on, oldest
// first, from `plan-review.json`'s block reviews, whether or not any earlier text is kept.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::super::sections::re;
use super::super::status::text_of;

// A block key's task list: a heading's (`### T05, T06 Approach`), or a removed block's under its marker (`(removed) ### T24 (...)`),
// as the review-round guard reads a round's tasks (`review_round_hooks::count`).
static LISTED: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\(removed\) )?#{2,4}\s+((?:T\d+[a-z]?,\s*)*T\d+[a-z]?)\b"));
// What `earlier.md` says when no block's earlier text is kept (`build`).
const NONE_KEPT: &str = "(none - every block here is new)\n";
// The stub's title `make task-add` writes (`l7r_base::plan_text::STUB_TITLE`): a round of it is no round of a section.
const STUB: &str = l7r_base::plan_text::STUB_TITLE;

// Whether review row `r` judged a block of `task`: a block key listing it, or its `tasks`.
fn names(r: &Value, task: &str) -> bool {
    let keys = r.get("blocks").and_then(Value::as_array);
    let listed = keys
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|k| {
            LISTED
                .captures(k)
                .ok()
                .flatten()
                .is_some_and(|c| c[1].split(',').any(|t| t.trim() == task))
        });
    let tasks = r.get("tasks").and_then(Value::as_array);
    listed
        || tasks
            .into_iter()
            .flatten()
            .any(|t| t.as_str() == Some(task))
}

// Whether row `r` judged `task`'s unfilled stub.
fn stub_round(r: &Value, task: &str) -> bool {
    let stub = format!("### {task} {STUB}");
    r.get("blocks")
        .and_then(Value::as_array)
        .is_some_and(|b| b.iter().any(|k| k.as_str() == Some(stub.as_str())))
}

// One round's line: its date, verdict and who gave it, and each narrowing with its ruling and summary.
fn line(n: usize, r: &Value) -> String {
    let decisions: Vec<&Value> = r
        .get("decisions")
        .and_then(Value::as_array)
        .map(|d| d.iter().collect())
        .unwrap_or_default();
    let by = if text_of(r, "declared") == Some("round-arbiter") {
        " (the round arbiter's accept)"
    } else {
        ""
    };
    let narrowings: Vec<String> = decisions
        .iter()
        .filter(|d| text_of(d, "class") == Some("narrowing"))
        .map(|d| {
            format!(
                "\n  - {} ({}): {}",
                text_of(d, "id").unwrap_or("?"),
                text_of(d, "ruling").unwrap_or("no ruling"),
                text_of(d, "summary").unwrap_or("")
            )
        })
        .collect();
    let within = if narrowings.is_empty() {
        ", every one within"
    } else {
        ""
    };
    format!(
        "- round {n}, {}, {}{by}: {} decision(s){within}{}\n",
        text_of(r, "reviewed").unwrap_or("undated"),
        text_of(r, "verdict").unwrap_or("no verdict"),
        decisions.len(),
        narrowings.concat()
    )
}

// The review rows of the rounds `task`'s blocks have had in `review`, oldest first, back to its stub; the arbiter's bundle of a plan
// round reads them too (494 T63). Never fewer than the review-round guard counts (`review_round_hooks::count`), whose rows are of these.
#[must_use]
pub fn rounds_of<'a>(review: &'a Value, task: &str) -> Vec<&'a Value> {
    let rows: Vec<&Value> = review
        .get("block_reviews")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter(|r| names(r, task)).collect())
        .unwrap_or_default();
    let from = rows
        .iter()
        .rposition(|r| stub_round(r, task))
        .map_or(0, |i| i + 1);
    rows[from..].to_vec()
}

// [`rounds_of`] said, a line a round: "" where none.
fn of_task(review: &Value, task: &str) -> String {
    rounds_of(review, task)
        .iter()
        .enumerate()
        .map(|(i, r)| line(i + 1, r))
        .collect()
}

// `earlier.md` beside `manifest` with the rounds `tasks` have had in `review` set before it; untouched where they have had none.
pub(super) fn name_rounds(manifest: &Path, review: &Value, tasks: &[String]) {
    let shown: String = tasks
        .iter()
        .filter_map(|t| {
            let rounds = of_task(review, t);
            (!rounds.is_empty()).then(|| format!("### {t}\n\n{rounds}\n"))
        })
        .collect();
    let to = manifest.parent().filter(|_| !shown.is_empty());
    let Some(file) = to.map(|d| d.join("earlier.md")) else {
        return;
    };
    let was = std::fs::read_to_string(&file).unwrap_or_default();
    let (title, body) = was.split_once("\n\n").unwrap_or((was.as_str(), ""));
    let body = if body == NONE_KEPT {
        "(no earlier text of these blocks is kept - the rounds above judged them)\n"
    } else {
        body
    };
    let _ = std::fs::write(
        &file,
        format!("{title}\n\n## The rounds before - every review these tasks' blocks have had, oldest first (a CLEAR is a round too)\n\n{shown}## The earlier text\n\n{body}"),
    );
}

#[cfg(test)]
mod tests;
