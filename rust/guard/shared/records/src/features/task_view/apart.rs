// The section of an open task in a plan's own text, `plan.md` or a part of it, which no reader takes for the task's: that is its file's
// text alone. A finished task's section there is read still: a repair of a ticked task writes one (`docs/instructions/builder/fix.md`).
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use karo_os::plan_text::led_spans;

use super::super::task_file::Listed;
use super::super::tasks::id_key;
use super::own_id;

// A task's id, and the bytes of a section headed by it.
type Place = (String, (usize, usize));

// Each place of `plan`, a plan's own text, headed by an open task of `files`, in order, none inside another.
#[must_use]
pub fn sections_of(plan: &str, files: &[Listed]) -> Vec<Place> {
    let open = files.iter().filter(|f| f.open);
    led_by(plan, &open.map(|f| id_key(own_id(f))).collect::<Vec<_>>())
}

// [`sections_of`] of the tasks whose [`id_key`]s are `open`.
fn led_by(plan: &str, open: &[String]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    if open.is_empty() {
        return out;
    }
    for (ids, (from, to)) in led_spans(plan) {
        let id = ids.iter().find(|id| open.contains(&id_key(id)));
        let inside = out.last().is_some_and(|(_, last)| from < last.1);
        if let Some(id) = id.filter(|_| !inside) {
            out.push(((*id).to_owned(), (from, to)));
        }
    }
    out
}

// `plan`, a plan's own text, without the sections of the open tasks of `files`: what every reader takes. spec-lint names such a section.
#[must_use]
pub fn apart(plan: &str, files: &[Listed]) -> String {
    without(plan, &sections_of(plan, files))
}

// [`apart`] by the ids of the open tasks, for a reader that has a feature's list and not its files.
#[must_use]
pub fn apart_from(plan: &str, open: &[&str]) -> String {
    let open: Vec<String> = open.iter().map(|id| id_key(id)).collect();
    without(plan, &led_by(plan, &open))
}

fn without(plan: &str, sections: &[Place]) -> String {
    let mut out = String::with_capacity(plan.len());
    let mut at = 0;
    for (_, (from, to)) in sections {
        out.push_str(&plan[at..*from]);
        at = *to;
    }
    out + &plan[at..]
}

// Where byte `at` of [`apart`]'s text stands in `plan`.
#[must_use]
pub fn place_apart(plan: &str, files: &[Listed], at: usize) -> usize {
    let mut at = at;
    for (_, (from, to)) in sections_of(plan, files) {
        if at < from {
            break;
        }
        at += to - from;
    }
    at
}

#[cfg(test)]
mod tests;
