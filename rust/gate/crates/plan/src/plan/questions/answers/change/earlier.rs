// THE EARLIER ATTEMPTS AT A TASK'S RULE, shown by `make plan-section`, where its builder reads the task and has chosen nothing yet.
//
// WHY: question 2 sent each builder to run `make rule-history`, 273 calls and 40 minutes in most of a day (2026-12-28), and 24 of 50 ran it
// only after their first edit, so the history came too late to change the approach. Here it costs no call of its own.
//
// Shown while question 2 is open: once it is answered, `make decide` names what the answer leaves out. The entries to read first
// are shown with their `Reopens` lines; the decision's others are counted, since `make decide` shows them beside its dispatch.

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::super::rule::{split, Named, Said, FIELD};
use super::super::super::super::rule_history;
use super::super::{read, said_in, ANSWER, CHANGE};
use super::left_out::as_written;

// The question that the earlier attempts answer.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
const ATTEMPT: usize = 2;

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
    let mut out = format!("==> {task}: WHAT WAS TRIED BEFORE at its rule, for question 2 of a process change. Open each entry before you choose the approach\n");
    for cited in named.iter().map(Named::cited) {
        let found = split(&cited).and_then(|rule| rule_history::first(root, rule, &own));
        let Some((first, others)) = found else {
            _ = writeln!(out, "{cited}: NOT READ, no history was found here");
            continue;
        };
        _ = write!(
            out,
            "{cited}: {} to read first; {others} more in its decision, which `make decide` shows\n{}",
            first.len(),
            first.concat()
        );
    }
    out
}

#[cfg(test)]
mod tests;
