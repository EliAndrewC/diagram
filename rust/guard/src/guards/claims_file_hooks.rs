//! PROCESS: `LARGE_FILE_EDITED_BY_TOOL`
//!
//! `claims-file-hooks` (feature 376 FR-002; ported from the shell of the same name, feature 449 T031): THE RESEARCH CLAIMS SHEET IS CLAIMED AND
//! ASKED THROUGH `make research-claim` AND `make research-claims`, NEVER OPENED BY HAND (the GM, 2026-10-10: any time a process requires editing a
//! potentially large file, it uses tooling to edit it). A read, an edit, or a Bash command that really touches the file is refused; a `git` command
//! and a search that merely names it in its pattern are not. There is no escape: the tool reads every old line and releases any claim.

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::protocol::{Answer, Event, Guard};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;

/// The guard.
pub const GUARD: Guard = Guard {
    name: "claims-file-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Read|Edit|Write|NotebookEdit",
    decide,
};

const SHEET: &str = "RESEARCH-CLAIMS";

fn re(pattern: &str) -> Regex {
    crate::shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static PATH: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|[\s'"=<>])(?:\S*/)?RESEARCH-CLAIMS\.md(?![\w.-])"#));
static VERB: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[\s;&|('"`])(?:cat|head|tail|less|more|sed|awk|grep|egrep|rg|tee|cp|mv|rm|wc|vi|vim|nano|python3?|perl|truncate|touch)\b|>|<"#,
    )
});

/// Whether the piece runs `make lines` or `make append` (`shared::make::invoked`, 467 T03): the words alone read a script quoting
/// the Makefile's old example (`old='e.g. make lines FILE=.../RESEARCH-CLAIMS.md ...'`) as a touch.
fn makes_a_touch(piece: &str) -> bool {
    crate::shared::make::invoked(piece)
        .iter()
        .any(|t| t == "lines" || t == "append")
}

/// Whether this one piece of a command really touches the sheet: a search's pattern is not the file it searches, and a git command
/// is git's however git is spelled (451 T453: `\git mv` and `command git rm` were read as a touch the bare `git` is not).
fn piece_touches(piece: &str) -> bool {
    let words: Vec<&str> = piece.split_whitespace().collect();
    let mut text = unquoted(piece);
    if words
        .first()
        .is_some_and(|w| ["grep", "egrep", "rg"].contains(w))
    {
        if let Some(pattern) = words[1..].iter().find(|w| !w.starts_with('-')) {
            text = text.replacen(pattern, " ", 1);
        }
    }
    let rest = PATH.replace_all(&text, " ");
    PATH.is_match(&text).unwrap_or(false)
        && crate::shared::spelled::program_of(piece) != "git"
        && (VERB.is_match(&rest).unwrap_or(false) || makes_a_touch(piece))
}

/// `piece` with each quoted argument of words blanked (475 T05): a `make task-add` TITLE naming the sheet's file and the word cp is a
/// mention, as the root CLAUDE.md's match invocations, not mentions asks (463 T102's builder was refused one, 2026-12-01). A quoted
/// lone word (`cat "<the sheet>"`) is still an argument, a quoted script is read ([`a_script`]), and so is a double quote holding `$(`
/// or a backtick, which runs a command (`echo "$(cat <the sheet>)"`): all three are kept.
fn unquoted(piece: &str) -> String {
    let spans = crate::shared::shape::quoted_spans(piece);
    let mut masked = piece.as_bytes().to_vec();
    for &(at, end) in &spans {
        masked[at + 1..end].fill(b' ');
    }
    let mut bytes = piece.as_bytes().to_vec();
    for (at, end) in spans {
        let inner = &piece[at + 1..end];
        let runs = piece.as_bytes()[at] == b'"' && (inner.contains("$(") || inner.contains('`'));
        if !runs && !a_script(&masked[..at]) && inner.contains(char::is_whitespace) {
            bytes[at..=end].fill(b' ');
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The programs whose quoted argument is a program of its own, and `eval`, which runs its quote (lane-124's finding f174).
const SCRIPTED: &[&str] = &[
    "awk", "gawk", "mawk", "sed", "perl", "python", "python3", "ruby", "node", "eval",
];

/// Whether a quote after `before` (the piece up to it, every quote's inside blanked) is a script: a word of the pipeline segment it
/// stands in - after the last `|`, `(` or backtick, so `echo x | awk '...'`, `find -exec awk '...'` and `xargs sed '...'` are read,
/// never the piece's first word alone (lane-124's finding f174) - names a [`SCRIPTED`] program, or the quote follows a flag that takes
/// a script: `-e`, `-c` or a combined short flag ending in `c` (`python3 -c "..."`, `bash -lc "..."`).
fn a_script(before: &[u8]) -> bool {
    let from = before
        .iter()
        .rposition(|&c| matches!(c, b'|' | b'(' | b'`'))
        .map_or(0, |p| p + 1);
    let segment = String::from_utf8_lossy(&before[from..]);
    let words: Vec<&str> = segment.split_whitespace().collect();
    let last = words.last().copied().unwrap_or("");
    words
        .iter()
        .any(|w| SCRIPTED.contains(&crate::shared::spelled::name_of(w)))
        || last == "-e"
        || (last.len() > 1
            && last.starts_with('-')
            && !last.starts_with("--")
            && last.ends_with('c'))
}

/// The tool that would touch the sheet, or None.
pub(crate) fn hit(event: &Event) -> Option<String> {
    let tool = event.tool();
    let input = event.input.get("tool_input")?;
    if ["Read", "Edit", "Write", "MultiEdit", "NotebookEdit"].contains(&tool) {
        let touches = field(input, "file_path").contains(SHEET)
            || field(input, "notebook_path").contains(SHEET);
        return touches.then(|| tool.to_owned());
    }
    let cmd = field(input, "command");
    let touches = tool == "Bash"
        && cmd
            .split("&&")
            .flat_map(|p| p.split("||"))
            .flat_map(|p| p.split([';', '\n']))
            .any(piece_touches);
    touches.then(|| "Bash".to_owned())
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if !event.input.to_string().contains(SHEET) {
        return Vec::new();
    }
    let Some(tool) = hit(event) else {
        return Vec::new();
    };
    log::fire(
        "claims-file",
        "blocked",
        &tool,
        "hand-edit-of-claims-sheet",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: the research claims sheet is not opened by hand ({tool}).\u{1b}[0m\n\n\
Ask and claim through the tool - it prints only the claims on your questions, and records under a lock:\n  \
make research-claims Q=\"0060 0246\"                        who holds these questions now\n  \
make research-claim Q=\"0060 0246\" FEATURE=<n>             claim them (refused if another session holds one)\n  \
make research-claim Q=\"0060 0246\" FEATURE=<n> STATUS=done  release them when the work is done\n  \
make research-claim Q=0060 FEATURE=<n> RELEASE=<owner> WHY=\"<why it is stale>\"   free a stale claim\n  \
make research-claims-move TO=<dir> THEN=\"<switch>\"    move the sheet, under its lock\n"
    ))]
}

#[cfg(test)]
mod tests;
