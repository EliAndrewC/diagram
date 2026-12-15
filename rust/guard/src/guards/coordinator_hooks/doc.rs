//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//!
//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits`, `doc` - THE SMALL DOC EDIT (477 T273; the GM 2026-12-09, after a three-line root CLAUDE.md note was filed as its own builder
//! task, 477 T272: "Okay, so does a 1-line edit to CLAUDE.md need its own task?  That's a LOT of overhead, right?", "we have a LOT of
//! markdown files and other doc files, so being able to tweak wording in them without a full task seems important" and "How do we
//! enforce the correct behavior for this kind of small write to save time and tokens in the future?"). The main session's Edit of a
//! `.md` doc that rules `COORDINATOR_ONLY_ORCHESTRATES.code_writes` and `COORDINATOR_ONLY_ORCHESTRATES.other_writes` hold passes where it is small - at most [`SMALL_LINES`] lines and [`SMALL_BYTES`] bytes a side,
//! not `replace_all`, no quotation of the file changed or added - told its filing, `make file-staged MSG= FILES=<the doc>`, which commits
//! it onto `staging` with no builder, no brief and no hand-in. Not a small doc edit, and refused as before, the refusal naming this
//! route first:
//!
//! - a Write (the whole file) or a shell write of the doc: the Edit tool states its old and new text, so the guard can judge them;
//! - a generated file: `docs/generated/`, a feature's `archive/`, `plan-done.md` and `tasks-done.md` (the tick writes them), and a
//!   file whose head says `DO NOT EDIT`;
//! - a doc that is no doc but input: a pool map's `.notes.md`, which the engine reads (the delta's `ENGINE_DIRS` counts it engine,
//!   449 T223), and a file under a `fixtures` directory, which a test reads;
//! - a quotation changed or added: a `>` line, or a span in straight, curly or corner quotes (wrapped over a paragraph's lines
//!   or not), of the file before the edit missing after it, or new after it (477 T306; a straight-quoted value after `=`, a
//!   code span's quotes and a fenced code block's lines are not quotations, 477 T334). The GM's SOURCE blocks stay
//!   `source_block_hooks`'.
//!
//! A spec's `spec.md` and `plan.md` stay rule `COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes`'s (`spec-cycle`): they are the feature's contract, judged by `spec-fidelity`.

use std::path::Path;

use serde_json::Value;

use crate::shared::state::field;

/// The most lines either side of a small doc edit may hold: the live case was a three-line note on its anchor line (four), with
/// room for a sentence rewrapped. A GUESS knob, moved by the falsifier in the decision's `why.md`.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) const SMALL_LINES: usize = 6;
/// The most bytes either side of a small doc edit may hold: six lines of the docs' ~130-character wrap with room to spare, so a
/// whole paragraph on one long line is not small. A GUESS knob, as [`SMALL_LINES`].
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(crate) const SMALL_BYTES: usize = 1200;
/// The head lines read for a generator's mark (`make_docs.rs`'s `DO NOT EDIT` is on its first); five a GUESS.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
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

/// The fence a line opens or closes (its run of three or more backticks or tildes, as Markdown's fenced code block), or None. A
/// backtick run with a backtick after it on the line (```` ```x``` ````) is inline code, no fence, as Markdown reads it.
fn fence(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let mark = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let rest = t.trim_start_matches(mark);
    let run = &t[..t.len() - rest.len()];
    (run.len() >= 3 && !(mark == '`' && rest.contains('`'))).then_some(run)
}

/// The quotations of `text`, each with its whitespace runs made one space: each `>` line, and each quoted span of a paragraph
/// (its lines up to a blank or `>` line, so a span wrapped over lines is one, 477 T306) with its code spans cut, but a
/// straight-quoted value after `=`. A fenced code block's lines are code, none of them a quotation (477 T334): a quoted shell
/// command or JSON string there, or a line of it opening `>`, is no one's words. A fence left open runs to the file's end, as
/// Markdown reads it.
// GUARD_EDIT_OK: 477 T334 - fixing a guard that refused a wording edit of a doc holding quoted commands: a fenced block is code,
// the `>` lines and quoted spans outside code still refused
fn quotations(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut open: Option<&str> = None;
    for line in text.lines().chain([""]) {
        let code = fence(line);
        if let Some(run) = open {
            // a fence closes on a run of its own mark at least as long, with nothing after it
            let closes = code.is_some_and(|c| c.starts_with(run) && line.trim().len() == c.len());
            if closes {
                open = None;
            }
            continue;
        }
        if code.is_some() {
            spans(&paragraph.join("\n"), &mut out);
            paragraph.clear();
            open = code;
            continue;
        }
        let quoted = line.trim_start().starts_with('>');
        if quoted || line.trim().is_empty() {
            spans(&paragraph.join("\n"), &mut out);
            paragraph.clear();
        } else {
            paragraph.push(line);
        }
        if quoted {
            out.push(one_spaced(line));
        }
    }
    out
}

/// The quoted spans of the paragraph `text` onto `out`, as [`quotations`] says.
fn spans(text: &str, out: &mut Vec<String>) {
    let prose: String = text.split('`').step_by(2).collect::<Vec<_>>().join("`");
    for (open, close) in PAIRS {
        let mut rest = prose.as_str();
        while let Some(at) = rest.find(open) {
            let after = &rest[at + open.len_utf8()..];
            let Some(end) = after.find(close) else {
                break;
            };
            if !(open == '"' && rest[..at].ends_with('=')) {
                out.push(one_spaced(
                    &rest[at..at + open.len_utf8() + end + close.len_utf8()],
                ));
            }
            rest = &after[end + close.len_utf8()..];
        }
    }
}

/// `text` with each whitespace run made one space, so a quotation rewrapped is the same quotation.
fn one_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How the text `before` an edit and `after` it differ in their quotations: one of `before`'s gone or changed, or one new in
/// `after`; None where they hold the same.
fn requoted(before: &str, after: &str) -> Option<&'static str> {
    let mut left = quotations(after);
    for q in quotations(before) {
        let Some(at) = left.iter().position(|l| *l == q) else {
            return Some("it changes a quotation");
        };
        left.swap_remove(at);
    }
    (!left.is_empty()).then_some("it adds a quotation")
}

/// Why the Edit or Write `input` of `tool` is no small doc edit, by what it writes into `text`, the file's text before it; None
/// where it is. The quotations are read over the whole file, before the edit and after: the usual Edit of a quotation names a
/// fragment of it, its marks or `>` left out (477 T306). Where `old_string` is not in `text` (no file, or an Edit that will fail)
/// they are read over the two strings alone.
fn large(tool: &str, input: &Value, text: &str) -> Option<String> {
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
    let (before, after) = if !old.is_empty() && text.contains(old) {
        (text.to_owned(), text.replacen(old, new, 1))
    } else {
        (old.to_owned(), new.to_owned())
    };
    requoted(&before, &after).map(str::to_owned)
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
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn judge(tool: &str, input: &Value, rel: &str, clone: &Path) -> Option<Result<(), Bar>> {
    md(rel).then(|| {
        held(rel, clone)
            .map(Bar::File)
            .or_else(|| {
                let text = std::fs::read_to_string(clone.join(rel)).unwrap_or_default();
                large(tool, input, &text).map(Bar::Write)
            })
            .map_or(Ok(()), Err)
    })
}

/// Why a shell write of the clone's `rel` is no small doc edit, None where `rel` is no `.md` file.
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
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
                 {SMALL_BYTES} bytes a side, no quotation changed or added, then  make file-staged MSG=\"<subject>\" FILES=\"{rel}\""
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
