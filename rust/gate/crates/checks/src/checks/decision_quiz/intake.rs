//! The question-writer's drafts taken in (483 T16, T30; spec US8 scenario 2, plan D15): a whole set once well formed, about half
//! scenarios keyed outside the decision; or, beside a stored set short of scenarios, more of them, ids of their own, added to it.

use std::path::Path;

use super::form::{self, Question};
use super::{bundles, parts, problems, Step};

/// A first draft's problems: its form, its scenario share and its scenarios' keys.
pub(super) fn check(
    text: &str,
    pilot: bool,
    ident: &str,
    citing: &[String],
) -> Result<(), Vec<String>> {
    let mut p: Vec<String> = match form::questions(text, pilot) {
        Ok(q) => form::short(&q)
            .map(|m| format!("the set {m}"))
            .into_iter()
            .collect(),
        Err(p) => p,
    };
    p.extend(form::keyed(text, ident, citing));
    if p.is_empty() {
        Ok(())
    } else {
        Err(p)
    }
}

/// What a step did about a stored set short of scenarios: asked the writer for more, or took its draft in.
pub(super) enum More {
    Asked(String),
    Taken(String),
}

/// The stored set `text` (its questions `questions`, stored at `stored`) given more scenario questions: the writer's bundle, or
/// its draft taken in beside the set.
pub(super) fn more(
    s: &Step<'_>,
    pilot: bool,
    citing: &[String],
    (stored, quiz_rel): (&Path, &str),
    text: &str,
    questions: &[Question],
) -> Result<More, String> {
    let ident = s.ident;
    let drafted = s.out.join("writer").join("questions.md");
    let Ok(draft) = std::fs::read_to_string(&drafted) else {
        if s.agents.is_some() {
            return Err(format!("{ident}'s quiz has no open run to record - AGENTS= closes a run once its grades are in"));
        }
        let bundle = bundles::writer(s.root, ident, &s.out, pilot, Some(questions))?;
        return Ok(More::Asked(format!(
            "decision-quiz: {quiz_rel}/questions.md is short of scenario questions ({} of {}) - {}; then make decision-quiz IDENT={ident} again\n",
            form::scenarios(questions),
            questions.len(),
            super::dispatch("question-writer", super::WRITER, &bundle)
        )));
    };
    super::blind::check(s)?;
    let fail = |p: &[String]| {
        problems(
            &format!(
                "{} is not yet well formed - the question-writer mends it in its bundle",
                drafted.display()
            ),
            p,
        )
    };
    let new = form::questions(&draft, pilot).map_err(|p| fail(&p))?;
    let mut p: Vec<String> = new
        .iter()
        .filter(|q| questions.iter().any(|o| o.id == q.id))
        .map(|q| {
            format!(
                "{} is a stored question - number the new ones on from the last stored",
                q.id
            )
        })
        .collect();
    p.extend(form::keyed(&draft, ident, citing));
    let merged = form::merge(text, &draft);
    match form::questions(&merged, pilot) {
        Ok(all) => p.extend(form::short(&all).map(|m| format!("the set with them {m}"))),
        Err(e) => p.extend(e),
    }
    if !p.is_empty() {
        return Err(fail(&p));
    }
    parts::write(stored, &merged)?;
    let _ = std::fs::remove_file(&drafted);
    Ok(More::Taken(format!(
        "decision-quiz: {} scenario question(s) taken in beside {quiz_rel}/questions.md from {}\n",
        form::scenarios(&new),
        drafted.display()
    )))
}
