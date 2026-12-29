// The library under the research record's tools: it reads the record, builds its site and checks its pages. `make record`, `make
// quote-verbatim` and the gate's record checks run on it.
//
// Much of it answers as Python does: what counts as whitespace or a letter, on which the record's patterns rest, how a number is rounded,
// and the words of many refusals. A comment here therefore names the Python function whose behavior the code has.
//
// What the guards also need stands in `karo_base`: a cited URL's id, the blocked-domain list, HTML escaping. The patterns of a stored
// original and of its placeholder stand in `karo_maps_record::units`.
//
// There is no cache for the whole process. A reader takes the record's directory and a loaded [`record::questions::Record`], and a caller
// that wants a result kept keeps it.

use std::fmt;

pub mod citations;
pub mod content;
pub mod glossary;
pub mod pages;
pub mod prepass;
pub mod pyre;
pub mod record;
pub mod source_pages;
pub mod sources;
pub mod style;
pub mod tools;
pub mod verbatim;

// A refusal: its kind, by which a caller tells refusals apart, often the name of the Python exception for the same fault, and its message,
// which every caller prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: &'static str,
    pub message: String,
}

impl Error {
    #[must_use]
    pub fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<karo_maps_record::blocked::Fault> for Error {
    fn from(f: karo_maps_record::blocked::Fault) -> Self {
        Self::new(f.kind, f.message)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

// A pattern that the source spells out, compiled; one that does not compile is a bug here, so it panics.
#[must_use]
pub(crate) fn re(pattern: &str) -> fancy_regex::Regex {
    // `karo_text::regex` lifts the regex crate's limit of a million steps, past which a search fails instead of answering. The registry's
    // page is several megabytes, and a lazy scan from an `<em>` that no `</em>` closes runs to its end, past that limit.
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static DECIMAL: std::sync::LazyLock<fancy_regex::Regex> =
    std::sync::LazyLock::new(|| re(r"^\p{Nd}\z"));

// A decimal digit's value, as Python's `int()` reads any of Unicode's: the digits come in runs of ten from a zero, so a digit's value
// is its distance from the first digit of its run, modulo ten.
#[must_use]
pub fn digit_value(c: char) -> Option<u32> {
    let is_digit = |c: char| {
        DECIMAL
            .is_match(c.encode_utf8(&mut [0; 4]))
            .unwrap_or(false)
    };
    if !is_digit(c) {
        return None;
    }
    let mut start = u32::from(c);
    while start > 0 && char::from_u32(start - 1).is_some_and(is_digit) {
        start -= 1;
    }
    Some((u32::from(c) - start) % 10)
}

// The path made absolute: the longest part of it that exists resolved through its links, the rest joined after it. Unlike Python's
// `Path.resolve()`, it takes `.` and `..` out first, by the path's own text, so `link/..` is the folder the link stands in.
#[must_use]
pub fn resolve(p: &std::path::Path) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    let absolute = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let mut clean = PathBuf::new();
    for c in absolute.components() {
        // an absolute path's components hold no `.` (the standard library drops it), so a `..` is the one to read
        if c == Component::ParentDir {
            clean.pop();
        } else {
            clean.push(c.as_os_str());
        }
    }
    // the root always resolves, so the longest part that exists is found
    clean
        .ancestors()
        .find_map(|a| {
            let real = std::fs::canonicalize(a).ok()?;
            let tail = clean.strip_prefix(a).ok()?;
            Some(if tail.as_os_str().is_empty() {
                real
            } else {
                real.join(tail)
            })
        })
        .unwrap_or(clean)
}

// Python's `\s`, as a regex class body.
pub(crate) use karo_text::py_text::SPACE_CLASS;

pub(crate) fn drop_all(pattern: &fancy_regex::Regex, text: &str) -> String {
    pattern.replace_all(text, "").into_owned()
}

// Every match of `pattern` in `text`; a search that fails ends the list.
pub(crate) fn caps<'t>(
    pattern: &fancy_regex::Regex,
    text: &'t str,
) -> Vec<fancy_regex::Captures<'t>> {
    pattern
        .captures_iter(text)
        .map_while(std::result::Result::ok)
        .collect()
}

// A file read as Python's `open(encoding="utf-8").read()`: universal newlines, None where it cannot be read.
pub(crate) fn read(path: &std::path::Path) -> Option<String> {
    karo_gate_core::record::read_text(path).ok()
}

// The JSON parsed, or what is wrong with it, in the JSON library's own words.
pub(crate) fn json(text: &str) -> std::result::Result<serde_json::Value, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

#[cfg(any(test, feature = "testkit"))]
pub mod fixture;

// Whether `name` ends in `.<ext>`, its case as written: a page's or a fragment's suffix is the record's own spelling, never a user's, so a
// name with the suffix in other letters is none of the record's files.
#[must_use]
pub fn has_ext(name: &str, ext: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| e == ext)
}
// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
