//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//!
//! (h) `doc` - THE SMALL DOC EDIT (477 T273; the GM 2026-12-09, after a three-line root CLAUDE.md note was filed as its own builder
//! task, 477 T272: "Okay, so does a 1-line edit to CLAUDE.md need its own task?  That's a LOT of overhead, right?", "we have a LOT of
//! markdown files and other doc files, so being able to tweak wording in them without a full task seems important" and "How do we
//! enforce the correct behavior for this kind of small write to save time and tokens in the future?"). The main session's Edit of a
//! `.md` doc that rules (b) and (d) hold passes where it is small - at most [`SMALL_LINES`] lines and [`SMALL_BYTES`] bytes a side,
//! not `replace_all`, no quotation of the old text changed - told its filing, `make file-staged MSG= FILES=<the doc>`, which commits
//! it onto `staging` with no builder, no brief and no hand-in. Not a small doc edit, and refused as before, the refusal naming this
//! route first:
//!
//! - a Write (the whole file) or a shell write of the doc: the Edit tool states its old and new text, so the guard can judge them;
//! - a generated file: `docs/generated/`, a feature's `archive/`, `plan-done.md` and `tasks-done.md` (the tick writes them), and a
//!   file whose head says `DO NOT EDIT`;
//! - a doc that is no doc but input: a pool map's `.notes.md`, which the engine reads (the delta's `ENGINE_DIRS` counts it engine,
//!   449 T223), and a file under a `fixtures` directory, which a test reads;
//! - a quotation changed: a `>` line, or a span in straight, curly or corner quotes, of the old text missing from the new (a
//!   straight-quoted value after `=` and a code span's quotes are not quotations). The GM's SOURCE blocks stay `source_block_hooks`'.
//!
//! A spec's `spec.md` and `plan.md` stay rule (a)'s (`spec-cycle`): they are the feature's contract, judged by `spec-fidelity`.

use std::path::Path;

use serde_json::Value;

use crate::shared::state::field;

/// The most lines either side of a small doc edit may hold: the live case was a three-line note on its anchor line (four), with
/// room for a sentence rewrapped. A GUESS knob, moved by the falsifier in the decision's `why.md`.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) const SMALL_LINES: usize = 6;
/// The most bytes either side of a small doc edit may hold: six lines of the docs' ~130-character wrap with room to spare, so a
/// whole paragraph on one long line is not small. A GUESS knob, as [`SMALL_LINES`].
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) const SMALL_BYTES: usize = 1200;
/// The head lines read for a generator's mark (`make_docs.rs`'s `DO NOT EDIT` is on its first).
/// PROCESS: NONE
const HEAD_LINES: usize = 5;
/// The quotation marks read in pairs: straight, curly, and the corner brackets of a Japanese quotation.
const PAIRS: [(char, char); 4] = [
    ('"', '"'),
    ('\u{201c}', '\u{201d}'),
    ('\u{300c}', '\u{300d}'),
    ('\u{300e}', '\u{300f}'),
];

/// Why the clone's `.md` file `rel` is no doc a small edit may change, by its path and head; None where it may be.
fn held(rel: &str, clone: &Path) -> Option<&'static str> {
    let parts: Vec<&str> = rel.split('/').collect();
    let name = parts.last().copied().unwrap_or_default();
    let generated = rel.starts_with("docs/generated/")
        || matches!(parts[..], ["specs", _, "archive", ..])
        || matches!(name, "plan-done.md" | "tasks-done.md")
        || std::fs::read_to_string(clone.join(rel)).is_ok_and(|t| {
            t.lines()
                .take(HEAD_LINES)
                .any(|l| l.contains("DO NOT EDIT"))
        });
    if generated {
        return Some("a generated file");
    }
    if parts[0] == "pool" {
        return Some("a pool map's notes, read by the engine");
    }
    parts.contains(&"fixtures").then_some("a test fixture")
}

