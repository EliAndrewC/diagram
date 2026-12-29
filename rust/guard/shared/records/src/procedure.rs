// The procedure a task runs: a kind of task may have its own written procedure - an opening check, a working checklist with each step's
// pitfall, a close-out - in place of the default's plan section, `make decide` and plan review.
//
// - The tag, `[procedure: <name>]`, stands on a task's line, written by `make task-add PROCEDURE=<name>` after the line's leading tags,
//   beside `[kind: <change kind>/<domain>]` ([`karo_os::change_kind`]).
//   A line with no tag runs the default.
// - The file, `docs/process/procedures/<name>.md`, has the `## ` headings [`PARTS`] in that order, the first holding one `replaces:` line
//   (`replaces: plan review` or `replaces: nothing`), each part at least one step (a list line; its pitfall is a nested list line under
//   it, read as part of the step). The close-out of a `replaces: plan review` file names [`RECORDER`], or nothing would stand where the
//   plan review stood. `make quick` checks every file (`karo-gate check procedures`, by [`check`]).
// - A name with no file is accepted where it is one of [`LISTED`], its task running the default ([`find`] answers `None`), and refused
//   otherwise.
//
// It stands in this shared crate so that the gate's `make task-add` and `make builder-brief` read one form: [`of`]
// reads a line's tag, [`find`] a name's procedure, [`check`] every file.

use std::path::Path;

use crate::features::lookup;

pub mod close_out;
pub mod found_by;

// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[procedure: ";

// The procedure files' directory, under the tree's root.
pub const DIR: &str = "docs/process/procedures";

// The three parts, as the file's `## ` headings, in order.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
pub const PARTS: [&str; 3] = ["Opening check", "Working checklist", "Close-out"];

// The command a `replaces: plan review` file's close-out names: it records the close-out as the plan review's verdict is recorded.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
// PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review
pub const RECORDER: &str = "make procedure-close";

// The kinds with no procedure file yet: a task tagged with one runs the default, its opening check the plan review.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
pub const LISTED: [&str; 4] = ["research", "implementation", "tooling", "documentation"];

// What a procedure's opening line says of the plan review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replaces {
    // `replaces: plan review` - the task skips the plan section, `make decide` and the plan review; its close-out stands for them.
    PlanReview,
    // `replaces: nothing` - the plan review stays the task's opening check.
    Nothing,
}

// One procedure file, read: its name, its `replaces:` line and each part's text under its heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    pub name: String,
    pub replaces: Replaces,
    // The text under each of [`PARTS`]' headings, in order, its heading left out.
    pub parts: [String; 3],
}

// Is `name` written as a procedure's name: lowercase letters, digits and hyphens.
#[must_use]
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// The tag a line carries, read: `None` where it has none, `Some(Err)` where its name is not written as one.
#[must_use]
pub fn of(line: &str) -> Option<Result<String, String>> {
    let (_, rest) = line.split_once(OPEN)?;
    Some(match rest.split_once(']') {
        Some((inside, _)) if is_name(inside.trim()) => Ok(inside.trim().to_owned()),
        Some((inside, _)) => Err(format!(
            "`{}` is no procedure name (lowercase letters, digits and hyphens)",
            inside.trim()
        )),
        None => Err(format!("the tag {OPEN}...] has no closing `]`")),
    })
}

