// A TASK BUILT INSIDE ANOTHER TASK'S SECTION (feature 451 T307 part 2). A filed task whose work a builder did inside another task's
// reviewed section - T393 in T391, T398 in T394, T366 in T359, T395 and half of T297 in T313, T410 in T308 (2026-11-26/27) - had no
// way out: its plan stub stood unfilled, so its tick was refused (no review, no Approach block), and `make task-withdraw` refused it
// for its carried code. Its way out: the host's section says so in a line of its own, `Built here: T<n> - <what>`, which `make decide`
// holds to an open box with an unfilled stub ([`lint`](super::lint)'s `BuiltHere`) and the host's plan review therefore reads and
// rules on; and a landing of both (or of the task alone, its host already ticked) ticks it with ` built inside T<host>` appended to its
// box, its stub removed - the tick's own work, `l7r_gate_task_tick::tick`, which asks [`built_inside`] here.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::history::History;
use super::sections::{re, task_sections};
use super::status::{section_clear, section_current, RECORD};
use super::template::without_stub;

// Each `Built here:` line of a section ([`l7r_base::plan_text::built_here`], the form's one reading).
pub(super) use l7r_base::plan_text::built_here as named;

// Each `Built here: T<n> - ` of `section` that stands where no tick reads it - mid-line, or indented - outside a code span: (its span
// to its line's end, the task it names, the words from it to there). WHY (477 T466): 477 T424's section named T437 mid-line ("... no
// hand-in. Built here: T437 - the left count, filed by ..."), its hand-in no `make builder-done ALSO=`, so T437's tick found no host
// ([`built_inside`]) and was refused for its unfilled stub; `make decide` names the own-line form instead.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.built_here_stands`
pub(super) fn mid_line(section: &str) -> Vec<((usize, usize), String, String)> {
    static AT: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?:Built here|\*\*Built here\*\*): (T[0-9]+[a-z]?) - "));
    static CODE_SPAN: LazyLock<Regex> = LazyLock::new(|| re(r"`[^`\n]*`"));
    // a span blanked byte for byte, so each offset is the section's own
    let masked = CODE_SPAN.replace_all(section, |c: &fancy_regex::Captures<'_>| {
        " ".repeat(c[0].len())
    });
    AT.captures_iter(&masked)
        .map_while(Result::ok)
        .filter_map(|c| {
            let at = c.get(0)?.start();
            let line_start = section[..at].rfind('\n').map_or(0, |p| p + 1);
            if matches!(&section[line_start..at], "" | "- ") {
                return None;
            }
            let shown = section[at..].lines().next().unwrap_or_default().trim_end();
            Some(((at, at + shown.len()), c[1].to_owned(), shown.to_owned()))
        })
        .collect()
}

// What a host found by its hand-in's `also` list built ([`built_inside`]), as `make builder-done ALSO=` writes it in the commit.
pub const ALSO: &str = "built in full by this hand-in (make builder-done ALSO=)";

// The words the tick appends to a task's box built inside `host`: its line then ends ` built inside T<host>`.
#[must_use]
pub fn box_suffix(host: &str) -> String {
    format!(" built inside {host}")
}

// The task a box was BUILT INSIDE, or None: ticked, its line ending [`box_suffix`] - THE ONE RULE OF THE FORM, which the tick writes
// and the plan gate's scope reads as it reads a withdrawal (`l7r_records::features::withdrawn_box`): nothing was decided in the task's own
// section. Anchored at the line's end, so a title that only says the words (`a task built inside T391 ...`) is none.
#[must_use]
pub fn built_inside_box(line: &str) -> Option<&str> {
    static END: LazyLock<Regex> =
        LazyLock::new(|| re(r"^[ \t]*- \[[xX]\] .* built inside (T[0-9]+[a-z]?)[ \t\r\n]*$"));
    let found = END.captures(line).ok().flatten()?;
    found.get(1).map(|m| m.as_str())
}

// The task whose section names a task built inside it, and what its review says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    // The host task's id.
    pub task: String,
    // What the `Built here:` line says was built.
    pub what: String,
    // Its section carries a current CLEAR verdict, read as the archive reads one ([`task_current`] or [`section_clear`]).
    pub clear: bool,
    // Its section stands in plan-done.md (archived at its tick), not plan.md.
    pub archived: bool,
}

