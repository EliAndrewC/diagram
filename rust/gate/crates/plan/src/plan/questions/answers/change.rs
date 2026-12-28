// What `make decide` refuses of a tooling task's process rule and of its six questions on a process change: no rule named and no reason for
// none, or a rule named with a question open. The field of the task's file decides: `none: <why>` is the first question's answer and owes
// nothing more, and the reviewer judges it. A small change is asked too, since no plan review reads it. What the reviewer would find left
// out of the answers: `change/left_out.rs`.
//
// There is no escape, as for the other lists: `not settled: <what is missing>` is an answer.

use std::path::Path;

use super::super::super::approach::tooling_line;
use super::super::super::lint::task_line::line_of;
use super::super::super::once;
use super::super::super::rule::{self, Said, FIELD, FORM};
use super::super::{change_block, changes_a_rule, noted_wanted};
use super::super::{ANSWER, CHANGE, CHANGED, CHANGED_PROMPT};
use super::{fault, read, said_in, Asked, Block};

mod damage;
mod earlier;
mod left_out;
pub mod past_cases;
pub use damage::damage_named;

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

// Which of the six altered the work, as `said` under them: numbers parted by commas, or `none`; nothing where it is neither. What stands
// below a blank line, as a line that says how a finding was mended, is no part of it.
fn altered(said: &str) -> Option<Vec<usize>> {
    let said = said.trim().split("\n\n").next().unwrap_or_default();
    let said = said.trim_end_matches('.');
    if said.eq_ignore_ascii_case("none") {
        return Some(Vec::new());
    }
    let numbers = said.split(',').map(|n| n.trim().parse().ok());
    let numbers: Option<Vec<usize>> = numbers.collect();
    numbers.filter(|all| all.iter().all(|n| (1..=past_cases::SEVENTH).contains(n)))
}

// Of a task file's `text`: None where it does not hold the six with their first question answered, else which of them it says altered the
// work, None again where it does not say.
#[must_use]
pub fn six_answered(text: &str) -> Option<Option<Vec<usize>>> {
    let blocks = read(text);
    let block = blocks.iter().find(|b| b.of == CHANGE.of)?;
    let first = block.asked.iter().find(|q| q.n == 1)?;
    let said = said_in(text, first, ANSWER).trim();
    let answered = !said.is_empty() && !said.starts_with('<');
    let line = block.changed.clone();
    answered.then(|| line.and_then(|at| altered(&text[at])))
}

// What is wrong with the line under the six of `block`, which the first tasks fill in; None where it is whole or no longer asked.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.first_tasks_say_what_changed
fn unsaid(root: &Path, section: &str, block: &Block) -> Option<String> {
    let whole = match &block.changed {
        Some(at) => altered(&section[at.clone()]).is_some(),
        None => !noted_wanted(root),
    };
    (!whole).then(|| {
        format!("under the six, the line `{CHANGED}{CHANGED_PROMPT}`, as `2, 4` or `none`")
    })
}

// Why `task` of the feature at `dir`, in the tree at `root`, is not ready for its plan check, None where it is: its rule, its questions and the
// earlier attempts its answers leave out, all in one refusal, so that a builder is not refused again for what this run could have said. `host` is
// the task whose section it was built inside, where its questions are then answered.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused, PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
// PROCESS: PLAN_LINTED_BEFORE_REVIEW.all_at_once
#[must_use]
pub fn change_refusal(root: &Path, dir: &Path, task: &str, host: Option<&str>) -> Option<String> {
    let boxes = once::text(&dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| tooling_line(l))?;
    let given = rule::of_line(line).unwrap_or_default();
    let unnamed = match rule::of_line(line).map(rule::read) {
        None | Some(Ok(Said::Unsettled)) => Some(format!("{task} names no process rule. Write `{FIELD}: ...` in the header of its task file: {FORM}. The files it changes cite their rules on `PROCESS:` lines; where none of those fits, find it by docs/process/placement-checklist.md. One that `adds` or `changes` a rule answers question 7 of docs/process/tooling-checklist.md too")),
        Some(Err(why)) => Some(format!("{task}'s field `{FIELD}`: {why}")),
        Some(Ok(Said::None(why))) => return left_out::unweighed(root, task, line, &why),
        Some(Ok(Said::Rules(_))) => None,
    };
    let asked = unanswered(root, dir, (task, given), host);
    let owed = match (unnamed, asked) {
        (Some(unnamed), Some(asked)) => Some(format!(
            "{unnamed}.\nOnce it names a rule it owes this too (`none: <why>` owes none of it): {asked}"
        )),
        (unnamed, asked) => unnamed.or(asked),
    };
    let left = left(root, dir, task, host).and_then(|l| l.refusal(task));
    let whys: Vec<String> = owed.into_iter().chain(left).collect();
    (!whys.is_empty()).then(|| whys.join("\n"))
}

