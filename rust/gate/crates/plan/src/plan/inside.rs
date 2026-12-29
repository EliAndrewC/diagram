// A TASK BUILT INSIDE ANOTHER TASK'S SECTION: a filed task whose work a builder did inside another task's reviewed section. Its own plan
// stub stands unfilled, or its own file says only what its filing wrote (S2576), so its tick would be refused (no review, no Approach block), and `make task-withdraw` refuses it for its
// carried code. Its way out: the host's section says so in a line of its own, `Built here: T<n> - <what>`, which `make decide` holds to
// an open box whose section nobody has worked on ([`lint`](super::lint)'s `BuiltHere`) and which the host's plan review therefore reads and rules on.
// A landing of both (or of the task alone, its host already ticked) then ticks it with ` built inside T<host>` appended to its box, its
// stub removed - the tick's own work, `karo_gate_task_tick::tick`, which asks [`built_inside`] here.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::builder_pool;

use super::filed::unworked;
use super::history::History;
use super::sections::{re, task_sections};
use super::status::{section_clear, section_current};

// Each `Built here:` line of a section ([`karo_os::plan_text::built_here`], the form's one reading).
pub(super) use karo_os::plan_text::built_here as named;

// Each `Built here: T<n> - ` of `section` that stands where no tick reads it - mid-line, or indented - outside a code span: (its span to
// its line's end, the task it names, the words from it to there). Written so, the line leaves the named task's tick no host
// ([`built_inside`]), and the tick is refused for the task's unfilled stub, so `make decide` asks for the own-line form.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.built_here_stands`
pub(super) fn mid_line(section: &str) -> Vec<((usize, usize), String, String)> {
    static AT: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?:Built here|\*\*Built here\*\*): ([ST][0-9]+[a-z]?) - "));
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
// and the plan gate's scope reads as it reads a withdrawal (`karo_records::features::withdrawn_box`): nothing was decided in the task's own
// section. Anchored at the line's end, so a title that only says the words (`a task built inside T391 ...`) is none.
#[must_use]
pub fn built_inside_box(line: &str) -> Option<&str> {
    static END: LazyLock<Regex> =
        LazyLock::new(|| re(r"^[ \t]*- \[[xX]\] .* built inside ([ST][0-9]+[a-z]?)[ \t\r\n]*$"));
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
    // Its section carries a current CLEAR verdict, read as the archive reads one ([`task_current`] or [`section_clear`]), or is one no
    // review is owed for ([`super::checklist::unreviewed`]): no verdict will ever stand on it, and the host's own tick holds it to its word.
    pub clear: bool,
    // Its section stands in plan-done.md (archived at its tick), not plan.md.
    pub archived: bool,
    // Its section's whole text, from wherever it stands; "" where it has none.
    pub section: String,
}

// The task whose section in `dir`'s plan.md - or plan-done.md, where its tick archived it before this task's - names `task` in a
// `Built here:` line. A task's own section naming itself is no host. The first found: plan.md's sections in id order, then
// plan-done.md's. Where no section names it, the task whose hand-in carried it under `make builder-done ALSO=` ([`carried_by`]), its
// `what` [`ALSO`], its verdict its own section's (not CLEAR where it has none); None where no hand-in did either.
#[must_use]
pub fn built_inside(dir: &Path, task: &str) -> Option<Host> {
    let by_line = |host: &str, section: &str| {
        (host != task)
            .then(|| named(section).into_iter().find(|(_, t, _)| t == task))
            .flatten()
            .map(|(_, _, what)| what)
    };
    // most tasks no line names, and the texts are megabytes: cut into sections only where one does
    let said = |text: &str| named(text).iter().any(|(_, t, _)| t == task);
    if let Some(host) = hosted(dir, said, by_line) {
        return Some(host);
    }
    // no `Built here:` line: the hand-in that built it under `make builder-done ALSO=` names its carrier
    let carrier = carried_by(dir, task)?;
    let by_also = |host: &str, _: &str| (host == carrier).then(|| ALSO.to_owned());
    Some(hosted(dir, |_| true, by_also).unwrap_or(Host {
        task: carrier,
        what: ALSO.to_owned(),
        clear: false,
        archived: false,
        section: String::new(),
    }))
}

