// Each reviewed task's own line of `tasks.md`, the bundle's `task-lines.md`.
//
// A plan review reads the bundle and nothing in the repository, and a section that cites the GM by reference - to `docs/gm-rulings.md`, to
// "the pre-filter request", to an approval under another heading - names a record the bundle does not hold. The task-line rule
// (`rust/gate/crates/plan/src/plan/lint/task_line.rs`) cannot see it: it reads quotes, and a reference quotes nothing. The task's line is
// where the session wrote what it was asked, so the bundle carries it - marked as the session's build of the GM's words, never his words
// verbatim, which stay `request.md`'s.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::lint::task_line::line_of;
use super::super::sections::re;

// The task a block's key names: `the section of T16` (`make decide`'s) or a heading, `### T16 Approach (checklist part A)` (a changed
// block's, `make plan-delta`'s).
static KEY_TASK: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:the section of |#+ )([ST]\d+[a-z]?)\b"));

// The bundle's `task-lines.md`: each task the blocks' keys name, its box line of `tasks.md` as the file holds it, under a heading that says
// whose words they are; None when the keys name no task (a plan-wide block), so that bundle stays lean.
pub(super) fn task_lines(spec_dir: &Path, under: &[(String, String)]) -> Option<String> {
    let mut tasks: Vec<String> = Vec::new();
    for (key, _) in under {
        if let Some(c) = KEY_TASK.captures(key).ok().flatten() {
            if !tasks.contains(&c[1].to_owned()) {
                tasks.push(c[1].to_owned());
            }
        }
    }
    if tasks.is_empty() {
        return None;
    }
    let boxes = super::super::once::text(&spec_dir.join("tasks.md"));
    let lines: String = tasks
        .iter()
        .map(|t| {
            line_of(&boxes, t).map_or_else(
                || format!("{t}: no line of tasks.md names it\n"),
                |l| format!("{l}\n"),
            )
        })
        .collect();
    Some(format!("# Each reviewed task's line of tasks.md: the session's build of the GM's words, never his words verbatim (those are request.md's)\n\n{lines}"))
}

#[cfg(test)]
mod tests;
