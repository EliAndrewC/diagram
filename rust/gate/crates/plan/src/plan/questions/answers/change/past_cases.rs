// THE SEVENTH QUESTION ON A PROCESS CHANGE: how many past cases of the fault it would have caught, and how many sound ones it would have
// stopped, asked before it is built where it adds a rule or changes one. The caught share goes on into the change's `looks` trigger
// (`finished.rs` of the process checks), to be read beside what the looks find.
//
// Its answer is held as the others are, and says besides one of two things that a tool can count: `caught 14 of 20, stopped 1 of 30`, or `none on
// record: <where it was looked for>`. `not settled: <what is missing>` passes, as it does everywhere, and `make past-cases` counts it unanswered.
//
// EACH REFUSAL IS A LINE of [`LOG`] in the git common directory, since `make past-cases` says how many tasks were refused twice for it.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted

use std::io::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::json;

use super::super::super::super::now_utc;
use super::super::super::super::sections::re;
use super::{fault, read, said_in, Block, ANSWER, CHANGE};

// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted
pub const SEVENTH: usize = 7;
// The refusals, one a line: `utc` and `task`, as a history entry writes it.
pub const LOG: &str = "karo-past-cases.jsonl";
const NONE: &str = "none on record";
const UNSETTLED: &str = "not settled";

// A count may be written `2,017`. One that goes on in another way, `2,01` or `2.5`, is no count: it is never read as the digits before that.
static COUNTS: LazyLock<Regex> = LazyLock::new(|| {
    let n = r"(\d{1,3}(?:,\d{3})+|\d+)";
    let of = format!(r"{n} of (?:the )?{n}\b(?![.,]\d)");
    re(&format!(r"(?i)\bcaught {of}[\s\S]*?\bstopped {of}"))
});

// What an answer says of past cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Past {
    // `caught 14 of 20, stopped 1 of 30`, in these words.
    Counted(String),
    NoneOnRecord,
    // Neither, with what is wrong, None for one `not settled`.
    Neither(Option<String>),
}

fn told(why: &str) -> Past {
    Past::Neither(Some(format!("{SEVENTH} {why}: asked where a rule is added or changed (docs/process/tooling-checklist.md, {SEVENTH}), and answered `caught <n> of <m>, stopped <n> of <m>` of the sound ones, with what lists them, or `{NONE}: <where you looked>`")))
}

// What `said`, the answer, says; `None` where the list does not hold the question.
fn past(said: Option<&str>) -> Past {
    let Some(said) = said else {
        return told("not in the list");
    };
    if let Some(why) = fault(said) {
        return told(why);
    }
    let open = said.trim_start_matches(|c: char| !c.is_alphanumeric());
    let opens = |with: &str| open.to_lowercase().starts_with(with);
    if opens(NONE) {
        return Past::NoneOnRecord;
    }
    let Some(c) = COUNTS.captures(said).ok().flatten() else {
        return if opens(UNSETTLED) {
            Past::Neither(None)
        } else {
            told("gives no counts")
        };
    };
    let n = |at: usize| {
        let digits = c[at].replace(',', "");
        digits.parse::<usize>().unwrap_or(usize::MAX)
    };
    if n(1) > n(2) || n(3) > n(4) || n(2) == 0 {
        return told("counts more cases than there were, or none");
    }
    Past::Counted(format!(
        "caught {} of {}, stopped {} of {}",
        n(1),
        n(2),
        n(3),
        n(4)
    ))
}

// The answer that `block` of `section` holds.
pub(super) fn answer<'t>(section: &'t str, block: &Block) -> Option<&'t str> {
    let q = block.asked.iter().find(|q| q.n == SEVENTH)?;
    Some(said_in(section, q, ANSWER))
}

// What is wrong with the answer `said`; None where nothing is.
pub(super) fn wrong(said: Option<&str>) -> Option<String> {
    match past(said) {
        Past::Neither(why) => why,
        _ => None,
    }
}

// What the answers that `section` holds say of past cases: the section's own task's, or with `whose` those written `, for <task>` of one built
// inside it. None where they are not there, or their first question is open: then `make decide` was never passed.
#[must_use]
pub fn said_of(section: &str, whose: Option<&str>) -> Option<Past> {
    let blocks = read(section);
    let mut of = blocks.iter().filter(|b| b.of == CHANGE.of);
    let block = of.find(|b| b.whose == whose)?;
    let first = block.asked.iter().find(|q| q.n == 1)?;
    let first = said_in(section, first, ANSWER).trim();
    if first.is_empty() || first.starts_with('<') {
        return None;
    }
    Some(past(answer(section, block)))
}

// A refusal of `task` for this question kept, from the tree at `root`; one that cannot be written stops nothing.
pub fn refused(root: &Path, task: &str) {
    let Some(common) = karo_text::layout::common_dir(root) else {
        return;
    };
    let mut open = std::fs::OpenOptions::new();
    let file = open.create(true).append(true).open(common.join(LOG));
    let row = json!({"utc": now_utc(), "task": task});
    let _ = file.and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()));
}

#[cfg(test)]
mod tests;
