// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM (501 T17): an open box of an open feature that an open GM question
// names (`asks_the_gm`, `make gm-review`'s open reading) and whose own `(waits: ...)` clause names tasks that have
// all landed, so that question is the one thing left holding it ([`super::waits`] says so and nothing else). The session's Stop names
// each one to the GM (`l7r_guard_session`'s `escalation_hooks::gm_ready`); `make gm-reviewed` (the row given a `reviewed` date) or
// the question's hold cleared takes it off this list. A box with no wait clause is not listed: it was the GM's from the turn its
// question was kept, which the kept-question rule names that turn. WHY: 495 T43 (the GM 2026-12-19: "a task that, like, waits on
// me where you as the orchestrator would let me know when that is ready") became his when 495 T42 landed (2026-12-19 21:08Z), and
// nobody told him for two days, until he asked on 2026-12-21.
// GUARD_EDIT_OK: feature 501 T17 - the GM-held tasks whose waits have landed, read for the session's Stop

use std::path::Path;

use serde_json::Value;

use super::{closed_by_status, landing, open_boxes, waits, Lands, GM_ANSWER};
use l7r_base::state::field;

// A task ready for the GM: its feature's number, its id, the question that holds it (`<feature>#<row>`) and that question's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    // The feature's number (`495`).
    pub feature: String,
    // The task's id (`T43`).
    pub id: String,
    // The open question naming it, as `make gm-review` lists it (`495#0`).
    pub question: String,
    // The question's words.
    pub words: String,
}

// Every task of `root`'s features that is ready for the GM, by feature, then by its place in the feature's tasks.
//
// # Errors
// A tasks.md, a GM-review log or an event log a wait reads that cannot be read.
pub fn ready_for_gm(root: &Path) -> Result<Vec<Ready>, String> {
    let mut dirs: Vec<_> = std::fs::read_dir(root.join("specs"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|d| d.path())
        .filter(|d| d.join("gm-review.jsonl").is_file())
        .collect();
    dirs.sort();
    let mut lands = Lands::new();
    let mut out = Vec::new();
    for dir in dirs {
        out.extend(of_feature(root, &dir, &mut lands)?);
    }
    Ok(out)
}

// The open questions of `dir`'s GM-review log, each with its row (the line's place, from 0, as `make gm-review` numbers it).
fn open_questions(dir: &Path) -> Vec<(usize, Value)> {
    let text = std::fs::read_to_string(dir.join("gm-review.jsonl")).unwrap_or_default();
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i, serde_json::from_str::<Value>(l).ok()?)))
        .filter(|(_, r)| crate::builder_queue::gm::open(r))
        .collect()
}

// Whether `text` names `id` as a whole word (`T4`, not `T43`).
fn names(text: &str, id: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    text.match_indices(id).any(|(i, _)| {
        !word(text[..i].chars().next_back()) && !word(text[i + id.len()..].chars().next())
    })
}

// The tasks of feature directory `dir` ready for the GM.
fn of_feature(root: &Path, dir: &Path, lands: &mut Lands) -> Result<Vec<Ready>, String> {
    let questions = open_questions(dir);
    if questions.is_empty() || closed_by_status(dir) {
        return Ok(Vec::new());
    }
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let number: String = name.chars().take_while(char::is_ascii_digit).collect();
    let boxes = open_boxes(&l7r_records::features::tasks::open_text(dir)?);
    let mut out = Vec::new();
    for (id, title) in &boxes {
        let Some((row, q)) = questions
            .iter()
            .find(|(_, q)| names(field(q, "question"), id))
        else {
            continue;
        };
        if landing(title).is_none()
            || waits(root, &name, &boxes, (id.as_str(), title.as_str()), lands)?.as_deref()
                != Some(GM_ANSWER)
        {
            continue;
        }
        out.push(Ready {
            feature: number.clone(),
            id: id.clone(),
            question: format!("{number}#{row}"),
            words: field(q, "question").to_owned(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