// The tasks `host`'s section in `dir`'s open plan names as built inside it, in its order, where that section carries a current CLEAR
// verdict or owes none ([`Host::clear`]); none where it does not, or no such section stands. Its hand-in ticks them with it (the
// `land_hand_in` crate's `hand_in/section_built.rs`), as it does those `make builder-done ALSO=` names.
#[must_use]
pub fn builds(dir: &Path, host: &str) -> Vec<String> {
    // a section that names none is passed over before its verdict is read
    let by_host = |h: &str, section: &str| {
        (h == host && !named(section).is_empty()).then(|| section.to_owned())
    };
    let found = hosted_in(dir, false, |text| !named(text).is_empty(), by_host);
    let found = found.filter(|h| h.clear);
    let Some(Host { what: section, .. }) = found else {
        return Vec::new();
    };
    let tasks = named(&section).into_iter().map(|(_, t, _)| t);
    tasks.filter(|t| t != host).collect()
}

// Whether the section of one of the standalone tasks `hosts`, `home` their home, names a task built inside it, whatever its review says.
// It reads the files of those tasks and of the tasks they name, never the home's thousands, so a caller asks it before [`builds`], which
// reads them all. The hold is its own: call it inside none, or the short list would be served to whoever asks next.
#[must_use]
pub fn standalone_builds(home: &Path, hosts: &[&str]) -> bool {
    super::once::held(|| {
        karo_records::features::task_view::hold_named(home, hosts);
        let sections = super::once::sections(home);
        let mut own = hosts.iter().filter_map(|h| sections.get(*h));
        own.any(|s| !named(s).is_empty())
    })
}

// The first task section of `dir`'s plan.md, then of plan-done.md, that `pick` takes (what it says was built), with its verdict. A text
// `said` is false of holds no such section, and is not cut into sections.
fn hosted(
    dir: &Path,
    said: impl Fn(&str) -> bool,
    pick: impl Fn(&str, &str) -> Option<String>,
) -> Option<Host> {
    super::once::held(|| {
        hosted_in(dir, false, &said, &pick).or_else(|| hosted_in(dir, true, &said, &pick))
    })
}

// [`hosted`] of plan-done.md where `archived`, else of plan.md, the other not read.
fn hosted_in(
    dir: &Path,
    archived: bool,
    said: impl Fn(&str) -> bool,
    pick: impl Fn(&str, &str) -> Option<String>,
) -> Option<Host> {
    let plan_path = dir.join("plan.md");
    let text = if archived {
        super::once::plan_done(dir)
    } else {
        super::once::text(&plan_path)
    };
    if !said(&text) {
        return None;
    }
    let (host, section, what) = task_sections(&text)
        .into_iter()
        .find_map(|(host, section)| pick(&host, &section).map(|what| (host, section, what)))?;
    // what judges a verdict is read only once a host is found, which most tasks have none of
    let history = History::new(&plan_path, "HEAD");
    // an archived section is read without history: its text moved byte for byte, so its recorded digest still holds
    let history = Some(&history).filter(|_| !archived);
    let splits = super::status::splits_of(&text, history);
    // an archived host's verdict may stand in the review's parts, read for that host alone
    let review = if archived {
        karo_records::features::archive::review(
            &karo_records::features::archive::files(dir),
            super::status::reviewed(dir),
            &host,
        )
    } else {
        super::once::record(dir).as_ref().clone()
    };
    // the last archived section, where closed task files follow it, ends in the blank line `with_sections` parts them by, which its review
    // never read (527 T23's hand-in, refused 2026-12-25): judged as it stands, then without that line
    let bare = section.strip_suffix('\n').filter(|_| archived);
    let clear = super::checklist::unreviewed(&section)
        || [Some(section.as_str()), bare]
            .into_iter()
            .flatten()
            .any(|s| {
                section_current(&review, &text, &host, s, history, &splits)
                    || section_clear(&review, s, history)
            });
    Some(Host {
        task: host,
        what,
        clear,
        archived,
        section,
    })
}

