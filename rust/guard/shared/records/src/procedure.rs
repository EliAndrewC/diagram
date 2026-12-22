// THE PROCEDURE A TASK RUNS (feature 485 T02, plan D1 and D2; spec US1 scenarios 1-3, FR-001, FR-003): a kind of task with its own
// written procedure - an opening check, a working checklist with each step's pitfall, a close-out - in place of the default's plan
// section, `make decide` and plan review (the GM's proposal, `specs/485-task-procedures-by-kind/request.md`: "different categories
// of tasks having their own way of being closed out").
//
// THE TAG: `[procedure: <name>]` on a task's line, written by `make task-add PROCEDURE=<name>` after the line's leading tags, beside
// `[kind: <change kind>/<domain>]` (477 T343's change kind, [`l7r_base::change_kind`], which the word "procedure" keeps it apart from, as
// from the brief's `KIND=`). `make queue-add` copies it onto the entry as `procedure=<name>`. A line with no tag runs the default
// (FR-002).
//
// THE FILE: `docs/process/procedures/<name>.md`, its `## ` headings [`PARTS`] in that order, the first holding one `replaces:` line
// (`replaces: plan review` or `replaces: nothing`), each part at least one step (a list line; its pitfall a nested list line under
// it, read as part of the step). A `replaces: plan review` file's close-out names [`RECORDER`], or nothing would stand where the plan
// review stood (US1 scenario 4: no replacement named, no skip). `make quick` runs [`check`] over every file (`l7r-gate check
// procedures`).
//
// A NAME WITH NO FILE: one of [`LISTED`] (US3's kinds, each running the default until its amendment) is accepted with no file, its
// task running the default ([`find`] answers `None`); a name with neither is refused.
//
// ONE READER, here in the shared crate, so the gate's `make task-add`, `make queue-add` and `make builder-brief` (485 T03) read one
// form: [`of`] reads a line's tag, [`find`] a name's procedure, [`check`] every file.
// GUARD_EDIT_OK: feature 485 T02 - adding an operation, the procedure tag's reader (plan D1, D2)

use std::path::Path;

use crate::features::lookup;

pub mod close_out;

// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[procedure: ";

// The procedure files' directory, under the tree's root.
pub const DIR: &str = "docs/process/procedures";

// The three parts, as the file's `## ` headings, in order.
pub const PARTS: [&str; 3] = ["Opening check", "Working checklist", "Close-out"];

// The command a `replaces: plan review` file's close-out names: it records the close-out as the plan review's verdict is (485 T04).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`
pub const RECORDER: &str = "make procedure-close";

// US3's kinds with no procedure file yet: a task tagged with one runs the default, its opening check the plan review (spec Edge Cases).
// PROCESS: NONE - spec US3's initial list of kinds (485), which no process decision holds.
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
// [`is_name`] (the directory's `CLAUDE.md`) is no procedure; no directory, no file.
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

// GUARD_EDIT_OK: feature 485 T10 - adding an operation, a conversion's own records as one list for the opening check (D4) and the close-out (D6); no guard weakened
// A CONVERSION'S OWN RECORDS under `specs/<feature>/` (485 T10; plan D4 as amended 2026-12-12, D6): `make task-add`'s
// `tasks.md` line and `plan.md` stub, `make procedure-close`'s `plan-review.json` row - make targets' writes, so in a conversion's
// scope by path alone; no other file of the feature's directory is (D4). 485 T15 (D4, D6 as amended): with them the flat tails
// `make task-add`'s archive step writes for a filing (484 T59, `archive::RECORDS`). 485 T120: and `make arbiter-ruled`'s
// `arbiter.jsonl`, where the close-out's own asks are ruled (485 T66's close-out, refused on its own ruling's row).
pub const FEATURE_RECORDS: [&str; 6] = [
    "tasks.md",
    "plan.md",
    "plan-review.json",
    crate::features::archive::PLAN_DONE,
    crate::features::archive::TASKS_DONE,
    "arbiter.jsonl",
];

// The directories under `specs/<feature>/` whose every file is a conversion's own record (485 T15, D4 and D6 as amended): `make
// task-add`'s roll-over parts of plan.md and tasks.md (477 T328, T330) and its archive step's parts (484 T59) - the directories
// its `task_add/wrote.rs` `records` reads. [`conversion_records`] lists each with a closing `/`.
pub const FEATURE_RECORD_DIRS: [&str; 3] = [
    crate::features::archive::plan_parts::DIR,
    crate::features::archive::tasks_parts::DIR,
    crate::features::archive::DIR,
];

// A conversion's own records outside its feature: the process claims triage's index and the blocks file its save writes beside it
// (D6 names the index; 485 T04's reading took the blocks file with it).
pub const PROCESS_RECORDS: [&str; 2] = [
    "docs/process/claims-index.json",
    "docs/process/claims-blocks.json",
];

// Every own record of a conversion in feature directory `feature`, as paths from the tree's root (today's layout;
// [`is_conversion_record`] and the lookup take them by the feature's name wherever it stands): one list
// for the brief's opening check (D4) and the close-out's diff check (D6), so the two hold one scope. A directory of
// [`FEATURE_RECORD_DIRS`] ends in `/`.
#[must_use]
pub fn conversion_records(feature: &str) -> Vec<String> {
    FEATURE_RECORDS
        .iter()
        .map(|f| lookup::old_path(feature, f))
        .chain(
            FEATURE_RECORD_DIRS
                .iter()
                .map(|d| lookup::old_path(feature, &format!("{d}/"))),
        )
        .chain(PROCESS_RECORDS.iter().map(|p| (*p).to_owned()))
        .collect()
}

// Whether `path` (from the tree's root, a closing `/` ignored) is one of [`conversion_records`]`(feature)`: a record itself, a
// records directory, or a file under one (485 T15).
#[must_use]
pub fn is_conversion_record(feature: &str, path: &str) -> bool {
    let path = path.trim_end_matches('/');
    if PROCESS_RECORDS.contains(&path) {
        return true;
    }
    let Some(read) = lookup::read(path).filter(|r| r.unit == lookup::Unit::Feature(feature)) else {
        return false;
    };
    let top = read.file.split('/').next().unwrap_or_default();
    FEATURE_RECORDS.contains(&read.file) || FEATURE_RECORD_DIRS.contains(&top)
}

// `title` with the tag of procedure `name` written after its leading bracketed tags, as the kind tag is.
#[must_use]
pub fn tagged(title: &str, name: &str) -> String {
    l7r_base::change_kind::placed(title, &format!("{OPEN}{name}]"))
}

#[cfg(test)]
mod tests;
