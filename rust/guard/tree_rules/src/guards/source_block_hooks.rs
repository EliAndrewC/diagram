// PROCESS: `GM_SOURCE_BLOCKS_UNEDITABLE`
// `source-block-hooks`: THE GM'S OWN WRITING IS NOT EDITABLE. Text between the SOURCE markers is the GM's original prose. An Edit or a
// Write whose result does not keep every block the file already had, byte for byte, is refused, judged against the file on disk.
// `SOURCE_EDIT_OK` with the GM's instruction as its reason is the escape, recorded.
//
// An Edit is made on the file's text in memory and the blocks compared, since one whose anchor begins outside a block can run into it. A
// Bash command that may change the standing text of a file holding a block (`karo_tree_walk::tree::written::changes`: any write but an
// append or a git discard) is refused, whatever it means to change, since its result is not known before it runs. A git
// write that names a directory, a stash or a patch is judged by the files git says it takes ([`under`]), and so is a directory removed,
// moved or copied into, by a file tool or by git ([`by_dir`]). Not seen: a file named by a
// substitution or by `xargs`, and what a `make` target or a script file writes.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use karo_base::escape::{edit_reason, edited_file, enough, escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_tree_walk::tree::glob_is;
use karo_tree_walk::tree::written::changes;

mod by_dir;
mod under;

// The guard.
pub const GUARD: Guard = Guard {
    name: "source-block-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape
pub const TOKEN: &str = "SOURCE_EDIT_OK";

// An opening stands at its line's start: one further along is the marker named in prose or a code span (`CLAUDE.md`, the builder's
// rules) or in a source's string, and would be read as a block to the file's end.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.block_bounds
static OPENING: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?im)^[ \t]*<!--\s*SOURCE: GM NOTES")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

static CLOSING: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?i)<!--\s*END SOURCE\s*-->").unwrap_or_else(|e| unreachable!("{e}"))
});

// The first match of `re` in `disk` at or after `from`, as its start and end.
fn find(re: &Regex, disk: &str, from: usize) -> Option<(usize, usize)> {
    re.find_from_pos(disk, from)
        .ok()
        .flatten()
        .map(|m| (m.start(), m.end()))
}

// The file's SOURCE blocks, in order. A block is an opening to its next closing. An opening met by another opening before any closing was
// left open: its block is the opening line and the run of quoted (`>`) lines after it, blank lines between them included, since read to
// the next closing it would take in the session's own text and the next block. An opening with no closing and no opening after it is
// read the same way: were it no block, the GM's words in it could be edited.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.block_bounds
pub(crate) fn blocks(disk: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some((start, end)) = find(&OPENING, disk, at) {
        let next = find(&OPENING, disk, end).map(|(s, _)| s);
        match (next, find(&CLOSING, disk, end)) {
            (Some(n), c) if c.is_none_or(|(c, _)| n < c) => {
                out.push(&disk[start..quoted(disk, start)]);
                at = n;
            }
            (_, Some((_, c))) => {
                out.push(&disk[start..c]);
                at = c;
            }
            _ => {
                out.push(&disk[start..quoted(disk, start)]);
                break;
            }
        }
    }
    out
}

// Where an unclosed block opening at `start` ends: the end of its last quoted line, or of its opening line if none follows.
fn quoted(disk: &str, start: usize) -> usize {
    let line_end = |from: usize| disk[from..].find('\n').map_or(disk.len(), |i| from + i);
    let mut end = line_end(start);
    let mut pos = end;
    while pos < disk.len() {
        let next = line_end(pos + 1);
        let line = disk[pos + 1..next].trim_start();
        if line.starts_with('>') {
            end = next;
        } else if !line.is_empty() {
            break;
        }
        pos = next;
    }
    end
}

// The text of `path` if it is a regular file: a shell's write may name `/dev/stdout` or a pipe, whose read never ends.
fn text_of(path: &str) -> Option<String> {
    Path::new(path)
        .is_file()
        .then(|| std::fs::read_to_string(path).ok())
        .flatten()
}

