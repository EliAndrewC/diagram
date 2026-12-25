// THE QUESTIONS OF A TASK'S TYPES, ATTACHED AS IT IS FILED: the list of each type (`l7r_gate_plan::plan::questions::LISTS`) has the
// questions its sort of work is asked written into the task's file, whose header then names the lists it was filed with. `SORT=` says the
// sort, in the list's own words (`SORT="changed"`, `SORT="small change: 5 10"`): no sign on a line shows it, so a filing without it is
// refused with the sorts there are. One word serves every list that has it; where the lists differ each is named
// (`SORT="Hook: new, Rule text: changed"`). A filing whose caller is asked for nothing, a tier review's carry, gets the whole lists, each
// question with the sorts it is asked of. The Speed-up list goes by the types alone, so its sort is never asked.
//
// `PERF=1` attaches the Speed-up list whatever the types are ([`speed`] where the task is a line, which has none).
//
// Not attached: a list the SECTION= file already carries, and any other list to a line of tasks.md.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing

use std::path::Path;

use l7r_gate_plan::plan::questions::{lists, trial_wanted, List, SPEED};
use l7r_records::features::work_type;

use super::one_line;
use crate::tick::Env;

// Between the sorts of one list and the next: a filing of two types says one of each.
const AND: &str = "; and one of ";

// What a filing has of its question lists: the blocks written after its text, `{T}` for the id, and the lists it holds, as its header
// names them ("" for none).
#[derive(Debug, PartialEq, Eq, Default)]
pub(super) struct Asked {
    pub(super) blocks: String,
    pub(super) lists: String,
}

// The sorts each list of `lists` takes of those `given`, with the refusal of a sort no list takes, and of two that each fit more than one
// list, where nothing says which is whose.
//
// # Errors
// That refusal, or a page that cannot be read.
fn taken<'g>(
    root: &Path,
    lists: &[&'static List],
    given: &'g [String],
) -> Result<Vec<Vec<&'g str>>, String> {
    let mut of = Vec::new();
    for list in lists {
        of.push(list.takes(root, given)?);
    }
    let uses = |at: usize| of.iter().flatten().filter(|(a, ..)| *a == at).count();
    let unclear = |took: &&Vec<(usize, &str, bool)>| {
        took.len() > 1 && took.iter().any(|(at, _, own)| !own && uses(*at) > 1)
    };
    if of.iter().any(|took| unclear(&took)) {
        return Err(format!("SORT=: `{}` can be read two ways, since one of them is a sort of more than one of its lists: say whose each is, as SORT=\"Hook: new, Rule text: changed\"", given.join(", ")));
    }
    let odd: Vec<&str> = (given.iter().enumerate())
        .filter(|(at, _)| uses(*at) == 0)
        .map(|(_, sort)| sort.as_str())
        .collect();
    if !odd.is_empty() {
        let all = sorts_of(root, lists)?;
        return Err(format!(
            "SORT=: `{}` is no sort of work of a question list its type attaches: {}",
            odd.join(", "),
            all.unwrap_or_else(|| "it attaches none that asks one".to_owned())
        ));
    }
    let sorts = |took: Vec<(usize, &'g str, bool)>| took.into_iter().map(|(_, s, _)| s).collect();
    Ok(of.into_iter().map(sorts).collect())
}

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
    let trial = performance && trial_wanted(root);
    let wanted = lists(SPEED)
        .into_iter()
        .filter(|l| performance && !l.carried(text));
    wanted
        .map(|l| l.attached(root, (&shown, &[]), trial))
        .collect()
}

// What a filing of the types `types` and the text `text` has of its question lists; `performance` is whether it gave `PERF=1`, `need` is whether `make task-add` itself files.
//
// # Errors
// Why it is refused: a sort not said, one that is none, or one that can be read two ways.
pub(super) fn asked(
    root: &Path,
    (types, text): (&str, &str),
    (env, performance): (Env, bool),
    need: bool,
) -> Result<Asked, String> {
    let given = env("TASK_SORT").unwrap_or_default();
    let given = one_line(&given);
    let given = given.split(',').map(str::trim).filter(|s| !s.is_empty());
    let given: Vec<String> = given.map(str::to_owned).collect();
    let speed = format!("{types}, {SPEED}");
    let all = lists(if performance { &speed } else { types });
    let ours: Vec<&List> = all.iter().copied().filter(|l| !l.carried(text)).collect();
    let taken = taken(root, &ours, &given)?;
    let (mut blocks, mut unsaid) = (String::new(), Vec::new());
    let trial = !ours.is_empty() && trial_wanted(root);
    for (list, sorts) in ours.iter().zip(&taken) {
        let ask = list.sorts(root)?.filter(|_| sorts.is_empty() && need);
        if let Some(ask) = ask {
            unsaid.push(ask);
        } else {
            blocks += &list.attached(root, (types, sorts), trial)?;
        }
    }
    if !unsaid.is_empty() {
        return Err(format!(
            "its questions go by the sort of work it is (502 T04): give SORT=, one of {}",
            unsaid.join(AND)
        ));
    }
    let names: Vec<&str> = all.iter().map(|l| l.of).collect();
    let lists = names.join(", ");
    Ok(Asked { blocks, lists })
}

// The sorts of each of `lists` that a filing says one of, as a refusal says them, or None where there is no such list.
fn sorts_of(root: &Path, lists: &[&'static List]) -> Result<Option<String>, String> {
    let all: Result<Vec<_>, String> = lists.iter().map(|l| l.sorts(root)).collect();
    let all: Vec<String> = all?.into_iter().flatten().collect();
    Ok(Some(all.join(AND)).filter(|s| !s.is_empty()))
}

// [`sorts_of`] the lists `types` attach.
//
// # Errors
// The page that cannot be read.
pub(super) fn sorts(root: &Path, types: &str) -> Result<Option<String>, String> {
    sorts_of(root, &lists(types))
}

// What is said of the types the signs of `line` show and `types`, those the filer settled on, lack; "" where they lack none. A list that
// `text`, the task's, carries already is not named. Told and never refused (a speed-up's words alone are asked about, [`super::speed_up`]): over the 140 tasks read, 37 of the 213 types the signs gave were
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