// `text`, the file of procedure `name`, read.
//
// # Errors
//
// A part missing or out of order, a part with no step, no `replaces:` line under the first or one saying neither form, or a
// `replaces: plan review` close-out naming no [`RECORDER`].
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
// PROCESS: PROCEDURE_BY_TASK_KIND.close_out_replaces_review
pub fn parse(name: &str, text: &str) -> Result<Procedure, String> {
    let mut heads: Vec<(String, String)> = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        match line.strip_prefix("## ") {
            Some(head) if !fenced => heads.push((head.trim().to_owned(), String::new())),
            _ => {
                if let Some((_, body)) = heads.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    let found: Vec<&str> = heads.iter().map(|(h, _)| h.as_str()).collect();
    if found != PARTS {
        return Err(format!(
            "its `## ` headings are {}, not the three parts in order: {}",
            if found.is_empty() {
                "none".to_owned()
            } else {
                found.join(", ")
            },
            PARTS.join(", ")
        ));
    }
    let replaces: Vec<&str> = heads[0]
        .1
        .lines()
        .filter_map(|l| l.trim().strip_prefix("replaces:"))
        .map(str::trim)
        .collect();
    let replaces = match replaces.as_slice() {
        ["plan review"] => Replaces::PlanReview,
        ["nothing"] => Replaces::Nothing,
        [] => return Err(format!("no `replaces:` line under `## {}`: write `replaces: plan review` or `replaces: nothing`", PARTS[0])),
        [one] => return Err(format!("`replaces: {one}` under `## {}` says neither `plan review` nor `nothing`", PARTS[0])),
        _ => return Err(format!("{} `replaces:` lines under `## {}`: write one", replaces.len(), PARTS[0])),
    };
    if let Some((head, _)) = heads
        .iter()
        .find(|(_, body)| !body.lines().any(|l| l.starts_with("- ")))
    {
        return Err(format!("`## {head}` holds no step (a list line `- `)"));
    }
    if replaces == Replaces::PlanReview && !heads[2].1.contains(RECORDER) {
        return Err(format!(
            "`replaces: plan review`, and its `## {}` names no `{RECORDER}`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`",
            PARTS[2]
        ));
    }
    let mut parts = heads.into_iter().map(|(_, body)| body);
    Ok(Procedure {
        name: name.to_owned(),
        replaces,
        parts: [(); 3].map(|()| parts.next().unwrap_or_default()),
    })
}

// Procedure `name` under the tree `root`: `Some` its file read, `None` a name of [`LISTED`] with no file (its task runs the default).
//
// # Errors
//
// A name not written as one, a name with neither a file nor a place on [`LISTED`], or a file [`parse`] refuses.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
pub fn find(root: &Path, name: &str) -> Result<Option<Procedure>, String> {
    if !is_name(name) {
        return Err(format!(
            "`{name}` is no procedure name (lowercase letters, digits and hyphens)"
        ));
    }
    let path = root.join(DIR).join(format!("{name}.md"));
    match std::fs::read_to_string(&path) {
        Ok(text) => parse(name, &text)
            .map(Some)
            .map_err(|why| format!("{DIR}/{name}.md: {why}")),
        Err(_) if LISTED.contains(&name) => Ok(None),
        Err(_) => Err(format!(
            "`{name}` has no procedure file ({DIR}/{name}.md) and is none of the kinds that run the default until theirs is written ({})",
            LISTED.join(", ")
        )),
    }
}

// Every procedure file under `root` checked ([`parse`]): the names read, or each refusal, one a file. A `.md` whose stem is no
// [`is_name`], such as a `CLAUDE.md`, is no procedure; no directory, no file.
//
// # Errors
//
// Each file [`parse`] refuses, `<DIR>/<file>: <why>`, in name order.
pub fn check(root: &Path) -> Result<Vec<String>, Vec<String>> {
    let mut names: Vec<String> = std::fs::read_dir(root.join(DIR))
        .map(|d| {
            d.filter_map(Result::ok)
                .filter_map(|e| {
                    e.file_name()
                        .to_str()?
                        .strip_suffix(".md")
                        .map(str::to_owned)
                })
                .filter(|n| is_name(n))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let refused: Vec<String> = names.iter().filter_map(|n| find(root, n).err()).collect();
    if refused.is_empty() {
        Ok(names)
    } else {
        Err(refused)
    }
}

// A conversion's own records in its feature's directory. Make targets write them, so they are in a conversion's scope by path alone;
// besides these, only the directories of [`FEATURE_RECORD_DIRS`] are. `make task-add` writes the task's line and its plan section, the
// archiving of finished tasks the two `-done` files, and `make arbiter-ruled` the row that rules on the close-out's own asks, beside
// its task or in `rulings/`.
pub const FEATURE_RECORDS: &[&str] = &[
    "tasks.md",
    "plan.md",
    crate::features::archive::PLAN_DONE,
    crate::features::archive::TASKS_DONE,
    crate::features::rulings::OLD,
];

// The directories in a feature's directory whose every file is a conversion's own record: the rulings', the parts plan.md and tasks.md
// roll over into, and the archive's. [`conversion_records`] lists each with a closing `/`.
pub const FEATURE_RECORD_DIRS: &[&str] = &[
    crate::features::rulings::FOLDER,
    crate::features::archive::plan_parts::DIR,
    crate::features::tasks::DIR,
    crate::features::archive::DIR,
];

// A conversion's own records outside its feature, each written by the checks a builder passes before its hand-in: the process claims
// triage's index and the blocks file its save writes beside it, then the research claims triage's index and the pages it
// judged at. [`process_records`] adds the project's own.
const PROCESS_RECORDS: &[&str] = &[
    "docs/process/claims-index.json",
    "docs/process/claims-blocks.json",
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
];

// [`PROCESS_RECORDS`], and those that the project's settings name: the procedure sections' words that the triage judged at, and the triages it
// skipped.
fn process_records() -> impl Iterator<Item = &'static str> {
    let named = ["section-words", "triage-skips"].into_iter();
    let project = named.filter_map(|key| karo_project::here().file(key));
    PROCESS_RECORDS.iter().copied().chain(project)
}

// Every own record of a conversion whose feature's directory is `dir`, that directory's path from the tree's root where it stands
// ([`crate::features::spec_dir::rel`]), as paths from the root; [`is_conversion_record`] knows them by the feature's name in either
// layout. The brief's opening check and the close-out's diff check read this one list, so the two hold one scope. A directory of
// [`FEATURE_RECORD_DIRS`] ends in `/`.
// PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope
#[must_use]
pub fn conversion_records(dir: &str) -> Vec<String> {
    FEATURE_RECORDS
        .iter()
        .map(|f| format!("{dir}/{f}"))
        .chain(FEATURE_RECORD_DIRS.iter().map(|d| format!("{dir}/{d}/")))
        .chain(process_records().map(str::to_owned))
        .collect()
}

// The file `path` is in the directory of the feature named `feature`, in either layout; none where it is in no such directory. The
// standalone tasks' home is a feature here (`standalone-tasks`), its files those that stand in its folder.
#[must_use]
pub fn file_in<'a>(feature: &str, path: &'a str) -> Option<&'a str> {
    if lookup::is_home(feature) {
        let home = lookup::standalone_home().path;
        return path.strip_prefix(&home)?.strip_prefix('/');
    }
    let read = lookup::read(path).filter(|r| r.unit == lookup::Unit::Feature(feature))?;
    Some(read.file)
}

// Whether `path` (from the tree's root, a closing `/` ignored) is one of the [`conversion_records`] of the feature named
// `feature`, in either layout: a record itself, a records directory, or a file under one. A standalone task's file, open or closed,
// is a record of every conversion's: `make task-add` files a finding there where the feature is full or closed.
// PROCESS: PROCEDURE_BY_TASK_KIND.one_decision_in_scope
#[must_use]
pub fn is_conversion_record(feature: &str, path: &str) -> bool {
    let path = path.trim_end_matches('/');
    let today = karo_text::logs_dir::today(path);
    if process_records().any(|p| p == today) {
        return true;
    }
    let task = |r: lookup::PathRead| matches!(r.unit, lookup::Unit::Standalone(_));
    if lookup::read(path).is_some_and(task) {
        return true;
    }
    let Some(file) = file_in(feature, path) else {
        return false;
    };
    let top = file.split('/').next().unwrap_or_default();
    FEATURE_RECORDS.contains(&file) || FEATURE_RECORD_DIRS.contains(&top)
}

// `title` with the tag of procedure `name` written after its leading bracketed tags, as the kind tag is.
#[must_use]
pub fn tagged(title: &str, name: &str) -> String {
    karo_os::change_kind::placed(title, &format!("{OPEN}{name}]"))
}

#[cfg(test)]
mod tests;
