// THE SUM OF A SPEED-UP THAT NO LIST ASKS FOR: a small change, or a task filed with no Speed-up list, answers the list's question on what the
// work should take in one line of its section, `**Should take.** ...` ([`FORM`]), a task built inside another's under `**Should take, for
// <task>.**`. The question answered in the list does as well.
//
// WHAT CAN BE TOLD HERE is that the line holds the figures of a sum at all. Whether they are one is ruled by somebody other than its author:
// the plan's reviewer, or for a small change of a process rule the run on landed changes. Both are given [`JUDGED`].
//
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::plan_text::task_sections;
use karo_records::features::task_view;

use super::super::super::{once, sections::re};
use super::super::{has, AFTER, ANSWER, SPEED};
use super::unfinished::{missing, SHOULD_TAKE};
use super::{fault, read, said_in, UNSETTLED};

// The rule a task that mends a refused sum serves.
pub const SERVES: &str = "serves TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another";
// The name a verdict's decision on the sum goes by.
pub const DECISION: &str = "Should take";
// The line's opening, which every refusal over it holds.
pub const MARK: &str = "`**Should take.**";
const FORM: &str = "`**Should take.** <each thing read, started, computed or written, with its size or count and its rate, and the sum in processor seconds>; <n> times above`";
// The least a sum holds: one thing's size, its rate, and what they come to.
// PROCESS: GUESS
const FIGURES: usize = 3;

// What the judge of a sum is told, the reviewer's MANIFEST and the daily run's alike.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another
pub const JUDGED: &str = "THE SUM OF A SPEED-UP. Rule on what the work should take, as a decision whose id is `Should take`: the line `**Should take.**`, or the answer to\nquestion 12 of the Speed-up list. It is `narrowing` and NOT LEGITIMATE for any of three reasons, named in its `why`: (1) a time with no size or\ncount beside each thing it is made of; (2) another's figure (a title's, the GM's, another task's) without its sum; (3) what the work takes today, or\na part of that. A rough rate is no fault, nor is a count of the pieces needed in place of a time. A figure in the task's title is words, never the aim.\n\n";

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^\*\*Should take(?:, for ([\w.]+))?\.\*\*[ \t]+([^\n]*(?:\n[^\n#*][^\n]*)*)")
});
// the digits of a task's id or a date are no figure
static FIGURE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<![\w.,-])\d[\d,]*(?:\.\d+)?(?!-\d\d-\d\d|\d)"));

// What the line of `section` says, the one of the task `whose` built inside it, or the section's own.
fn line<'t>(section: &'t str, whose: Option<&str>) -> Option<&'t str> {
    let mut all = LINE.captures_iter(section).map_while(Result::ok);
    let own = all.find(|c| c.get(1).map(|m| m.as_str()) == whose)?;
    own.get(2).map(|m| m.as_str().trim())
}

// The two answers of the list's own question in `section`, before the work and after it.
fn listed<'t>(section: &'t str, whose: Option<&str>) -> Option<(&'t str, &'t str)> {
    let blocks = read(section);
    let mut own = blocks
        .iter()
        .filter(|b| b.whose == whose && b.of.eq_ignore_ascii_case(SPEED));
    let asked = own.find_map(|b| b.asked.iter().find(|q| q.n == SHOULD_TAKE))?;
    Some((
        said_in(section, asked, ANSWER),
        said_in(section, asked, AFTER),
    ))
}

// The sum that `section` gives for its own task, "" where it gives none.
#[must_use]
pub fn sum_of(section: &str) -> &str {
    let said = line(section, None).or_else(|| listed(section, None).map(|(before, _)| before));
    said.map(str::trim)
        .filter(|s| !s.starts_with('<'))
        .unwrap_or_default()
}

// Whether a reviewer of `text` has a sum to rule on.
pub(in crate::plan) fn holds_sum(text: &str) -> bool {
    LINE.is_match(text).unwrap_or(false) || text.contains(&format!(" Questions: {SPEED},"))
}

// What is wrong with the line `said` of `task`, `done` asking what it came to as well.
fn line_fault(said: &str, task: &str, done: bool) -> Option<&'static str> {
    if said.is_empty() || said.starts_with('<') {
        return Some("is not written");
    }
    if said.to_lowercase().contains(UNSETTLED) {
        let open = fault(said);
        return open.or_else(|| missing(said, task).filter(|_| done));
    }
    // what stands above is no part of the sum
    let sum = said.rsplit_once(';').map_or(said, |(sum, rest)| {
        if rest.contains("times above") {
            sum
        } else {
            said
        }
    });
    if FIGURE.find_iter(sum).map_while(Result::ok).count() < FIGURES {
        return Some("holds no sum: a size or a count, a rate and what they come to are three figures at the least");
    }
    missing(said, task).filter(|_| done)
}

// The section `task` is answered in: its own, or that of the task `host` it is built in.
fn section_of(dir: &Path, task: &str, host: Option<&str>) -> String {
    let at = host.unwrap_or(task);
    let open = task_sections(&once::text(&dir.join("plan.md"))).remove(at);
    open.or_else(|| task_sections(&once::plan_done(dir)).remove(at))
        .unwrap_or_default()
}

// The line `task` holds as it stands, "" for none: what tells one refusal over it from the next.
#[must_use]
pub fn line_now(dir: &Path, task: &str, host: Option<&str>) -> String {
    let section = section_of(dir, task, host);
    line(&section, host.map(|_| task))
        .unwrap_or_default()
        .to_owned()
}

// Why `task`, a speed-up by its type, is held for its sum, or None. `lists` where its question lists are asked as well, which then judge the
// question themselves wherever it stands.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another
pub(super) fn owed(
    dir: &Path,
    task: &str,
    host: Option<&str>,
    done: bool,
    lists: bool,
) -> Option<String> {
    let files = once::files(dir);
    let file = task_view::holding(&files, task).and_then(|f| f.task.as_ref().ok())?;
    if !has(file.work_type.as_deref().unwrap_or_default(), SPEED) {
        return None;
    }
    let section = section_of(dir, task, host);
    let whose = host.map(|_| task);
    let in_list = listed(&section, whose);
    if lists && in_list.is_some() {
        return None;
    }
    let settled = |(before, after): (&str, &str)| {
        let open = fault(before).is_some();
        let far = done && (fault(after).is_some() || missing(after, task).is_some());
        !open && !far
    };
    let said = line(&section, whose);
    if said.is_none() && in_list.is_some_and(settled) {
        return None;
    }
    let why = line_fault(said.unwrap_or_default(), task, done)?;
    let form = whose.map_or_else(
        || FORM.to_owned(),
        |t| FORM.replace("take.", &format!("take, for {t}.")),
    );
    let due = if done {
        ""
    } else {
        " (what stands after the `;` is due at the hand-in)"
    };
    Some(format!("{task} is a speed-up, and its line {MARK}` {why}. Write in the section, as one line, {form}{due}. A figure in the title is no aim"))
}

#[cfg(test)]
mod tests;