// How many times `text` holds `block` whole: a block left open ends at a line's end, so words added to its last line change it.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.own_text_outside
fn held(text: &str, block: &str) -> usize {
    text.match_indices(block)
        .filter(|(i, _)| {
            let after = &text[i + block.len()..];
            block.ends_with("-->") || after.is_empty() || after.starts_with(['\n', '\r'])
        })
        .count()
}

// How many of `disk`'s blocks `result` changes or drops.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept
fn lost(disk: &str, result: &str) -> usize {
    blocks(disk)
        .iter()
        .filter(|b| held(result, b) < held(disk, b))
        .count()
}

fn name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// What an Edit's or a Write's input would do to a block, or None.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept
pub(crate) fn report(input: &Value) -> Option<String> {
    let path = field(input, "file_path");
    let disk = text_of(path)?;
    let (what, n) = input.get("content").and_then(Value::as_str).map_or_else(
        || {
            // None is changed where the tool would find nothing to replace.
            let made = edited_file(input, &disk);
            (
                "an Edit",
                made.map_or(0, |(before, after)| lost(&before, &after)),
            )
        },
        |content| ("a Write", lost(&disk, content)),
    );
    let name = name_of(path);
    (n > 0).then(|| format!("{what} that would change or drop {n} SOURCE block(s) in {name}"))
}