// The task whose section in `dir`'s plan.md - or plan-done.md, where its tick archived it before this task's - names `task` in a
// `Built here:` line; None where no section does. A task's own section naming itself is no host. The first found: plan.md's
// sections in id order, then plan-done.md's. Where none does, the task a hand-in carried under `make builder-done ALSO=` naming it
// ([`carried_by`], 477 T455), its `what` [`ALSO`], its verdict its own section's (not CLEAR where it has none).
#[must_use]
pub fn built_inside(dir: &Path, task: &str) -> Option<Host> {
    let by_line = |host: &str, section: &str| {
        (host != task)
            .then(|| named(section).into_iter().find(|(_, t, _)| t == task))
            .flatten()
            .map(|(_, _, what)| what)
    };
    if let Some(host) = hosted(dir, by_line) {
        return Some(host);
    }
    // 477 T455: no `Built here:` line, the hand-in that built it under `make builder-done ALSO=` names its carrier
    let carrier = carried_by(dir, task)?;
    let by_also = |host: &str, _: &str| (host == carrier).then(|| ALSO.to_owned());
    Some(hosted(dir, by_also).unwrap_or(Host {
        task: carrier,
        what: ALSO.to_owned(),
        clear: false,
        archived: false,
    }))
}

// The tasks `host`'s section in `dir`'s open plan names as built inside it, in its order, where that section carries a current CLEAR
// verdict; none where it does not, or no such section stands. Its hand-in ticks them with it (494 T79, the land crate's
// `hand_in/section_built.rs`), as it does those `make builder-done ALSO=` names.
#[must_use]
pub fn builds(dir: &Path, host: &str) -> Vec<String> {
    let by_host = |h: &str, section: &str| (h == host).then(|| section.to_owned());
    let found = hosted(dir, by_host).filter(|h| h.clear && !h.archived);
    let Some(Host { what: section, .. }) = found else {
        return Vec::new();
    };
    let tasks = named(&section).into_iter().map(|(_, t, _)| t);
    tasks.filter(|t| t != host).collect()
}

// The first task section of `dir`'s plan.md, then of plan-done.md, that `pick` takes (what it says was built), with its verdict.
fn hosted(dir: &Path, pick: impl Fn(&str, &str) -> Option<String>) -> Option<Host> {
    let read = |name: &str| super::once::text(&dir.join(name));
    let plan_path = dir.join("plan.md");
    let review: serde_json::Value =
        serde_json::from_str(&read(RECORD)).unwrap_or(serde_json::Value::Null);
    let history = History::new(&plan_path, "HEAD");
    // an archived section is read without history: its text moved byte for byte, so its recorded digest still holds
    for (text, history, archived) in [
        (read("plan.md"), Some(&history), false),
        (super::once::plan_done(dir), None, true),
    ] {
        for (host, section) in task_sections(&text) {
            let Some(what) = pick(&host, &section) else {
                continue;
            };
            // an archived host's verdict may stand in the review's parts (462 T545), read for that host alone
            let merged;
            let review = if archived {
                merged = l7r_records::features::archive::review(
                    &l7r_records::features::archive::files(dir),
                    &host,
                );
                &merged
            } else {
                &review
            };
            let clear = section_current(review, &text, &host, &section, history)
                || section_clear(review, &section, history);
            return Some(Host {
                task: host,
                what,
                clear,
                archived,
            });
        }
    }
    None
}

// THE CARRIER OF A TASK BUILT UNDER `make builder-done ALSO=` (477 T455): the first task of the last `done` line of the pool's log
// (`l7r_base::names::POOL_LOG`, in the git common directory) whose `also` list names `task` of `dir`'s feature - bare, or as
// `<feature>:T<n>` - its own task of that feature. WHY: ALSO writes its `Built here:` line in the commit alone, and 477 T436's
// section named T441 and T442 only mid-line, so their ticks at promotion (check-2464, 2026-12-13) found no host and were refused
// for their unfilled stubs, owed again at every promotion.
fn carried_by(dir: &Path, task: &str) -> Option<String> {
    also_lines(dir)
        .into_iter()
        .rev()
        .find_map(|(carrier, also)| also.iter().any(|t| t == task).then_some(carrier))
}

