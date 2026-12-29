// The GM's words on a task's own line of `tasks.md`, which `request.md` must hold before a plan review is dispatched.
//
// WHY: a plan review takes the GM's words from `request.md` alone - it reads nothing in the repository, and its bundle shows the task's
// line only as the session's account of them - so a task whose words were relayed onto its line of `tasks.md` and nowhere else comes back
// NOT-REVIEWABLE, a round spent. This rule reads the words quoted on the task line; those only cited there by reference it does not see,
// since no script can follow them.

use std::path::Path;

use super::{absent, folded, gm_quotes, line_at, trimmed_span, GM};

// The fewest words a quoted span holds to be read as the GM's own (a GUESS knob): a shorter span on a task line is a term in
// quotes ('other', 'sounds good') far more often than a request.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.task_line_held`
pub(super) const MIN_WORDS: usize = 4;
// How far past "the GM", or past the quote before, a single quote may open, in characters (a GUESS knob): the task lines' form is
// `(the GM, 2026-11-26: '...')`, and a second quote follows the first after a few words.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.task_line_held`
pub(super) const REACH: usize = 80;

// `task`'s box line of `tasks` (a plan review's bundle carries it too: `bundle/task_lines.rs`).
pub(in crate::plan) fn line_of<'t>(tasks: &'t str, task: &str) -> Option<&'t str> {
    tasks.lines().find(|l| {
        ["- [ ] ", "- [x] ", "- [X] "]
            .iter()
            .filter_map(|b| l.strip_prefix(b))
            .filter_map(|rest| rest.strip_prefix(task))
            .any(|after| !after.starts_with(|c: char| c.is_alphanumeric()))
    })
}

// Each single-quoted span that follows "the GM" on `line`. A quote opens at a `'` no letter precedes (so "the GM's" opens none) and
// closes at a `'` no letter follows (so "don't" closes none); a plural's `'` before a space closes it early, and what was read is
// still his words.
fn single_quoted(line: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut out: Vec<String> = Vec::new();
    for m in GM.find_iter(line).map_while(Result::ok) {
        let from = chars.partition_point(|(at, _)| *at < m.end());
        let (mut open, mut gap) = (None, 0);
        for i in from..chars.len() {
            let (at, ch) = chars[i];
            let prev = chars[i - 1].1;
            let next = chars.get(i + 1).map_or(' ', |c| c.1);
            match open {
                None if ch == '\'' && !prev.is_alphanumeric() && !next.is_whitespace() => {
                    open = Some(at + 1);
                }
                None => {
                    gap += 1;
                    if gap > REACH {
                        break;
                    }
                }
                Some(start) if ch == '\'' && !next.is_alphanumeric() && !prev.is_whitespace() => {
                    let quote = line[start..at].to_owned();
                    if !out.contains(&quote) {
                        out.push(quote);
                    }
                    (open, gap) = (None, 0);
                }
                Some(_) => {}
            }
        }
    }
    out
}

// Where the title of `task`'s own file in the feature directory `d` stands (`tasks/F451.T3.md:3`), and that line; none where the task is
// a line of `tasks.md`. A standalone task's own file is its request, so its title is held to none.
fn title_of(d: &Path, task: &str) -> Option<(String, String)> {
    use karo_records::features::{lookup::is_home_dir, task_view};
    if is_home_dir(d) {
        return None;
    }
    let files = super::super::once::files(d);
    let path = task_view::on_disk(d, task_view::holding(&files, task)?);
    let text = karo_base::held::read(&path)?;
    let at = text.lines().position(|l| l.starts_with("title: "))?;
    let rel = path.strip_prefix(d).unwrap_or(&path).display();
    Some((
        format!("{rel}:{}", at + 1),
        text.lines().nth(at)?.to_owned(),
    ))
}

// (its file and line, the task, the quote) for each span of the GM's words on a task's line of `tasks.md` that `request.md` does not
// hold. The
// same words quoted twice on one line are one finding: their place is the same.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.task_line_held`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.all_at_once`
pub(super) fn missing(spec_dir: &Path, tasks: &[String]) -> Vec<(String, String, String)> {
    // the whole request, its parts too where it is split
    let whole =
        karo_records::features::archive::request::full_with(spec_dir, super::super::once::text);
    let req = folded(&whole);
    let name = karo_records::features::tasks::OPEN;
    let text = karo_base::held::read(&spec_dir.join(name)).unwrap_or_default();
    let mut out = Vec::new();
    for task in tasks {
        let own = title_of(spec_dir, task);
        let (at, line) = if let Some((at, title)) = &own {
            (at.clone(), title.as_str())
        } else if let Some(line) = line_of(&text, task) {
            let (start, _) = trimmed_span(&text, line);
            (format!("{name}:{}", line_at(&text, start)), line)
        } else {
            continue;
        };
        let double = gm_quotes(line).into_iter().map(|(_, q)| q);
        for quote in single_quoted(line).into_iter().chain(double) {
            let found = (at.clone(), task.clone(), quote);
            if folded(&found.2).split_whitespace().count() >= MIN_WORDS
                && absent(&found.2, &req)
                && !out.contains(&found)
            {
                out.push(found);
            }
        }
    }
    out
}
