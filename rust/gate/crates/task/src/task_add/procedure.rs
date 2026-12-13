//! THE PROCEDURE TAG (485 T02, plan D1; `l7r_shared::procedure`): `PROCEDURE=<name>` (`TASK_PROCEDURE`) written on the line as
//! `[procedure: <name>]` after its leading tags, its kind tag among them - the procedure the task's builder runs in place of the
//! default (`make builder-brief`, 485 T03). A name with a procedure file is accepted, as is one of US3's kinds with none yet (its task
//! runs the default); a name with neither, or one given beside a title carrying its own tag, refused with nothing written. A title's
//! own tag is held to the same names.
//!
//! A CONVERSION'S IDENT AT FILING (485 T17): a line running `process-decision-conversion` is held to its opening check's ident rule
//! (`builder_brief::procedure::backticked`, the brief's own reading) when it is filed, not first at its brief - 483 T59's brief was
//! refused for naming its ident bare (2026-12-13, "names 0 idents in backticks"). One ident in backticks with its `docs/process/<IDENT>/`
//! directory is written as given; none in backticks and one bare word that is an ident with that directory is put in backticks, said on
//! stderr (outside code spans alone, whose text is a command's); anything else refused with nothing written, what it needs said. The
//! rest of the opening check (the queue entry's `files=`) is the brief's, the entry written after the filing.

use std::path::Path;

use l7r_shared::procedure::{find, of, tagged, OPEN};
use l7r_shared::py_text::strip;

use crate::builder_brief::procedure::{backticked, ident, CONVERSION};
use crate::tick::Env;
use crate::{reply, Reply};

/// The refusal, nothing written, `why` said.
fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

/// `title` with its procedure tag, the names read under the tree `root`, and the note a conversion's wrapped ident says on stderr.
pub(super) fn written(title: &str, root: &Path, env: Env) -> Result<(String, String), Reply> {
    let given = env("TASK_PROCEDURE")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    let line = if given.is_empty() {
        if let Some(Err(why)) = of(title).map(|t| t.and_then(|name| find(root, &name))) {
            return Err(refusal(&format!("the title's procedure tag: {why}")));
        }
        title.to_owned()
    } else {
        if title.contains(OPEN) {
            return Err(refusal(&format!(
                "PROCEDURE= given, and the title carries its own {OPEN}...]: give one"
            )));
        }
        if let Err(why) = find(root, &given) {
            return Err(refusal(&format!("PROCEDURE=: {why}")));
        }
        tagged(title, &given)
    };
    match of(&line) {
        Some(Ok(name)) if name == CONVERSION => idented(&line, root).map_err(|why| {
            refusal(&format!(
                "procedure {CONVERSION}'s opening check: its line {why}"
            ))
        }),
        _ => Ok((line, String::new())),
    }
}

/// A conversion's `line` naming its one ident in backticks, a bare one with its directory put in them (and the note saying so), or
/// what the line lacks.
fn idented(line: &str, root: &Path) -> Result<(String, String), String> {
    let dir = |id: &str| root.join("docs/process").join(id).is_dir();
    match backticked(line)[..] {
        [id] if dir(id) => return Ok((line.to_owned(), String::new())),
        [id] => return Err(format!("names `{id}`, but docs/process/{id}/ is no directory at the tree's root: name the decision it converts")),
        [] => {}
        ref ids => {
            let named: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
            return Err(format!(
                "names {} idents in backticks ({}), not exactly one: name the one decision it converts",
                ids.len(),
                named.join(", ")
            ));
        }
    }
    let mut bare: Vec<&str> = outside(line)
        .flat_map(|seg| seg.split(|c: char| !word_char(c)))
        .filter(|w| ident(w) && dir(w))
        .collect();
    bare.sort_unstable();
    bare.dedup();
    match bare[..] {
        [] => Err("names no ident of a docs/process/<IDENT>/ directory: name the decision it converts in backticks, as `IDENT`".to_owned()),
        [id] => Ok((
            wrapped(line, id),
            format!("task-add: `{id}` put in backticks - the conversion's opening check (make builder-brief) reads the one ident its line names in backticks\n"),
        )),
        ref ids => Err(format!(
            "names {} idents of docs/process/ directories ({}), none in backticks: name the one decision it converts in backticks",
            ids.len(),
            ids.join(", ")
        )),
    }
}

/// The parts of `line` outside its code spans.
fn outside(line: &str) -> impl Iterator<Item = &str> {
    line.split('`').step_by(2)
}

/// A character of an ident's word.
fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `line` with each whole word `id` outside its code spans put in backticks.
fn wrapped(line: &str, id: &str) -> String {
    let mut out = String::new();
    for (i, seg) in line.split('`').enumerate() {
        if i > 0 {
            out.push('`');
        }
        if i % 2 == 1 {
            out.push_str(seg);
            continue;
        }
        let mut word = String::new();
        for c in seg.chars().map(Some).chain([None]) {
            if let Some(c) = c.filter(|c| word_char(*c)) {
                word.push(c);
                continue;
            }
            if word == id {
                out.push('`');
                out.push_str(&word);
                out.push('`');
            } else {
                out.push_str(&word);
            }
            word.clear();
            out.extend(c);
        }
    }
    out
}