// What stands open of the questions on a process change of `task`, whose field `rule` says `given`, None where all are answered.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
fn unanswered(
    root: &Path,
    dir: &Path,
    (task, given): (&str, &str),
    host: Option<&str>,
) -> Option<String> {
    let at = host.unwrap_or(task);
    let section = once::sections(dir).get(at).cloned().unwrap_or_default();
    let blocks = read(&section);
    let whose = host.map(|_| task);
    let Some(block) = blocks
        .iter()
        .find(|b| b.of == CHANGE.of && b.whose == whose)
    else {
        let asked = change_block(root, given).unwrap_or_default();
        let ends = host.map_or(String::new(), |_| format!(", for {task}"));
        let page = CHANGE.page();
        let asked =
            asked
                .replace("{T}", at)
                .replacen(&format!("({page})"), &format!("({page}){ends}"), 1);
        return Some(format!("{at}'s section holds none of the questions on a process change for {task}: add this and answer it:\n{asked}"));
    };
    let seventh = changes_a_rule(given)
        .then(|| past_cases::wrong(past_cases::answer(&section, block)))
        .flatten();
    if seventh.is_some() {
        past_cases::refused(root, &left_out::as_written(dir, task));
    }
    let whys: Vec<String> = (1..=QUESTIONS)
        .filter_map(|n| wrong(&section, &block.asked, n))
        .chain(seventh)
        .chain(unsaid(root, &section, block))
        .collect();
    (!whys.is_empty()).then(|| {
        format!(
            "{task}'s questions on a process change are not all answered - {}. {}",
            whys.join("; "),
            super::an_answer()
        )
    })
}

// What the answers of `task` leave out of its rules' earlier attempts, all of them where it has no answers yet; None for one that names no
// rule.
fn left(root: &Path, dir: &Path, task: &str, host: Option<&str>) -> Option<left_out::Left> {
    let boxes = once::text(&dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| tooling_line(l))?;
    let Said::Rules(named) = rule::of_line(line).map(rule::read)?.ok()? else {
        return None;
    };
    let sections = once::sections(dir);
    let section = sections.get(host.unwrap_or(task)).cloned();
    let section = section.unwrap_or_default();
    let blocks = read(&section);
    let whose = host.map(|_| task);
    let mut of = blocks.iter().filter(|b| b.of == CHANGE.of);
    let asked = of.find(|b| b.whose == whose).map(|b| &b.asked);
    let said = asked.into_iter().flatten();
    let said = said.map(|q| said_in(&section, q, ANSWER));
    let said = said.collect::<Vec<_>>().join("\n");
    Some(left_out::attempts(root, dir, (task, line), &named, &said))
}

// What `make decide` says beside its dispatch of the earlier attempts that the answers of `task` do not name, "" for none.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
#[must_use]
pub fn change_note(root: &Path, dir: &Path, task: &str) -> String {
    left(root, dir, task, None).map_or_else(String::new, |l| l.note(task))
}

// What `make plan-section` shows of the earlier attempts at the rule of `task`, whose section or stub is `section`; "" for a finished task and for
// one that names no rule.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
#[must_use]
pub fn earlier_attempts(root: &Path, dir: &Path, task: &str, section: &str) -> String {
    let boxes = once::text(&dir.join("tasks.md"));
    let line = line_of(&boxes, task).filter(|l| l.starts_with("- [ ]") && tooling_line(l));
    let said = line.and_then(rule::of_line).map(rule::read);
    said.and_then(Result::ok).map_or_else(String::new, |s| {
        earlier::shown(root, dir, (task, section), &s)
    })
}

#[cfg(test)]
mod tests;