// The files a written path names: itself, or where the shell would expand it (`docs/process/reviewer-notes/*.md`), each on disk it matches.
fn named(path: &str) -> Vec<String> {
    if !path.contains(['*', '?', '[']) {
        return vec![path.to_owned()];
    }
    let mut found = vec![String::new()];
    for part in path.split('/').filter(|p| !p.is_empty()) {
        found = found
            .iter()
            .flat_map(|dir| {
                if !part.contains(['*', '?', '[']) {
                    return vec![format!("{dir}/{part}")];
                }
                std::fs::read_dir(format!("{dir}/"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| glob_is(part, n))
                    .map(|n| format!("{dir}/{n}"))
                    .collect()
            })
            .collect();
    }
    found
}

// Whether `path` is a session's scratch: under `/tmp` and in no repository, so none of the project's text. A clone there is held.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
fn scratch(path: &str) -> bool {
    // a link there may lead into a work tree
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
    real.starts_with("/tmp") && !real.ancestors().any(|a| a.join(".git").exists())
}

// What a shell command run in `cwd` would do to a file holding a block, or None.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
fn shell(cmd: &str, cwd: &str) -> Option<String> {
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    changes(cmd, cwd, &home)
        .iter()
        .flat_map(|p| named(p))
        .find(|p| !scratch(p) && text_of(p).is_some_and(|t| !blocks(&t).is_empty()))
        .map(|p| {
            let name = name_of(&p);
            format!("a shell write to {name}, which holds a SOURCE block")
        })
}

// What a git write of `cmd` over a directory, or of a stash or a patch, would do to a file holding a block, or None.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
fn git_wide(cmd: &str, cwd: &str) -> Option<String> {
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    under::held_under(cmd, cwd, &home)
        .map(|f| format!("a git write that may change {f}, which holds a SOURCE block"))
}

// What a command that removes or moves a directory, or puts a file into one, would do to a file there holding a block, or None.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
fn by_directory(cmd: &str, cwd: &str) -> Option<String> {
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    by_dir::held_by_dir(cmd, cwd, &home).map(|f| {
        format!("a command that would remove, move or replace {f}, which holds a SOURCE block")
    })
}

// The way to the session's own work past a refused shell write, and past a git write that names no file.
const SHELL_WAY: &str =
    "To change your own text in this file, use the Edit tool; an append (`>>`) passes.";
const GIT_WAY: &str = "To bring the other files alone, name them: `git checkout <rev or stash> -- <files>`. For a patch, write it
by `git diff` in this command, or name one already made.";
const DIR_WAY: &str = "To remove, move or copy the other files alone, name them.";

const NO_REASON: &str = "BLOCKED: SOURCE_EDIT_OK with no reason given.

Only the GM may change their own writing. Say in the edit what they told you, in two words or more and eight characters:

    SOURCE_EDIT_OK: <what the GM asked for, in their words>";

// The edits the GM's words tempt a session to, named where the call may be one of them; a git write over a directory is none.
const TEMPTING: &str = ": no spelling fix, no rewrap, no update to match l7r.md";

// The refusal of `what`, `tempting` the edits it may be ([`TEMPTING`] or nothing), `instead` the way to change the session's own text in
// the file and `escape` the token's form in this tool.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
fn refusal(what: &str, tempting: &str, instead: &str, escape: &str) -> String {
    format!(
        "BLOCKED: {what}.

Text between <!-- SOURCE: GM NOTES --> and <!-- END SOURCE --> is the GM's own writing, and only the GM
edits it{tempting}.

{instead}
If the GM told you to change the block: {escape}"
    )
}

// The Bash call's answer: the escape read as a command's, then the files the command writes.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape
fn decide_shell(event: &Event, session: &Session, cmd: &str) -> Vec<Answer> {
    let fire = |what: &str, detail: &str, rule: &str| {
        let detail: String = detail.chars().take(200).collect();
        log::fire("source-block", what, &detail, rule, &event.input, session);
    };
    let cwd = field(&event.input, "cwd");
    let found = shell(cmd, cwd).map(|what| (what, TEMPTING, SHELL_WAY));
    let Some((what, tempting, way)) = found
        .or_else(|| git_wide(cmd, cwd).map(|what| (what, "", GIT_WAY)))
        .or_else(|| by_directory(cmd, cwd).map(|what| (what, "", DIR_WAY)))
    else {
        return Vec::new();
    };
    match escape_or_refuse(cmd, TOKEN) {
        Escape::Escaped(why) => {
            fire("escaped", &why, "source-edit-ok");
            Vec::new()
        }
        Escape::Refused(text) => {
            fire("blocked", cmd, "SOURCE_EDIT_OK-no-reason");
            vec![Answer::Refuse(text)]
        }
        Escape::None => {
            fire("blocked", cmd, "gm-source-block-shell");
            vec![Answer::Refuse(refusal(
                &what,
                tempting,
                way,
                &format!("{TOKEN}=\"<the GM's instruction: 2+ words, 8+ characters>\" before the command."),
            ))]
        }
    }
}

// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape
fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let Some(input) = event.input.get("tool_input") else {
        return Vec::new();
    };
    if event.tool() == "Bash" {
        return decide_shell(event, session, field(input, "command"));
    }
    // Before the token: text that only names it, in an edit that leaves every block whole, is no escape and owes no reason.
    let Some(what) = report(input) else {
        return Vec::new();
    };
    let path = field(input, "file_path");
    let shown: String = path.chars().take(200).collect();
    if let Some(why) = edit_reason(input, TOKEN) {
        if enough(&why) {
            log::fire(
                "source-block",
                "escaped",
                &why,
                "source-edit-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        log::fire(
            "source-block",
            "blocked",
            &shown,
            "SOURCE_EDIT_OK-no-reason",
            &event.input,
            session,
        );
        return vec![Answer::Refuse(NO_REASON.to_owned())];
    }
    log::fire(
        "source-block",
        "blocked",
        &shown,
        "gm-source-block",
        &event.input,
        session,
    );
    vec![Answer::Refuse(refusal(
        &what,
        TEMPTING,
        "To edit your own text beside a block, keep the block byte for byte.",
        &format!("{TOKEN}: <the GM's instruction: 2+ words, 8+ characters> in the new text."),
    ))]
}

#[cfg(test)]
mod tests;
