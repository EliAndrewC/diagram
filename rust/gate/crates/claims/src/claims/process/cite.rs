//! The citations (plan D9): in Rust a `//`, `///` or `//!` comment, in shell, a Makefile or TOML a `#` comment, opening with
//! `PROCESS:` and its idents, comma-separated, each bare or in one pair of backticks (479 T37); in Markdown an HTML comment `<!-- PROCESS: ... -->`. Read from every tracked or
//! untracked (not ignored) file under `CITED`; a file of another kind (a JSON knob file has no comments) cites nothing.
//!
//! A comment marker counts only at a line's start or after white space, so a string literal holding the form (a test's fixture) is
//! no citation; and a citation whose words open with `<` is the form written out with a placeholder (`docs/process/process-idents.md`), no
//! citation either.
//!
//! Moved here from `checks`' `process_idents` by feature 479 T15, so the process claims (`super`) read the very citations `check
//! process-idents` reads (plan D14); `checks` re-exports it.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::record::repo::git;

/// Where a citation is read (plan job 2 of T05).
pub const CITED: [&str; 6] = [
    "rust/gate",
    "rust/guard",
    "scripts",
    "Makefile",
    ".claude/agents",
    "docs",
];

fn build(pattern: &str) -> Regex {
    l7r_shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static SLASHES: LazyLock<Regex> = LazyLock::new(|| build(r"(?:^|\s)//[/!]?\s*PROCESS:(.*)$"));
static HASH: LazyLock<Regex> = LazyLock::new(|| build(r"(?:^|\s)#+\s*PROCESS:(.*)$"));
static HTML: LazyLock<Regex> = LazyLock::new(|| build(r"<!--\s*PROCESS:(.*?)-->"));
/// An ident, bare or quoted in one pair of backticks (479 T37: clippy's `doc_markdown` machine fix, `make lint-fix`, quotes a doc
/// line's ident so).
const NAME: &str = r"(?:`[A-Za-z][A-Za-z0-9_]*`|[A-Za-z][A-Za-z0-9_]*)";
static NAMES: LazyLock<Regex> =
    LazyLock::new(|| build(&format!(r"^\s*({NAME}(?:\s*,\s*{NAME})*)")));

/// One citation: its file, its line and the idents it names (none: a citation naming nothing).
pub struct Citation {
    pub path: String,
    pub line: usize,
    pub names: Vec<String>,
}

/// The comment form a file's kind cites in, none for a kind that cites nothing.
fn form(path: &str) -> Option<&'static Regex> {
    let base = path.rsplit('/').next().unwrap_or(path);
    let ext = base.rsplit_once('.').map(|(_, e)| e);
    match ext {
        Some("rs") => Some(&SLASHES),
        Some("md") => Some(&HTML),
        Some("sh" | "bash" | "toml" | "mk") | None => Some(&HASH),
        _ if base.starts_with("Makefile") => Some(&HASH),
        _ => None,
    }
}

/// The idents a citation's words name, none where the words open with a placeholder (`None`: no citation).
fn names(words: &str) -> Option<Vec<String>> {
    if words.trim_start().starts_with('<') {
        return None;
    }
    let list = NAMES
        .captures(words)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map_or("", |m| m.as_str());
    Some(
        list.split(',')
            .map(|w| w.trim().trim_matches('`'))
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Every citation in `text`, the file at `path`.
pub fn of(path: &str, text: &str) -> Vec<Citation> {
    let Some(pattern) = form(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if !line.contains("PROCESS:") {
            continue;
        }
        for caps in pattern.captures_iter(line).map_while(Result::ok) {
            let words = caps.get(1).map_or("", |m| m.as_str());
            if let Some(names) = names(words) {
                out.push(Citation {
                    path: path.to_owned(),
                    line: n + 1,
                    names,
                });
            }
        }
    }
    out
}

/// Every file under `CITED` at `root` of a kind that cites, tracked or untracked (not ignored), sorted.
#[must_use]
pub fn files(root: &Path) -> Vec<String> {
    let mut args = vec![
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ];
    args.extend(CITED);
    let mut paths: Vec<String> = git(root, &args)
        .split('\0')
        .filter(|p| !p.is_empty() && form(p).is_some())
        .map(str::to_owned)
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// Every citation under `CITED` at `root`.
#[must_use]
pub fn read(root: &Path) -> Vec<Citation> {
    files(root)
        .iter()
        .filter_map(|p| {
            std::fs::read_to_string(root.join(p))
                .ok()
                .map(|t| of(p, &t))
        })
        .flatten()
        .collect()
}