// THE TASKS `host`'S HAND-INS CARRIED UNDER `make builder-done ALSO=` (495 T73): each task of `dir`'s feature the `also` list of a
// `done` line whose carrier ([`carried_by`]'s reading) is `host` names, in the log's order, once each. `make tick` of the host ticks
// those still open after it: a procedure task's hand-in leaves its own box open for its close-out, and what it built with ALSO=
// waits with it (the land crate's `hand_in/own_tick.rs`). WHY: 495 T68's hand-in on 2026-12-20 was refused for ALSO=T05, its tick
// finding no host - the `done` line is written after the tick - and asking T05's own unfilled section; the session withdrew T05.
#[must_use]
pub fn carried(dir: &Path, host: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let lines = also_lines(dir)
        .into_iter()
        .filter(|(carrier, _)| carrier == host);
    for t in lines.flat_map(|(_, also)| also) {
        if !out.contains(&t) && t != host {
            out.push(t);
        }
    }
    out
}

// Each `done` line of the pool's log with an `also` list, in order: (its carrier, the first of its tasks of `dir`'s feature; the
// tasks of that feature its `also` names), its ids bare. A line carrying no task of the feature is none.
fn also_lines(dir: &Path) -> Vec<(String, Vec<String>)> {
    let Some(name) = dir.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return Vec::new();
    };
    let number = name.split('-').next().unwrap_or_default();
    let Some(common) = l7r_base::layout::common_dir(dir) else {
        return Vec::new();
    };
    let log = common.join(l7r_base::names::POOL_LOG);
    let lines = l7r_lane::lane_log::lines_with(&log, &["\"also\""]);
    lines
        .iter()
        .filter(|l| l["event"] == "done")
        .filter_map(|l| {
            let (feature, tasks) = l["detail"].as_str()?.split_once(' ')?;
            let own = |t: &str| {
                let (f, t) = l7r_base::names::own(feature, t);
                (f == number).then(|| t.to_owned())
            };
            let also = l["also"]
                .as_array()?
                .iter()
                .filter_map(serde_json::Value::as_str);
            let also: Vec<String> = also.filter_map(own).collect();
            Some((tasks.split(',').find_map(own)?, also))
        })
        .collect()
}

// What `make decide` says of each `Built here:` line of `section`, the plan of `members`: (its span, why it does not stand). A line
// stands where it names an OPEN box of tasks.md whose plan section is its unfilled stub or none ([`without_stub`]) - or, the section
// decided again later, a box already ticked built inside one of `members` ([`built_inside_box`]). WHY judged here: the host's review
// is the only one the absorbed task's work gets, so the line must name a task whose landing would remove nothing anybody decided.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.built_here_stands`
pub(super) fn decide_findings(
    spec_dir: &Path,
    section: &str,
    members: &[String],
) -> Vec<((usize, usize), String)> {
    let read = |name: &str| super::once::text(&spec_dir.join(name));
    let (plan, tasks) = (
        read("plan.md"),
        read("tasks.md") + &super::once::tasks_done(spec_dir),
    );
    let mut out = Vec::new();
    for (at, task, _) in named(section) {
        // the line as written, either form: the span and the quote are its own
        let shown = section[at..].lines().next().unwrap_or_default().trim_end();
        let span = (at, at + shown.len());
        let boxed = tasks.lines().find(|l| {
            l.starts_with("- [")
                && l.get(6..)
                    .is_some_and(|r| r.split_whitespace().next() == Some(&task))
        });
        let why = match boxed {
            _ if members.contains(&task) => format!("{task} is a task this section itself decides"),
            None => format!("{task} is no filed task of tasks.md or tasks-done.md"),
            Some(line) if line.starts_with("- [ ] ") => {
                if without_stub(&plan, &task).is_ok() {
                    continue;
                }
                format!("{task}'s plan section has been filled in: a task built here keeps only its unfilled stub, which its landing removes - empty it back to its template, or decide it on its own and drop this line")
            }
            Some(line) => {
                if built_inside_box(line).is_some_and(|h| members.iter().any(|m| m == h)) {
                    continue;
                }
                format!("{task} is ticked, and not built inside this section's task - it decides nothing here")
            }
        };
        out.push((span, format!("{why}: '{shown}'")));
    }
    out
}

#[cfg(test)]
mod tests;
