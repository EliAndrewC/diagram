// What `make decide` refuses of a tooling task's process rule and of its six questions on a process change: no rule named and no reason for
// none, or a rule named with a question open. The field of the task's file decides: `none: <why>` is the first question's answer and owes
// nothing more, and the reviewer judges it. A small change is asked too, since no plan review reads it.
//
// There is no escape, as for the other lists: `not settled: <what is missing>` is an answer.

use std::path::Path;

use l7r_os::plan_text::task_sections;

use super::super::super::approach::tooling_line;
use super::super::super::lint::task_line::line_of;
use super::super::super::once;
use super::super::super::rule::{self, Said, FIELD, FORM};
use super::super::{ANSWER, CHANGE};
use super::{fault, read, said_in, Asked};

// The six, and those of them whose answer names something that can be looked up: the rest are answered in words (`a minor miss`).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
const QUESTIONS: usize = 6;
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
const LOOKED_UP: [usize; 3] = [1, 2, 4];

// What is wrong with the answer to question `n` of a task that names a rule, None where nothing is.
fn wrong(section: &str, asked: &[Asked], n: usize) -> Option<String> {
    let Some(q) = asked.iter().find(|q| q.n == n) else {
        return Some(format!("{n} taken out of the list"));
    };
    let said = said_in(section, q, ANSWER).trim();
    if n == 1 && said.to_lowercase().starts_with("no rule") {
        return Some(format!(
            "1 says no rule, and the field `{FIELD}` names one: make them agree"
        ));
    }
    let open = said.is_empty() || said.starts_with('<');
    if !open && !LOOKED_UP.contains(&n) {
        return None;
    }
    fault(said).map(|why| format!("{n} {why}"))
}

// Why `task` of the feature at `dir`, in the tree at `root`, is not ready for its plan check, None where it is. `host` is the task whose
// section it was built inside, where its questions are then answered.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused, PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
#[must_use]
pub fn change_refusal(root: &Path, dir: &Path, task: &str, host: Option<&str>) -> Option<String> {
    let boxes = once::text(&dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| tooling_line(l))?;
    match rule::of_line(line).map(rule::read) {
        None | Some(Ok(Said::Unsettled)) => return Some(format!("{task} names no process rule. Write `{FIELD}: ...` in the header of its task file: {FORM}. The files it changes cite their rules on `PROCESS:` lines")),
        Some(Err(why)) => return Some(format!("{task}'s field `{FIELD}`: {why}")),
        Some(Ok(Said::None(_))) => return None,
        Some(Ok(Said::Rules(_))) => {}
    }
    let at = host.unwrap_or(task);
    let section = task_sections(&once::text(&dir.join("plan.md")))
        .remove(at)
        .unwrap_or_default();
    let blocks = read(&section);
    let whose = host.map(|_| task);
    let Some(block) = blocks
        .iter()
        .find(|b| b.of == CHANGE.of && b.whose == whose)
    else {
        let asked = CHANGE.attached(root, ("", &[]), false).unwrap_or_default();
        let ends = host.map_or(String::new(), |_| format!(", for {task}"));
        let page = CHANGE.page();
        let asked =
            asked
                .replace("{T}", at)
                .replacen(&format!("({page})"), &format!("({page}){ends}"), 1);
        return Some(format!("{task} names a process rule, and {at}'s section holds none of the questions on a process change: add this and answer it:\n{asked}"));
    };
    let whys: Vec<String> = (1..=QUESTIONS)
        .filter_map(|n| wrong(&section, &block.asked, n))
        .collect();
    (!whys.is_empty()).then(|| {
        format!(
            "{task}'s questions on a process change are not all answered - {}. {}",
            whys.join("; "),
            super::an_answer()
        )
    })
}

#[cfg(test)]
mod tests;
