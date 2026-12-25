// THE QUESTIONS OF A TASK'S TYPES, ATTACHED AS IT IS FILED: each type with a list in force (`l7r_gate_plan::plan::questions::LISTS`) has the
// questions its sort of work is asked written into the task's file. `SORT=` says the sort, in the list's own words (`SORT="changed, one
// figure"`, `SORT="small change: 5 10"`): no sign on a line shows it, so a filing without it is refused with the sorts there are. One whose
// caller is asked for nothing, a tier review's carry, gets the whole list, each question with the sorts it is asked of. The Speed-up list
// goes by the types alone, so its sort is never asked.
//
// `PERF=1` attaches the Speed-up list whatever the types are ([`speed`] where the task is a line, which has none).
//
// Not attached: a list the SECTION= file already carries, and any other list to a line of tasks.md.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing

use std::path::Path;

use l7r_gate_plan::plan::questions::{lists, SPEED};
use l7r_records::features::work_type;

use super::one_line;
use crate::tick::Env;

// Between the sorts of one list and the next: a filing of two types says one of each.
const AND: &str = "; and one of ";

// The questions a `PERF=1` filing as a line has written after its section, `{T}` for the id: the Speed-up list's, whether it is map work
// read from the words of `line`. "" where it gives no `PERF=1` (`performance`), and where `text` carries them.
//
// # Errors
// The page that cannot be read.
pub(super) fn speed(
    (root, performance): (&Path, bool),
    line: &str,
    text: &str,
) -> Result<String, String> {
    let shown = work_type::of(line);
    let wanted = lists(SPEED)
        .into_iter()
        .filter(|l| performance && !l.carried(text));
    let blocks: Result<Vec<_>, String> = wanted
        .map(|l| l.attached(root, (&shown, &mut Vec::new()), true))
        .collect();
    Ok(blocks?.into_iter().flatten().collect())
}

// What a filing of the types `types` and the text `text` has written after it, `{T}` for the id; `performance` is whether it gave `PERF=1`,
// and `need` whether `make task-add` itself files.
//
// # Errors
// Why it is refused: a sort not said, or a word that is none.
pub(super) fn asked(
    root: &Path,
    (types, text): (&str, &str),
    (env, performance): (Env, bool),
    need: bool,
) -> Result<String, String> {
    let speed = format!("{types}, {SPEED}");
    let of = if performance { &speed } else { types };
    let given = env("TASK_SORT").unwrap_or_default();
    let given = one_line(&given);
    let given = given.split(',').map(str::trim).filter(|s| !s.is_empty());
    let mut given: Vec<String> = given.map(str::to_owned).collect();
    let (mut out, mut unsaid) = (String::new(), Vec::new());
    for list in lists(of).into_iter().filter(|l| !l.carried(text)) {
        match list.attached(root, (types, &mut given), !need)? {
            Some(block) => out += &block,
            None => unsaid.extend(list.sorts(root)?),
        }
    }
    if !unsaid.is_empty() {
        return Err(format!(
            "its questions go by the sort of work it is (502 T04): give SORT=, one of {}",
            unsaid.join(AND)
        ));
    }
    if !given.is_empty() {
        let sorts =
            sorts(root, types)?.unwrap_or_else(|| "it attaches none that asks one".to_owned());
        return Err(format!(
            "SORT=: `{}` is no sort of work of a question list its type attaches: {sorts}",
            given.join(", ")
        ));
    }
    Ok(out)
}

// The sorts of each list `types` attach that a filing says one of, as a refusal says them, or None where there is no such list.
//
// # Errors
// The page that cannot be read.
pub(super) fn sorts(root: &Path, types: &str) -> Result<Option<String>, String> {
    let all: Result<Vec<_>, String> = lists(types).iter().map(|l| l.sorts(root)).collect();
    let all: Vec<String> = all?.into_iter().flatten().collect();
    Ok(Some(all.join(AND)).filter(|s| !s.is_empty()))
}

// What is said of the types the signs of `line` show and `types`, those the filer settled on, lack; "" where they lack none. A list that
// `text`, the task's, carries already is not named. Told and never refused: over the 140 tasks read, 37 of the 213 types the signs gave were
// wrong (`types.md`).
pub(super) fn also(line: &str, types: &str, text: &str) -> String {
    let has = |t: &str| types.split(',').any(|g| g.trim().eq_ignore_ascii_case(t));
    let shown = work_type::of(line);
    let more: Vec<&str> = shown
        .split(", ")
        .filter(|t| !t.is_empty() && !has(t))
        .collect();
    if more.is_empty() || types.is_empty() {
        return String::new();
    }
    let more = more.join(", ");
    let lists = lists(&more);
    let absent = lists.iter().filter(|l| !l.carried(text));
    let pages: Vec<&str> = absent.map(|l| l.page()).collect();
    let questions = if pages.is_empty() {
        String::new()
    } else {
        format!(", with the questions of {}", pages.join(" and "))
    };
    format!("task-add: its words also show {more}: where its work is on that too, add it to its file's `type`{questions}\n")
}