/// The quotations of `text`: each `>` line, and each quoted span of a line with its code spans cut, but a straight-quoted value
/// after `=`.
fn quotations(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with('>') {
            out.push(line.to_owned());
            continue;
        }
        let prose: String = line.split('`').step_by(2).collect::<Vec<_>>().join("`");
        for (open, close) in PAIRS {
            let mut rest = prose.as_str();
            while let Some(at) = rest.find(open) {
                let after = &rest[at + open.len_utf8()..];
                let Some(end) = after.find(close) else {
                    break;
                };
                if !(open == '"' && rest[..at].ends_with('=')) {
                    out.push(rest[at..at + open.len_utf8() + end + close.len_utf8()].to_owned());
                }
                rest = &after[end + close.len_utf8()..];
            }
        }
    }
    out
}

/// Why the Edit or Write `input` of `tool` is no small doc edit, by what it writes; None where it is.
fn large(tool: &str, input: &Value) -> Option<String> {
    if tool == "Write" {
        return Some("a whole-file Write".to_owned());
    }
    if input["replace_all"].as_bool() == Some(true) {
        return Some("replace_all".to_owned());
    }
    let (old, new) = (field(input, "old_string"), field(input, "new_string"));
    let lines = old.lines().count().max(new.lines().count());
    if lines > SMALL_LINES {
        return Some(format!("{lines} lines"));
    }
    let bytes = old.len().max(new.len());
    if bytes > SMALL_BYTES {
        return Some(format!("{bytes} bytes"));
    }
    quotations(old)
        .iter()
        .any(|q| !new.contains(q.as_str()))
        .then(|| "it changes a quotation".to_owned())
}

/// Why a write of a `.md` doc is no small doc edit.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Bar {
    /// The file itself, which no small edit may change ([`held`]): its refusal names no small edit's route.
    File(&'static str),
    /// How it was written ([`large`], a shell write): the same doc takes a small Edit.
    Write(String),
}

/// The small doc edit's verdict on the main session's `tool` call writing the clone's `rel`: None where `rel` is no `.md` file, Ok
/// where the edit is small, else why not.
pub(super) fn judge(tool: &str, input: &Value, rel: &str, clone: &Path) -> Option<Result<(), Bar>> {
    md(rel).then(|| {
        held(rel, clone)
            .map(Bar::File)
            .or_else(|| large(tool, input).map(Bar::Write))
            .map_or(Ok(()), Err)
    })
}

/// Why a shell write of the clone's `rel` is no small doc edit, None where `rel` is no `.md` file.
pub(super) fn shell(rel: &str, clone: &Path) -> Option<Bar> {
    md(rel)
        .then(|| held(rel, clone).map_or_else(|| Bar::Write("a shell write".to_owned()), Bar::File))
}

/// Whether `rel` names a `.md` file.
fn md(rel: &str) -> bool {
    Path::new(rel).extension().is_some_and(|e| e == "md")
}

/// What a passed doc edit is told: its filing.
pub(super) fn filed(rel: &str) -> String {
    format!("A small doc edit, the session's own: file it onto staging with  make file-staged MSG=\"<subject>\" FILES=\"{rel}\"\n")
}

/// The refusal of a doc edit of `rel` barred by `bar`: one barred by how it was written names the small edit's route first, one
/// barred by the file itself (message-check's FAIL of 477 T273: a generated file offered the route it cannot take) names what
/// changes it; then a builder's route, then `escape`.
pub(super) fn refusal(rel: &str, bar: &Bar, escape: &str) -> String {
    let (why, route) = match bar {
        Bar::File(why) => (
            *why,
            "Change its writer or reader instead.".to_owned(),
        ),
        Bar::Write(why) => (
            why.as_str(),
            format!(
                "A small wording edit of a .md doc is the session's own: the Edit tool, at most {SMALL_LINES} lines and \
                 {SMALL_BYTES} bytes a side, no quotation changed, then  make file-staged MSG=\"<subject>\" FILES=\"{rel}\""
            ),
        ),
    };
    format!(
        "BLOCKED: {rel} - {why}, so not the session's small doc edit.\n\
         {route}\n\
         Brief a builder:  make builder-brief T=<task> F=<feature> KIND=fix   (no task yet: make task-add F=<feature> \
         TITLE=\"<title>\")\n\
         {escape}\n"
    )
}
