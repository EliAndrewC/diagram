// IS A TASK ABOUT TIME, PROCESSOR TIME OR MEMORY A SPEED-UP, AND ONE ABOUT TOKENS THERE TO SPEND FEWER, asked as it is filed. Each of the two
// types is asked questions of its own (what the work should take; whose tokens, and how often they are read), and a task filed as only a Hook
// or a Check is never asked them. Nothing in a line says for certain that it is one: most lines that speak of minutes or tokens tell what a
// fault cost. So the filer is asked and nothing is guessed ([`SPEED_UP`], [`TOKENS`]).
//
// Asked of a task's own file, where its title or its benefit holds one of an ask's words and its types lack that ask's. Not asked: a line of
// tasks.md or a note under another task, which have no type; and a program's filing with no one to ask, a tier review's carry.
//
// A step, a wait or a turn that a builder or an agent no longer has saves tokens and seldom says so, so the words of those ask of tokens too.
//
// Each is a row of the guard log (`make guard-log GUARD=task-add`), by which the question itself is judged: `speed-up:asked` for a filing
// refused with it, and, once a task whose words show it is filed, `speed-up:no` or `speed-up:yes`; `tokens:` opens the other's. Each holds the task's title without its
// tags, which an answer may change, so that a task asked is joined to its answer: a type or a no given before anyone asked
// is told apart by having no `speed-up:asked` of its title. The no of the close-out workflow, of promotion's runner or of the watchdog is
// `speed-up:program`.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::escape::enough;
use karo_gate_plan::plan::questions::{SPEED, TOKEN};
use karo_records::features::work_type::PAGE;

use super::{one_line, record};
use crate::re;
use crate::tick::Env;

// One of the two: the words that ask it, the type they may show, the field that says no and its variable, how its rows of the log open, what
// is asked, what a no says of the task, and the example of its page.
pub(super) struct Ask {
    words: &'static LazyLock<Regex>,
    pub(super) of: &'static str,
    pub(super) field: &'static str,
    var: &'static str,
    log: &'static str,
    asks: &'static str,
    not: &'static str,
    // what a yes gives beside the type
    with: &'static str,
    example: &'static str,
}

pub(super) static SPEED_UP: Ask = Ask {
    words: &TIME,
    of: SPEED,
    field: "SPEEDUP",
    var: SPOKEN,
    log: "speed-up",
    asks: "does it make something faster or cheaper?",
    not: "it is no speed-up",
    with: " and FIGURE=",
    example: "making a hook faster is both Hook and Speed-up",
};

pub(super) static TOKENS: Ask = Ask {
    words: &READ,
    of: TOKEN,
    field: "TOKENS",
    var: "TASK_TOKENS",
    log: "tokens",
    asks: "is it there so that a session or an agent spends fewer tokens (one step, wait or turn less is that)?",
    not: "it saves no tokens",
    with: "",
    example: "making its message shorter is both Hook and Token-efficiency",
};

// The variable of `SPEEDUP=`, in which a program's own filing answers both asks.
const SPOKEN: &str = "TASK_SPEEDUP";

// The words that speak of time, processor time or memory. `second` alone is mostly "the second one", so it wants a word before it that
// makes it a time; a figure's `s`, `ms` or `min` wants its space, or `the 1990s` would be one.
static TIME: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bseconds\b|\b(?:\d+|under a|than a|within a|per|half a)[ -]second\b|\bminutes?\b|\bslow(?:er|est|ly|ness)?\b|\bfast(?:er|est)?\b|\bprocessors?\b|\bmemory\b|(?:\b|\d)[MG]B\b|\d (?:ms|s|min)\b",
    )
});

// The words that speak of what a model reads. A place at the compiler and a guard's escape are called tokens too, and `--inter-hunk-context`
// is a flag; one worded in some other way is asked about, and answered no.
//
// Then a builder's step, the wait of one who works, and a turn, a wake or an agent spent for nothing. `wait` and `step` alone are mostly of
// tests, locks and tasks: read on 2026-12-28 over 2,033 titles, the words below ask 52 that say nothing of tokens, where `wait` alone would ask 274.
static READ: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?i)(?<!compiler )(?<!compiler-)(?<!escape )(?<!build )\btokens?\b|(?<![\w-])context\b(?!-)|\bprompt[ -]cach",
        r"|\bbuilders?['’]?s? steps?\b|\bsteps? of (?:make builder|a builder|the builders?)\b|\bsteps? off\b",
        r"|\b(?:builders?|agents?|reviewers?|sessions?|coordinators?) (?:[\w']+ ){0,3}wait(?:s|ed|ing)?\b|\bwait(?:s|ed|ing)? for it\b",
        r"|\b(?:agents?|builders?|helpers?|reviews?|sessions?) (?:\w+ ){0,2}for nothing\b|\bfewer (?:turns|wakes|agents|rounds)\b|\bwakes nobody\b",
    ))
});

