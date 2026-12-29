// The uncited pages: a page a session read and the record never cited is judged once, and is kept or recorded as not kept with its
// reasons.
//
// Whatever the archive stores a full copy of should have a write-up, and most of these pages, blog posts and dead ends, are worth
// neither. For those a line is stored that says the page was read and why it was not kept, so that no later session reads it again.
//
// - The pages still to judge are computed, never listed ([`set::uncited_set`]).
// - [`rule`] gives the verdicts that need no judgment, and the `source-filter` agent judges the rest from bundles of whole pages
//   ([`bundles`]).
// - A page not kept is a line of `research/not-kept.jsonl`. A page kept is a line of the kept list, and then has a registry entry
//   ([`entries`]). Only [`lists`] writes those lists.
// - [`imports`] checks the copies the page cache imported, and [`cli`] is the command line.

use std::path::{Path, PathBuf};

use fancy_regex::Regex;

pub use karo_gate_core::Reply;
pub use l7r_gate_archive::{Error, Result};

pub mod bundles;
pub mod cli;
pub mod dupes;
pub mod entries;
pub mod fetch;
pub mod imports;
pub mod lists;
pub mod random;
pub mod rule;
pub mod set;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod testkit;

// The list of the pages kept, which the archive reads too.
pub const KEPT: &str = l7r_gate_archive::ops::KEPT;
// The pages not kept, each with its reasons. Every clone appends to this file, so git merges it by keeping both sides' lines.
pub const NOT_KEPT: &str = karo_maps_record::attempts::NOT_KEPT;
// What the check of the imported copies found, and the verdicts that a reader then let stand ([`imports`]).
pub const MISFILED: &str = "specs/312-uncited-source-catalog/import-check.jsonl";
// The registry.
pub const SOURCES: &str = "research/sources";
// The uncited works' group of the registry.
pub const UNCITED: &str = karo_maps_record::attempts::UNCITED;
// The reasons a not-kept line may give.
pub const REASONS: [&str; 6] = [
    "off-topic",
    "modern-only",
    "unreliable-kind",
    "no-substance",
    "duplicate",
    "unreadable",
];
// The access states a not-kept line may give, for a page that no route can read.
pub const ACCESS: [&str; 4] = ["bot-refused", "down", "gone", "paywalled"];
// A shell: saved text this thin is usually the page's frame and not the page, such as a site's name, a page's navigation or a
// frameset's notice that it needs frames. The fetch reads such a page again, rendered in a browser, and one that every route leaves
// under [`EMPTY`] characters is ruled unreadable, not judged.
pub const SHELL_CHARS: usize = 600;
pub const EMPTY: usize = 100;

// A pattern written for Python's `re`, compiled to match as it does there: `\s` takes in the characters U+001C to U+001F, and `$`
// also matches before a last newline.
pub(crate) fn py(pattern: &str) -> Regex {
    l7r_gate_research::pyre::py(pattern)
}

// Each run of whitespace made one space. Whitespace is what Python takes for it, which adds U+001C to U+001F to what Rust does.
#[must_use]
pub fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if karo_text::py_text::is_space(c) {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
    out
}

// `str::trim`, but of the whitespace [`squeeze`] reads.
#[must_use]
pub fn strip(text: &str) -> &str {
    karo_text::py_text::strip(text)
}

#[must_use]
pub fn chars(text: &str) -> usize {
    text.chars().count()
}

