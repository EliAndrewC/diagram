// THE COMMANDS ON THE GM'S QUESTIONS (`karo_records::gm_questions`, the one list): `make gm-question` asks one, `gm-escalated` records
// escalation-check's verdict, and `gm-answered`, `gm-seen` and `gm-overtaken` close one. The round arbiter asks its own in process
// ([`question`]).

use std::path::{Path, PathBuf};

use karo_hooks::guards::house_style_hooks::americanize_record;
use karo_records::features::task_view;
use karo_records::gm_questions::{self as list, Level, New, Question, Status};
use karo_text::layout::common_dir;
use karo_text::py_text::split;

use super::{git_out, num, utc_now, Raised, R};

const LEVELS: &str = "LEVEL is urgent (something is being lost while it waits), normal (something waits on his answer) or know (decided already: he need only have seen it)";

fn refused<T>(why: impl Into<String>) -> R<T> {
    Err(Raised::Refused(why.into()))
}

fn level(word: &str) -> R<Level> {
    Level::of(word).map_or_else(|| refused(LEVELS), Ok)
}

fn common(tree: &Path) -> R<PathBuf> {
    common_dir(tree).ok_or_else(|| Raised::Exit("gm-review: no git common directory".to_owned()))
}

// The words `what` holds, two or more.
fn two(what: &str, words: &str) -> R<()> {
    // FLOOR OF NO ESCAPE: the words of a question's record
    if split(words).len() < 2 {
        return refused(format!("{what}, two words or more"));
    }
    Ok(())
}

// Asks a question for the GM in the tree at `tree`, owed escalation-check; its id.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
// PROCESS: GM_REVIEW_AFTER_LANDING.one_list_outside_git
fn asked(tree: &Path, q: &New, now: &str) -> R<String> {
    if split(q.question).len() < 4 {
        return refused("a question for the GM is a sentence he can answer - four words or more");
    }
    let question = americanize_record(q.question);
    let q = New {
        question: &question,
        ..*q
    };
    list::ask(&common(tree)?, &q, now).map_err(Raised::Trace)
}

// The round arbiter's question about the feature at `d`, at `normal`, with the ruling's own time where given; its id.
//
// # Errors
// A question under four words is refused; the list cannot be written, or `d` stands in no repository.
pub fn question(d: &Path, question: &str, source: &str, now: Option<&str>) -> R<String> {
    let about = num(d)?;
    let q = New {
        question,
        source,
        level: Level::Normal,
        about: &about,
        waits: "",
    };
    asked(d, &q, &now.map_or_else(utc_now, str::to_owned))
}

// `make gm-question`.
// PROCESS: GM_REVIEW_AFTER_LANDING.level_given
pub(super) fn ask(root: &Path, [q, source, l, about, waits]: [&str; 5]) -> R<String> {
    let new = New {
        question: q,
        source,
        level: level(l)?,
        about,
        waits,
    };
    let id = asked(root, &new, &utc_now())?;
    let next = if new.level == Level::Urgent {
        "say it to him in this turn's final message by its id, then dispatch escalation-check on it"
    } else {
        "dispatch escalation-check on it before it reaches him"
    };
    Ok(format!(
        "gm-question: {id} - {next} (make gm-escalated ID={id} VERDICT=KEEP|CUT REASON=\"...\")\n"
    ))
}

// The open question `id`, or why there is none.
fn open(root: &Path, id: &str) -> R<Question> {
    let all = list::read(&common(root)?);
    match all.into_iter().find(|q| q.id == id) {
        Some(q) if q.status != Status::Closed => Ok(q),
        Some(q) => refused(format!(
            "{id} is closed already ({})",
            q.closed["how"].as_str().unwrap_or_default()
        )),
        None => refused(format!(
            "{id} is no question of the list - make gm-review lists the open ones"
        )),
    }
}

fn close(root: &Path, id: &str, how: &str, more: &[(&str, &str)]) -> R<()> {
    list::close(&common(root)?, id, how, more, &utc_now()).map_err(Raised::Trace)
}

// `make gm-escalated`: escalation-check's verdict on a question owed it. KEEP makes it the GM's, at the level escalation-check gives where
// it gives one; CUT closes it.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
// PROCESS: GM_REVIEW_AFTER_LANDING.level_given
pub(super) fn escalated(root: &Path, [id, verdict, reason, l]: [&str; 4]) -> R<String> {
    let q = open(root, id)?;
    if q.status != Status::Owed {
        return refused(format!(
            "{id} is kept already - close it with make gm-answered, gm-seen or gm-overtaken"
        ));
    }
    two("REASON is escalation-check's", reason)?;
    let reason = americanize_record(reason);
    match verdict {
        "KEEP" => {
            let given = if l.is_empty() { None } else { Some(level(l)?) };
            list::keep(&common(root)?, id, &reason, given, &utc_now()).map_err(Raised::Trace)?;
            Ok(format!("gm-escalated: {id} KEPT, {} - the GM's now: put it to him in this turn's final message by its id, with the question\n", given.unwrap_or(q.level).word()))
        }
        "CUT" => {
            close(root, id, "cut", &[("reason", &reason)])?;
            Ok(format!(
                "gm-escalated: {id} CUT - closed, not the GM's: {reason}\n"
            ))
        }
        _ => refused("VERDICT is KEEP or CUT, escalation-check's"),
    }
}