// The answer that each filing of the close-out workflow (`.claude/workflows/close-out.js`) carries, there being nobody to ask. It has a rule
// of its own in the log, or the workflow's noes would count against the question.
pub(super) const CLOSE_OUT: &str = "no: a close-out's own filing";

// That of promotion's runner, for a test that failed and passed when run again (`rust/gate/crates/lane_tier/src/snapshot/again.rs`): the
// test's name may speak of time or memory.
pub(super) const FAILED_TEST: &str = "no: a failed test's own filing";

// That of the watchdog's filings (`rust/guard/shared/lane_facts/src/watch_filing.rs`), which answers both asks and no other question: they
// name their rule and their figure themselves.
pub(super) const WATCHDOG: &str = "no: the watchdog's own filing";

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
    // Counts the answer of a task now filed to `ask`.
    pub(super) fn counted(self, ask: &Ask, title: &str) {
        let said = match self {
            Self::NotAsked => return,
            Self::Yes => "yes",
            Self::No => "no",
            Self::Program => "program",
        };
        record("noted", title, &format!("{}:{said}", ask.log));
    }

    // Whether the filer, or a program for itself, has said no.
    pub(super) fn is_no(self) -> bool {
        matches!(self, Self::No | Self::Program)
    }
}

// Is the filing a program's own, told by the no it carries ([`CLOSE_OUT`], [`FAILED_TEST`])?
pub(super) fn by_program(env: Env) -> bool {
    speaks(env, &[CLOSE_OUT, FAILED_TEST])
}

// Is the filing's word on time one of `noes`?
fn speaks(env: Env, noes: &[&str]) -> bool {
    let given = env(SPOKEN).unwrap_or_default();
    noes.contains(&one_line(&given).trim())
}

// Does an ask's field say no, with a reason?
fn said_no(given: &str) -> bool {
    let no = given.get(..2).filter(|w| w.eq_ignore_ascii_case("no"));
    let why = no.and_then(|_| given[2..].trim_start().strip_prefix(':'));
    why.is_some_and(|w| enough(w.trim()))
}

// What the filing of `line` answers to `ask`: `line` is the task's as a line with its benefit, `title` its title without the tags and `types` its types;
// `need` is whether `make task-add` itself files.
//
// # Errors
// Why it is refused: its words may show the ask's type, and neither its types nor the ask's field answers.
// PROCESS: TASK_IS_ITS_OWN_FILE.speed_up_asked, TASK_IS_ITS_OWN_FILE.tokens_asked
pub(super) fn asked(
    ask: &Ask,
    (line, title): (&str, &str),
    types: &str,
    env: Env,
    need: bool,
) -> Result<Answer, String> {
    let word = ask.words.find(line).ok().flatten();
    let Some(word) = word.filter(|_| need && !types.is_empty()) else {
        return Ok(Answer::NotAsked);
    };
    if types
        .split(',')
        .any(|t| t.trim().eq_ignore_ascii_case(ask.of))
    {
        return Ok(Answer::Yes);
    }
    if by_program(env) || speaks(env, &[WATCHDOG]) {
        return Ok(Answer::Program);
    }
    let given = one_line(&env(ask.var).unwrap_or_default()).into_owned();
    if said_no(given.trim()) {
        return Ok(Answer::No);
    }
    record("refused", title, &format!("{}:asked", ask.log));
    let Ask {
        of,
        field,
        asks,
        not,
        with,
        example,
        ..
    } = ask;
    let short = if given.trim().is_empty() {
        String::new()
    } else {
        format!(" ({field}=\"{}\" is not that: no, a colon, and a reason of two words and eight characters)", given.trim())
    };
    Err(format!(
        "its line says \"{}\": {asks} Yes: TYPE=\"{types}, {of}\"{with}. No: {field}=no:\"<why {not}>\"{short}. A task can be of several types: \"{example}\" ({PAGE})",
        word.as_str().trim()
    ))
}
