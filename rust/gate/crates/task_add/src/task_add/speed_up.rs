// IS A TASK ABOUT TIME, PROCESSOR TIME OR MEMORY A SPEED-UP, asked as it is filed. A speed-up is asked questions of its own (what the work
// should take, how far the result stands from that), and one filed as only a Hook or a Check is never asked them. Nothing in a line says
// for certain that it is one: most lines that speak of minutes tell what a fault cost. So the filer is asked and nothing is guessed.
//
// Asked of a task's own file, where its title or its benefit holds one of [`WORDS`] and its types lack Speed-up. Not asked: a line of
// tasks.md or a note under another task, which have no type; and a program's filing with no one to ask, a tier review's carry.
//
// Each is a row of the guard log (`make guard-log GUARD=task-add`), by which the question itself is judged: `speed-up:asked` for a filing
// refused with it, and, once a task whose words show it is filed, `speed-up:no` or `speed-up:yes`. Each holds the task's title without its
// tags, which an answer may change, so that a task asked is joined to its answer: a type or a no given before anyone asked
// is told apart by having no `speed-up:asked` of its title. The no of the close-out workflow or of promotion's runner is
// `speed-up:program`.

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::escape::enough;
use l7r_gate_plan::plan::questions::SPEED;
use l7r_records::features::work_type::PAGE;

use super::{one_line, record};
use crate::re;
use crate::tick::Env;

// The words that speak of time, processor time or memory. `second` alone is mostly "the second one", so it wants a word before it that
// makes it a time; a figure's `s`, `ms` or `min` wants its space, or `the 1990s` would be one.
static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bseconds\b|\b(?:\d+|under a|than a|within a|per|half a)[ -]second\b|\bminutes?\b|\bslow(?:er|est|ly|ness)?\b|\bfast(?:er|est)?\b|\bprocessors?\b|\bmemory\b|(?:\b|\d)[MG]B\b|\d (?:ms|s|min)\b",
    )
});

// The answer that each filing of the close-out workflow (`.claude/workflows/close-out.js`) carries, there being nobody to ask. It has a rule
// of its own in the log, or the workflow's noes would count against the question.
pub(super) const CLOSE_OUT: &str = "no: a close-out's own filing";

// That of promotion's runner, for a test that failed and passed when run again (`rust/gate/crates/lane_tier/src/snapshot/again.rs`): the
// test's name may speak of time or memory.
pub(super) const FAILED_TEST: &str = "no: a failed test's own filing";

// What a filing answered, or was not asked.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Answer {
    NotAsked,
    Yes,
    No,
    // a no that a program wrote in its command, which says nothing of the question
    Program,
}

impl Answer {
    // Counts the answer of a task now filed.
    pub(super) fn counted(self, title: &str) {
        match self {
            Self::NotAsked => {}
            Self::Yes => record("noted", title, "speed-up:yes"),
            Self::No => record("noted", title, "speed-up:no"),
            Self::Program => record("noted", title, "speed-up:program"),
        }
    }
}

// Does `SPEEDUP=` say no, with a reason?
fn said_no(given: &str) -> bool {
    let no = given.get(..2).filter(|w| w.eq_ignore_ascii_case("no"));
    let why = no.and_then(|_| given[2..].trim_start().strip_prefix(':'));
    why.is_some_and(|w| enough(w.trim()))
}

// What the filing of `line`, the task's as a line with its benefit, answers, `title` its title without the tags and `types` its types;
// `need` is whether `make task-add` itself files.
//
// # Errors
// Why it is refused: its words show a speed-up, and neither its types nor `SPEEDUP=` answers.
// PROCESS: TASK_IS_ITS_OWN_FILE.speed_up_asked
pub(super) fn asked(
    (line, title): (&str, &str),
    types: &str,
    env: Env,
    need: bool,
) -> Result<Answer, String> {
    let word = WORDS.find(line).ok().flatten();
    let Some(word) = word.filter(|_| need && !types.is_empty()) else {
        return Ok(Answer::NotAsked);
    };
    if types
        .split(',')
        .any(|t| t.trim().eq_ignore_ascii_case(SPEED))
    {
        return Ok(Answer::Yes);
    }
    let given = env("TASK_SPEEDUP").unwrap_or_default();
    let given = one_line(&given);
    if [CLOSE_OUT, FAILED_TEST].contains(&given.trim()) {
        return Ok(Answer::Program);
    }
    if said_no(given.trim()) {
        return Ok(Answer::No);
    }
    record("refused", title, "speed-up:asked");
    let short = if given.trim().is_empty() {
        String::new()
    } else {
        format!(" (SPEEDUP=\"{}\" is not that: no, a colon, and a reason of two words and eight characters)", given.trim())
    };
    Err(format!(
        "its line says \"{}\": does it make something faster or cheaper? Yes: TYPE=\"{types}, {SPEED}\". No: SPEEDUP=no:\"<why it is no speed-up>\"{short}. A task can be of several types: \"making a hook faster is both Hook and Speed-up\" ({PAGE})",
        word.as_str().trim()
    ))
}