// The letters and digits of `text` in lower case, one space between words, so that wrapping and quotes are no difference.
fn plain(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!(" {} ", words.join(" "))
}

// The file `place` names in the tree at `root`: a task's own (`S1530`, `F449.T4`; its feature's `tasks.md` where it has none), or a path.
fn file_of(root: &Path, place: &str) -> Option<PathBuf> {
    let (feature, task) = match place.strip_prefix('F').and_then(|p| p.split_once('.')) {
        Some((f, t)) => (f, t),
        None => (karo_text::names::STANDALONE, place),
    };
    let own = karo_gate_core::spec_dir::matching(root, feature)
        .into_iter()
        .chain([karo_gate_core::spec_dir::dir(root, feature)])
        .find_map(|d| {
            let own = task_view::file_of(&d, task).map(|(p, _)| p);
            own.or_else(|| {
                Some(d.join("tasks.md")).filter(|_| feature != karo_text::names::STANDALONE)
            })
        });
    own.or_else(|| Some(root.join(place)))
        .filter(|p| p.is_file())
}

// Where the GM's answer now stands, relative to `root`: a file of the tree that git does not ignore and that holds his `words`.
fn answered_in(root: &Path, words: &str, place: &str) -> R<String> {
    let why = || {
        Raised::Refused(format!("WHERE={place} names no task and no file of this tree that git keeps - write his words into the task's own file, or the process decision they change, and name it"))
    };
    let top = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let file = file_of(root, place).ok_or_else(why)?;
    let file = file.canonicalize().map_err(|_| why())?;
    let rel = file.strip_prefix(&top).map_err(|_| why())?;
    let rel = rel.to_string_lossy().into_owned();
    if git_out(root, &["check-ignore", "--no-index", "-q", "--", &rel]).is_some()
        || rel.starts_with(".git/")
    {
        return Err(why());
    }
    let text = plain(&std::fs::read_to_string(&file).unwrap_or_default());
    if words.split("[...]").any(|w| !text.contains(&plain(w))) {
        return refused(format!("{rel} does not hold those words of his - quote them there (a cut marked [...]), then close the question"));
    }
    Ok(rel)
}

// `make gm-answered`: he answered the question, his words now standing where they do their work.
// PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
pub(super) fn answered(root: &Path, [id, words, place]: [&str; 3]) -> R<String> {
    open(root, id)?;
    two("WORDS are the GM's own", words)?;
    let rel = answered_in(root, words, place)?;
    close(root, id, "answered", &[("words", words), ("where", &rel)])?;
    Ok(format!("gm-answered: {id} closed, his words in {rel}\n"))
}

// `make gm-seen`: he said that he has seen these, each one he need only have seen; `all` for every such one that has been said to him.
// PROCESS: GM_REVIEW_AFTER_LANDING.seen_by_his_word
pub(super) fn seen(root: &Path, [ids, words]: [&str; 2]) -> R<String> {
    two("WORDS are the GM's own", words)?;
    let ids: Vec<String> = if ids == "all" {
        let mut told = list::open(root);
        told.retain(|q| q.level == Level::Know && q.times > 0);
        told.into_iter().map(|q| q.id).collect()
    } else {
        ids.split([' ', ','])
            .filter(|i| !i.is_empty())
            .map(str::to_owned)
            .collect()
    };
    for id in &ids {
        let q = open(root, id)?;
        if q.level != Level::Know {
            return refused(format!(
                "{id} is {} and waits on an answer, not on being seen - make gm-answered closes it",
                q.level.word()
            ));
        }
    }
    for id in &ids {
        close(root, id, "seen", &[("words", words)])?;
    }
    Ok(format!(
        "gm-seen: {} closed\n",
        if ids.is_empty() {
            "none".to_owned()
        } else {
            ids.join(", ")
        }
    ))
}

// `make gm-overtaken`: events have settled the question.
// PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
pub(super) fn overtaken(root: &Path, [id, reason]: [&str; 2]) -> R<String> {
    open(root, id)?;
    two("REASON says what settled it", reason)?;
    close(root, id, "overtaken", &[("reason", reason)])?;
    Ok(format!("gm-overtaken: {id} closed: {reason}\n"))
}

#[cfg(test)]
mod tests;
