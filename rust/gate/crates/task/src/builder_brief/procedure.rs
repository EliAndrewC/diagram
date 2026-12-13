//! THE TASK'S PROCEDURE IN ITS BRIEF (485 T03; plan D3, D4; spec US1 scenario 3, US2 scenarios 1 and 5, FR-003, FR-006):
//! a task line's `[procedure: <name>]` names `docs/process/procedures/<name>.md`, whose three parts - its opening check, its
//! working checklist and its close-out - the brief carries in place of the default's opening steps where the opening check's
//! `replaces: plan review` line says so (the plan section, `make decide` and the plan review; US1 scenario 4: a procedure naming
//! none keeps the plan review). A name with no file runs the default (US3's kinds, each until its amendment).
//!
//! THE OPENING CHECK runs before the tree is taken, so before any edit (D4); a refusal names the task and the default, with no
//! escape (the spec gives none). For `process-decision-conversion`: the task line names exactly one ident in backticks that is a
//! `docs/process/<IDENT>/` directory at the tree's base, and each `files=` path of its queue entries is under that directory, is
//! a file carrying a `PROCESS: <IDENT>` citation, or is one of the conversion's own records (485 T10, D4 as amended:
//! `l7r_shared::procedure::conversion_records`, the list the close-out's D6 check is to read, a file under its directories with
//! them, 485 T15 - never any other file of `specs/<feature>/`). A diff growing past that scope later is the close-out's record's to catch (D6); a scope no queue entry declares is refused, since it cannot be checked.
//!
//! The block carries the parts by name, their counts and the file, not their text: the block stays under the 2,000 characters
//! `agent-prefix-hooks` refuses a repeat of, and a second conversion's brief would repeat the file's ~6,000 whole.
//!
//! The tag is read here by [`tag`], the smallest reader; 485 T02's `l7r_shared::procedure` (built beside this task) is the
//! shared one, and this reader switches to it once both land.

use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::{builder_queue, procedure};

use super::STAGING;

/// Where the procedures are, under the tree's base.
const DIR: &str = "docs/process/procedures";
/// The conversion kind's name (485 T01's file).
const CONVERSION: &str = "process-decision-conversion";
/// The three parts, in order, each a `## ` heading of the file.
const PARTS: [&str; 3] = ["Opening check", "Working checklist", "Close-out"];
/// The opening check's line saying the procedure replaces the plan review (US1 scenario 4).
const REPLACES: &str = "replaces: plan review";

/// A task's procedure as its brief carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Procedure {
    pub(super) name: String,
    /// Its opening check names the close-out that replaces the plan review.
    pub(super) replaces: bool,
    /// The top-level items of each part, in [`PARTS`]'s order.
    counts: [usize; 3],
    /// What its opening check found, said in the block (the ident checked and the file to read).
    found: String,
}

impl Procedure {
    /// The file's path under the tree's base.
    fn path(&self) -> String {
        format!("{DIR}/{}.md", self.name)
    }

    /// The block's line carrying the procedure (D3).
    pub(super) fn line(&self) -> String {
        let [open, work, close] = self.counts;
        if self.replaces {
            format!("PROCEDURE {} ({}, read it whole first; it replaces the plan review): its Opening check ({}) passed at this brief{}; its Working checklist ({}, each with its pitfall) is your SHAPE; its Close-out ({}) is the session's, after your hand-in.\n",self.name, self.path(), counted(open, "item"), self.found, counted(work, "step"), counted(close, "step"))
        } else {
            format!("PROCEDURE {} ({}, read it whole first): it keeps the plan review as its opening check; its Working checklist ({}) is yours; its Close-out ({}) is the session's.\n", self.name, self.path(), counted(work, "step"), counted(close, "step"))
        }
    }

    /// The STOP POINT of a procedure replacing the plan review: no plan section, `make decide` or plan review asked.
    pub(super) fn stop(&self) -> String {
        format!("STOP POINT (fix, procedure {}): its Working checklist, then hand in; the close-out is the session's - no plan section, `make decide`, plan review or claims step.", self.name)
    }
}

/// The name a task line's `[procedure: <name>]` tag gives; none where it has none.
pub(super) fn tag(line: &str) -> Option<&str> {
    let rest = line.split_once("[procedure:")?.1;
    let name = rest.split_once(']')?.0.trim();
    (!name.is_empty()).then_some(name)
}

