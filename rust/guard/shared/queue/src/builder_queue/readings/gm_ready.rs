// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM: an open box of an open feature that an open GM question names
// (`asks_the_gm`) and whose own `(waits: ...)` clause names tasks that have all landed, any day it gives after them
// over, so that question is the one thing left holding it ([`super::waits`] says so and nothing else). The session's Stop names
// each one to the GM (`karo_guard_questions`' `escalation_hooks::gm_ready`), since nothing else would tell him that his part has come; `make gm-answered` or the question's
// hold cleared takes it off this list. A box with no wait clause is not listed: it was the GM's from the turn its question was
// kept, and the kept-question rule names it that turn.

use std::path::Path;

use karo_records::gm_questions::Question;

use super::{closed_by_status, landing, open_boxes, waits, Lands, GM_ANSWER};

// A task ready for the GM: its feature's number, its id, the question that holds it and that question's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    // The feature's number (`495`).
    pub feature: String,
    // The task's id (`T43`).
    pub id: String,
    // The open question naming it, as `make gm-review` lists it (`Q7`).
    pub question: String,
    // The question's words.
    pub words: String,
}

// Every task of `root`'s features that is ready for the GM, by feature, then by its place in the feature's tasks.
//
// # Errors
// A tasks.md, a GM-review log or an event log a wait reads that cannot be read.
// PROCESS: GM_REVIEW_AFTER_LANDING.ready_task_named
pub fn ready_for_gm(root: &Path) -> Result<Vec<Ready>, String> {
    let mut dirs = karo_records::features::spec_dir::all(root);
    let open = karo_records::gm_questions::open(root);
    if open.is_empty() {
        return Ok(Vec::new());
    }
    dirs.retain(|d| !closed_by_status(d));
    let mut lands = Lands::new();
    let mut out = Vec::new();
    for dir in dirs {
        out.extend(of_feature(root, &dir, &open, &mut lands)?);
    }
    Ok(out)
}

// The tasks of feature directory `dir` ready for the GM.
fn of_feature(
    root: &Path,
    dir: &Path,
    open: &[Question],
    lands: &mut Lands,
) -> Result<Vec<Ready>, String> {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let number = karo_text::names::key_of(&name);
    let boxes = open_boxes(&karo_records::features::tasks::open_text(dir)?);
    let moves = karo_records::features::moved::moves(root);
    let index = super::Boxes::of(&boxes);
    let mut out = Vec::new();
    for (id, title) in &boxes {
        let Some(q) = open.iter().find(|q| q.asks_ever(&moves, &number, id)) else {
            continue;
        };
        if landing(title).is_none()
            || waits(root, &name, &index, (id.as_str(), title.as_str()), lands)?.as_deref()
                != Some(GM_ANSWER)
        {
            continue;
        }
        out.push(Ready {
            feature: number.clone(),
            id: id.clone(),
            question: q.id.clone(),
            words: q.question.clone(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
