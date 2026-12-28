// THE EARLIER ATTEMPTS AT A TASK'S RULE, shown by `make plan-section`, where its builder reads the task and has chosen nothing yet.
//
// WHY: question 2 sent each builder to run `make rule-history`, 273 calls and 40 minutes in most of a day (2026-12-28), and 24 of 50 ran it
// only after their first edit, so the history came too late to change the approach. Here it costs no call of its own.
//
// Shown while question 2 is open: once it is answered, `make decide` names what the answer leaves out. The decision's other entries are
// counted, since `make decide` shows them beside its dispatch.
//
// WHAT A CHANGE NEEDS OF ITS DECISION'S PAGES IS HERE WHOLE (S2550): the rule's own words, the entries that name it and the form of the trigger
// it owes. Told only where each stood, builders opened the card, the history and the `ident.json`, 7.2 M of price a day (2026-12-28).

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::super::rule::{split, Named, Said, Way, FIELD, HOME};
use super::super::super::super::rule_history;
use super::super::{read, said_in, ANSWER, CHANGE};
use super::left_out::as_written;

// The question that the earlier attempts answer.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
const ATTEMPT: usize = 2;

// The most bytes of entries shown whole for one task, all its rules together: a GUESS, room for some seven of the middle entry's 783.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
const ROOM: usize = 6_000;

// The form of the trigger that the hand-in asks for, by which nobody opens an `ident.json` to find one.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
fn trigger(own: &str, named: &Named) -> String {
    // a feature's task stands there as `F529.T05`
    let task = own
        .split_once(' ')
        .map_or_else(|| own.to_owned(), |(f, t)| format!("F{f}.{t}"));
    let past = match named.way {
        Way::Serves => "",
        Way::Changes | Way::Adds => "\"past_cases\": \"<as question 7 answers>\", ",
    };
    format!("The trigger to add to `triggers` of {HOME}/{}/ident.json, a miss being a figure `above` or `below` its line: {{\"kind\": \"looks\", \"task\": \"{task}\", \"rule\": \"{}\", {past}\"figures\": {{\"works\": {{\"target\": \"<make target and its words>\", \"figure\": \"<words it prints> ([0-9.]+)\", \"above\": 5, \"before\": 9}}, \"unbroken\": {{\"by_hand\": \"<what is counted, where, its line>\", \"no_command\": \"<why no command prints it>\"}}, \"used\": {{<either form>}}}}}}; `\"ongoing\": true` on a figure whose miss is damage that goes on\n", named.ident, named.rule)
}

// Has `section` an answer to question 2?
fn answered(section: &str) -> bool {
    let blocks = read(section);
    let mut asked = blocks
        .iter()
        .filter(|b| b.of == CHANGE.of)
        .flat_map(|b| &b.asked);
    asked.find(|q| q.n == ATTEMPT).is_some_and(|q| {
        let said = said_in(section, q, ANSWER).trim();
        !said.is_empty() && !said.starts_with('<')
    })
}

// What is shown of the rules `said` by the field of `task`, whose section or stub is `section`; "" where nothing is owed.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(super) fn shown(root: &Path, dir: &Path, (task, section): (&str, &str), said: &Said) -> String {
    let named: &[Named] = match said {
        _ if answered(section) => return String::new(),
        Said::None(_) => return String::new(),
        Said::Unsettled => return format!("==> {task}: its field `{FIELD}` names no rule yet; once it does, this command shows what was tried before at that rule\n"),
        Said::Rules(named) => named,
    };
    let own = as_written(dir, task);
    let mut out = format!("==> {task}: WHAT WAS TRIED BEFORE at its rule, for question 2 of a process change. Read it before you choose the approach. It is what the work needs of its decision's pages, and the entries are the form of the one you write last in history.md: open no card, history or ident.json whole; one shown by its heading alone, at its line, where it is of your trouble\n");
    let mut room = ROOM;
    for rule in named {
        let cited = rule.cited();
        let found = split(&cited).and_then(|r| rule_history::first(root, r, &own, &mut room));
        let Some(shown) = found else {
            _ = writeln!(out, "{cited}: NOT READ, no history was found here");
            continue;
        };
        _ = write!(
            out,
            "{cited}: {} to read first; {} more in its decision, which `make decide` shows\n{}",
            shown.first.len(),
            shown.others,
            shown.first.concat()
        );
        if !shown.words.is_empty() {
            _ = writeln!(out, "Its card says: {}", shown.words);
        }
    }
    out += &named
        .first()
        .map_or_else(String::new, |rule| trigger(&own, rule));
    out
}

#[cfg(test)]
mod tests;