#[must_use]
pub fn first(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

// An estimate: a CJK character is about a token, and any other character about a quarter of one.
#[must_use]
pub fn tokens(text: &str) -> usize {
    let c = text
        .chars()
        .filter(|ch| matches!(u32::from(*ch), 0x3000..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff))
        .count();
    c + (chars(text) - c) / 4
}

// The local date, as `YYYY-MM-DD`.
#[must_use]
pub fn today() -> String {
    karo_maps_record::attempts::today()
}

// The tree whose `research/` holds the record's lists: the clone, or `KARO_ATTEMPTS_ROOT` where a test sets it.
#[must_use]
pub fn base(root: &Path) -> PathBuf {
    karo_maps_record::attempts::base(root)
}

// The directory whose blocked list a URL is checked against.
#[must_use]
pub fn record_dir(root: &Path) -> PathBuf {
    root.join("research")
}

// A page's saved text, however long ago it was saved.
//
// # Errors
// A cached file that is not UTF-8, or a `meta.json` that is no mapping or has no usable `fetched` time. A `meta.json` that is
// missing or is not JSON is no error: the page has no saved text.
pub fn text_of(home: &Path, url: &str) -> Result<Option<String>> {
    Ok(l7r_gate_research::pages::cached(home, url, 10_000.0, false)?.map(|c| c.text))
}

// A text's lines, each with its line break. They break where Python breaks them, which is at more characters than `str::lines`
// knows, such as U+000B and U+2028.
#[must_use]
pub fn lines_keep(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end = match c {
            '\r' if it.peek().is_some_and(|(_, n)| *n == '\n') => {
                it.next();
                i + 2
            }
            '\n'
            | '\r'
            | '\x0b'
            | '\x0c'
            | '\x1c'..='\x1e'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(&text[start..end]);
        start = end;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

// As [`lines_keep`], without the line breaks.
#[must_use]
pub fn lines(text: &str) -> Vec<&str> {
    karo_records::features::splitlines(text)
}

// A file's text, with `\r\n` and a lone `\r` read as `\n`.
//
// # Errors
// Unreadable (`FileNotFoundError` where it is missing), or not UTF-8.
pub fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| os_error(&e, path))?;
    let text = String::from_utf8(bytes).map_err(|e| {
        Error::new(
            "UnicodeDecodeError",
            format!("'utf-8' codec can't decode: {e}"),
        )
    })?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

pub fn write_text(path: &Path, text: &str) -> Result<()> {
    std::fs::write(path, text).map_err(|e| os_error(&e, path))
}

pub fn mkdir(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path).map_err(|e| os_error(&e, path))
}

pub fn remove_file(path: &Path) -> Result<()> {
    std::fs::remove_file(path).map_err(|e| os_error(&e, path))
}

// An I/O failure under the name and in the words Python gives it, since this crate names its errors after Python's exceptions.
#[must_use]
pub fn os_error(e: &std::io::Error, path: &Path) -> Error {
    let kind = match e.kind() {
        std::io::ErrorKind::NotFound => "FileNotFoundError",
        std::io::ErrorKind::AlreadyExists => "FileExistsError",
        std::io::ErrorKind::IsADirectory => "IsADirectoryError",
        std::io::ErrorKind::NotADirectory => "NotADirectoryError",
        std::io::ErrorKind::PermissionDenied => "PermissionError",
        _ => "OSError",
    };
    Error::new(
        kind,
        format!(
            "[Errno {}] {}: '{}'",
            e.raw_os_error().unwrap_or(0),
            strerror(e),
            path.display()
        ),
    )
}

// The C library's words for an error, without the " (os error N)" that Rust appends.
fn strerror(e: &std::io::Error) -> String {
    let s = e.to_string();
    s.rfind(" (os error ")
        .map_or(s.clone(), |i| s[..i].to_owned())
}

// # Errors
// Not JSON: a `JSONDecodeError`, but in the words of the JSON library used here, not in Python's.
pub fn loads(text: &str) -> Result<serde_json::Value> {
    karo_text::pyjson::loads(text).map_err(|e| Error::new("JSONDecodeError", e.to_string()))
}

#[must_use]
pub fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// A path's entries in path order, hidden ones too; none where it is no directory.
#[must_use]
pub fn entries(dir: &Path) -> Vec<PathBuf> {
    l7r_gate_archive::ops::sorted_entries(dir, true)
}

// Whether a name matches the glob `[0-9]*-*.html`: it opens with an ASCII digit, has a `-` after it, and ends in `.html`.
#[must_use]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the glob's `.html` matched the name's case exactly, as this does"
)]
pub fn numbered_html(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && name.len() >= 6
        && name.ends_with(".html")
        && name[1..name.len() - 5].contains('-')
}

// The registry's entry files, from all its groups, in path order.
#[must_use]
pub fn registry_files(root: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = entries(&base(root).join(SOURCES))
        .into_iter()
        .flat_map(|d| karo_base::number_ranges::listed(&d))
        .filter(|f| numbered_html(&name_of(f)))
        .collect();
    out.sort();
    out
}

// The key in an entry's file name, `<number>-<key>.html`; none for a name of another shape.
#[must_use]
pub fn key_of(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".html")?;
    let (digits, key) = stem.split_once('-')?;
    let numeric = !digits.is_empty()
        && digits
            .chars()
            .all(|c| l7r_gate_archive::ops::decimal(c).is_some());
    (numeric && !key.is_empty() && !key.contains(['\n'])).then_some(key)
}

#[must_use]
pub fn registry_keys(root: &Path) -> std::collections::BTreeSet<String> {
    registry_files(root)
        .iter()
        .filter_map(|f| key_of(&name_of(f)).map(str::to_owned))
        .collect()
}

// The files of `dir`, its number folders' among them, whose whole key is `key`, in path order: `0100-a-b.html` is not a file of the key `b`.
#[must_use]
pub fn entry_files(dir: &Path, key: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = karo_base::number_ranges::listed(dir)
        .into_iter()
        .filter(|f| key_of(&name_of(f)) == Some(key))
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests;