// THE CARRIER OF A TASK BUILT UNDER `make builder-done ALSO=`: the first task of the last `done` line of the pool's log
// (`karo_text::names::POOL_LOG`, in the git common directory) whose `also` list names `task` of `dir`'s feature - bare, or as
// `<feature>:T<n>` - its own task of that feature. ALSO writes its `Built here:` line in the commit alone, so a host's section may hold
// none, and the task's tick would then be refused for its unfilled stub.
fn carried_by(dir: &Path, task: &str) -> Option<String> {
    also_lines(dir)
        .into_iter()
        .rev()
        .find_map(|(carrier, also)| also.iter().any(|t| t == task).then_some(carrier))
}

// THE TASKS `host`'S HAND-INS CARRIED UNDER `make builder-done ALSO=`: each task of `dir`'s feature that the `also` list of a `done` line
// names whose carrier ([`carried_by`]'s reading) is `host`, in the log's order, once each. `make tick` of the host ticks those still open
// after it: a procedure task's hand-in leaves its own box open for its close-out, and what it built with ALSO= waits with it (the
// `land_hand_in` crate's `hand_in/own_tick.rs`). They cannot be ticked at the hand-in: their tick asks for the host's close-out, which runs
// only after it.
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
    let Some(common) = karo_text::layout::common_dir(dir) else {
        return Vec::new();
    };
    let lines = karo_lane::lane_log::kept::pool_lines(&common, &["\"also\""]);
    lines
        .iter()
        .filter(|l| l["event"] == "done")
        .filter_map(|l| {
            let (feature, tasks) = l["detail"].as_str()?.split_once(' ')?;
            let own = |t: &str| {
                let (f, t) = karo_text::names::own(feature, t);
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

// The builder's tree that holds `task` of `spec_dir`'s feature, or None: none holds it, or the one that does holds one of `members`
// too, so the section's own builder has both.
fn held_elsewhere(spec_dir: &Path, task: &str, members: &[String]) -> Option<PathBuf> {
    let common = karo_text::layout::common_dir(spec_dir)?;
    let feature = spec_dir.file_name()?.to_str()?;
    let holder = |t: &str| builder_pool::holding(&common, feature, t);
    holder(task).filter(|tree| !members.iter().any(|m| holder(m).as_ref() == Some(tree)))
}

// What `make decide` says of each `Built here:` line of `section`, the plan of `members`: (its span, why it does not stand). A line
// stands where it names an OPEN box of tasks.md whose plan section is its unfilled stub, none, or what its filing wrote ([`unworked`]) - or, the section
// decided again later, a box already ticked built inside one of `members` ([`built_inside_box`]). WHY judged here: the host's review
// is the only one the absorbed task's work gets, so the line must name a task whose landing would remove nothing anybody decided.
// Nor does it stand where another builder's tree holds the task ([`held_elsewhere`]): its hand-in would tick the box under that builder.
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
            None => format!("{task} is no filed task of this feature"),
            Some(line) if line.starts_with("- [ ] ") => {
                if let Some(tree) = held_elsewhere(spec_dir, &task, members) {
                    format!("{task} is held by another builder's tree ({}), which would build it a second time - drop this line and leave {task} to that builder", tree.display())
                } else if unworked(spec_dir, &plan, &task) {
                    continue;
                } else {
                    format!("{task}'s plan section has been filled in: a task built here keeps only its unfilled stub or the text it was filed with - put that back, or decide it on its own and drop this line")
                }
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