/// The text of `rel` at the tree's base: `staging`'s where `staged`, else the clone's own file.
fn text_at(clone: &Path, staged: bool, rel: &str) -> Option<String> {
    if !staged {
        return std::fs::read_to_string(clone.join(rel)).ok();
    }
    let out = crate::git_out(clone, &["show", &format!("{STAGING}:{rel}")]).ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Whether `rel` is a directory at the tree's base.
fn dir_at(clone: &Path, staged: bool, rel: &str) -> bool {
    if !staged {
        return clone.join(rel).is_dir();
    }
    crate::git_out(clone, &["cat-file", "-t", &format!("{STAGING}:{rel}")])
        .is_ok_and(|o| o.status.success() && o.stdout.starts_with(b"tree"))
}

/// The procedure file `text` (at `path`) read into its parts; the refusal where a part is missing or out of order.
fn parts(name: &str, path: &str, text: &str) -> Result<Procedure, String> {
    let mut at = 0;
    let mut counts = [0; 3];
    let mut replaces = false;
    let mut part: Option<usize> = None;
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            if at < PARTS.len() && head.trim() == PARTS[at] {
                part = Some(at);
                at += 1;
            } else {
                part = None;
            }
            continue;
        }
        let Some(p) = part else { continue };
        if line.starts_with("- ") {
            counts[p] += 1;
        }
        replaces |= p == 0 && line.trim() == REPLACES;
    }
    if let Some(missing) = PARTS.get(at) {
        return Err(format!("builder-brief: refused - {path} lacks its `## {missing}` part (the three parts in order: {})\n", PARTS.join(", ")));
    }
    Ok(Procedure {
        name: name.to_owned(),
        replaces,
        counts,
        found: String::new(),
    })
}

/// An ident: a capital, then capitals, digits and underscores.
fn ident(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && word.len() > 1
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Whether `text` has a `PROCESS:` line citing `id` as a whole ident (`NO_POLLING_TOO` is no citation of `NO_POLLING`).
fn cites(text: &str, id: &str) -> bool {
    text.lines()
        .filter_map(|l| l.split_once("PROCESS:").map(|(_, rest)| rest))
        .any(|rest| {
            rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .any(|w| w == id)
        })
}

/// What a brief asks of its procedure: the clone, its tree's base, the feature and the tasks with their lines.
pub(super) struct Of<'a> {
    pub(super) clone: &'a Path,
    pub(super) staged: bool,
    pub(super) key: &'a str,
    /// The feature directory's name, `specs/<name>/`.
    pub(super) name: &'a str,
    pub(super) kind: &'a str,
    pub(super) task: &'a str,
}

/// The procedure the brief's tasks run, after its opening check, and the notes it says on stderr; none for the default. The
/// refusal, before any tree is taken, where the bundle mixes procedures, a replacing one is briefed as another kind than a fix,
/// its file lacks a part, or its opening check fails.
pub(super) fn of(
    o: &Of,
    lines: &[(&String, String)],
    notes: &mut String,
) -> Result<Option<Procedure>, String> {
    let tags: Vec<(&str, Option<&str>)> = lines.iter().map(|(t, l)| (t.as_str(), tag(l))).collect();
    let Some(name) = tags.first().and_then(|(_, n)| *n) else {
        if tags.iter().any(|(_, n)| n.is_some()) {
            return Err(mixed(o, &tags));
        }
        return Ok(None);
    };
    if tags.iter().any(|(_, n)| *n != Some(name)) {
        return Err(mixed(o, &tags));
    }
    let path = format!("{DIR}/{name}.md");
    let Some(text) = text_at(o.clone, o.staged, &path) else {
        let _ = writeln!(
            notes,
            "builder-brief: {} {}'s [procedure: {name}] has no {path}: it runs the default",
            o.key, o.task
        );
        return Ok(None);
    };
    let mut p = parts(name, &path, &text)?;
    if p.replaces && o.kind != "fix" {
        return Err(format!("builder-brief: refused - {} {} runs procedure {name}, which replaces the plan review: brief it KIND=fix\n  make builder-brief T={} F={} KIND=fix\n", o.key, o.task, o.task, o.key));
    }
    if name == CONVERSION {
        for (t, line) in lines {
            p.found = conversion(o, t, line)
                .map_err(|why| format!("builder-brief: refused - {} {t}'s opening check (procedure {name}): {why}. A conversion reaches no further than one decision's directory and the comment lines citing it (spec US2 scenario 5), so it runs the default: re-file it without the tag, or split it into a conversion task and a default task\n", o.key))?;
        }
    }
    Ok(Some(p))
}

