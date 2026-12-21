// A BUILDER READS A LARGE FILE BY ITS PART, NEVER WHOLE (499 T20): a pool builder's Read with no offset and no limit, and a Bash
// `cat` whose output reaches the call's result (no pipe after it, no redirect to a file), of a file over the bar
// (`l7r_lane::tiers::read_bar`, the knob `builder-read-bar`, 8,000 bytes) are refused before they run, naming the file's bytes and
// lines and the ranged read that replaces it: `grep -n` for the place, then `sed -n '<a>,<b>p'` (the Read tool's offset and limit).
//
// WHY: 499 T16's estimate (`docs/records/measurements/2026-12-20/499-t16-context-cut/results.md`): of 97 builder sessions capped
// 2026-12-17 to 12-20, a whole read refused over 8 kB keeps 67 under the 300k cap and saves 6.5% of all 502 sessions' tokens with
// half the cut read back, where halving the rules read at launch keeps 3.
//
// NOT REFUSED: a file the brief orders read whole (its `Read first` rules, its REPORT line's format; a file it names elsewhere is
// a working read, refused); an image or a
// PDF, which the Read tool shows, not prints; a `cat` piped on or written to a file; a file that does not stand. The escapes,
// each recorded (`make guard-log GUARD=builder-confine`): `WHOLE_READ_OK="<reason>"` in a Bash command, and a brief line
// `WHOLE_READ_OK: <reason>` for the Read tool.
// GUARD_EDIT_OK: 499 T20 - adding an operation, a pool builder's whole read of a large file refused

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::shape::shlex;
use l7r_base::spelled::{command_at, name_of};
use l7r_base::state::field;
use l7r_tree_walk::tree::{fed_by, shown};

// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "WHOLE_READ_OK";

// The file kinds the Read tool shows rather than prints, read whole as their only form.
const SHOWN: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "pdf"];

// The files the call `tool` with `input` reads whole, from the shell's directory `cwd`: a Read's with no range, or each operand of
// a `cat` whose output nothing after it takes.
pub(crate) fn read(tool: &str, input: &Value, cwd: &str) -> Vec<PathBuf> {
    match tool {
        "Read" => {
            let path = field(input, "file_path");
            let ranged = ["offset", "limit", "pages"]
                .iter()
                .any(|k| input.get(*k).is_some_and(|v| !v.is_null()));
            if ranged || path.is_empty() {
                return Vec::new();
            }
            vec![PathBuf::from(path)]
        }
        "Bash" => catted(field(input, "command"), cwd),
        _ => Vec::new(),
    }
}

// The files every `cat` in `cmd` shows the call, each resolved from where the shell stands after the `cd`s before it.
fn catted(cmd: &str, cwd: &str) -> Vec<PathBuf> {
    if !cmd.contains("cat") {
        return Vec::new();
    }
    let pieces = fed_by(cmd);
    let mut dir = PathBuf::from(cwd);
    let mut files = Vec::new();
    for (i, (seg, _)) in pieces.iter().enumerate() {
        let Some(words) = shlex(&shown(seg)) else {
            continue;
        };
        let at = command_at(&words);
        let Some(program) = words.get(at).map(|w| name_of(w)) else {
            continue;
        };
        let args = &words[at + 1..];
        if program == "cd" {
            if let Some(to) = args.iter().find(|a| !a.starts_with('-')) {
                dir = dir.join(to);
            }
            continue;
        }
        // a cat whose output a later command takes, or that writes it to a file, shows the call none of it
        let piped = pieces[i + 1..].iter().any(|(_, from)| from.contains(&i));
        let redirected = args
            .iter()
            .any(|a| a.starts_with('>') || a.starts_with("1>") || a.starts_with("&>"));
        if program != "cat" || piped || redirected {
            continue;
        }
        files.extend(
            args.iter()
                .filter(|a| !a.starts_with('-') && !a.starts_with('<'))
                .map(|a| dir.join(a)),
        );
    }
    files
}

// The file `path` over `bar` bytes, with its bytes and lines, where it is a file of text the brief `brief` does not name.
pub(crate) fn over(path: &Path, bar: u64, brief: &str) -> Option<(u64, usize)> {
    let meta = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)?;
    let shown_whole = path
        .extension()
        .is_some_and(|e| SHOWN.contains(&e.to_string_lossy().to_ascii_lowercase().as_str()));
    if meta.len() <= bar || shown_whole || named(path, brief) {
        return None;
    }
    #[expect(
        clippy::naive_bytecount,
        reason = "one count of one file's lines, not worth the bytecount dependency"
    )]
    let lines = std::fs::read(path)
        .map(|b| b.iter().filter(|c| **c == b'\n').count())
        .unwrap_or_default();
    Some((meta.len(), lines))
}

// The brief's lines that order a file read whole: its launch rules (`Read first: ...`) and its report's format (`REPORT to ...
// as <format> says`). A file the brief names elsewhere - the task's sources, results, scripts - is a working read, which the bar
// is for (499 T20's plan review).
const ORDERED: [&str; 2] = ["Read first", "REPORT"];

// Whether the brief `brief` orders the file `path` read whole: its name stands as a word, after a space, a slash or a quote, on
// one of the `ORDERED` lines.
fn named(path: &Path, brief: &str) -> bool {
    // a path with no file name (`/`, `..`) names nothing
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    !name.is_empty()
        && brief
            .lines()
            .filter(|l| ORDERED.iter().any(|o| l.trim_start().starts_with(o)))
            .any(|line| {
                line.match_indices(&name).any(|(at, _)| {
                    let before = line[..at].chars().next_back();
                    let after = line[at + name.len()..].chars().next();
                    before.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '_' | '.'))
                        && after.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '_'))
                })
            })
}

// The refusal of the whole reads `over` (each a file, its bytes and lines) past `bar` bytes, `shell` whether a Bash command made
// them.
pub(crate) fn refusal(over: &[(PathBuf, u64, usize)], bar: u64, shell: bool) -> String {
    let mut text = format!(
        "BLOCKED (builder-confine): a builder reads a file over {bar} bytes by its part, not whole:\n"
    );
    for (path, bytes, lines) in over {
        // a write to a String cannot fail
        let _ = writeln!(text, "  {} ({bytes} bytes, {lines} lines)", path.display());
    }
    // the Read tool carries no command, so its escape is the brief's line alone
    let (part, escape) = if shell {
        ("", format!("{TOKEN}=\"<reason>\" in the command"))
    } else {
        (
            "the Read tool's offset and limit or ",
            format!("the brief line `{TOKEN}: <reason>`"),
        )
    };
    let _ = write!(
        text,
        "Find the place with `grep -n '<words>' <file>`, then read its lines with {part}`sed -n '<a>,<b>p' <file>`. The whole file truly needed: {escape}, the reason two words or more and eight characters."
    );
    text
}