/// The refusal of a bundle whose tasks run different procedures.
fn mixed(o: &Of, tags: &[(&str, Option<&str>)]) -> String {
    let each: Vec<String> = tags
        .iter()
        .map(|(t, n)| format!("{t} {}", n.unwrap_or("the default")))
        .collect();
    format!(
        "builder-brief: refused - {} {} mixes procedures ({}): a bundle runs one; brief each alone\n",
        o.key,
        o.task,
        each.join(", ")
    )
}

/// The conversion's opening check of `task` and its `line` (D4): what the block says it found, or why it refuses.
fn conversion(o: &Of, task: &str, line: &str) -> Result<String, String> {
    let mut ids: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|w| ident(w))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let [id] = ids[..] else {
        let named: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
        return Err(format!(
            "its line names {} idents in backticks ({}), not exactly one",
            ids.len(),
            named.join(", ")
        ));
    };
    let dir = format!("docs/process/{id}");
    if !dir_at(o.clone, o.staged, &dir) {
        return Err(format!("{dir}/ is no directory at the tree's base"));
    }
    let queue = o.clone.join("specs").join(o.name).join(builder_queue::FILE);
    let entries = builder_queue::parse(&std::fs::read_to_string(queue).unwrap_or_default())
        .unwrap_or_default();
    let files: Vec<String> = entries
        .into_iter()
        .filter(|e| e.tasks.iter().any(|t| t == task))
        .flat_map(|e| e.files)
        .collect();
    if files.is_empty() {
        return Err(format!("its queue entries declare no files=, so its scope cannot be checked: queue it naming them (make queue-add F={} T={task} KIND=fix FILES=\"{dir} ...\")", o.key));
    }
    let records = procedure::conversion_records(o.name);
    let within = |f: &str, top: &str| f == top || f.starts_with(&format!("{top}/"));
    if let Some(out) = files.iter().find(|f| {
        let f = f.trim_end_matches('/');
        !within(f, &dir)
            && !procedure::is_conversion_record(o.name, f)
            && !text_at(o.clone, o.staged, f).is_some_and(|t| cites(&t, id))
    }) {
        return Err(format!("its queue entry's files= path {out} is outside {dir}/, cites no `PROCESS: {id}` and is none of the conversion's own records ({})", records.join(", ")));
    }
    Ok(format!(
        " for `{id}`, so read docs/process/process-format.md whole before the first edit"
    ))
}

/// `count` of `word`, its plural an `s` past one.
fn counted(count: usize, word: &str) -> String {
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

/// A BATCH'S FIX-UP OF TAGGED TASKS (the plan review's round 2, FR-003): one line a procedure with a file that any of the batch's
/// `tasks` (`<feature>:<task>` or this feature's bare id, their lines read at the tree's base) runs - `PROCEDURE <name>: <tasks>.`,
/// what it asks said once in `common.md`'s THE PROCEDURE, since the fix-up's block stood at 1,986 of its 2,000 with it (2026-12-12) -
/// so its builder fixes those tasks' reds by the file's checklist; none where no task runs one. No opening check runs: a fix-up mends the
/// batch's reds in the files its tasks already changed, so it declares no scope of its own, and refusing it would stall the batch
/// the lane owes; the procedures' close-outs stay the session's. Its block already asks none of the steps a procedure replaces.
pub(super) fn fixup_line(clone: &Path, staged: bool, key: &str, tasks: &[String]) -> String {
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
    for t in tasks {
        let (f, id) = t.split_once(':').unwrap_or((key, t.as_str()));
        let Ok((_, text)) = super::spec_of(clone, f, false, staged) else {
            continue;
        };
        let line = super::task_line(&text, id).unwrap_or_default();
        let Some(name) = tag(&line) else { continue };
        if text_at(clone, staged, &format!("{DIR}/{name}.md")).is_none() {
            continue;
        }
        match runs.iter_mut().find(|(n, _)| n == name) {
            Some((_, ts)) => ts.push(t.clone()),
            None => runs.push((name.to_owned(), vec![t.clone()])),
        }
    }
    runs.iter().fold(String::new(), |mut out, (name, ts)| {
        let _ = writeln!(out, "PROCEDURE {name}: {}.", ts.join(","));
        out
    })
}
