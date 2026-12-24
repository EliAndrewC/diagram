// Reads an event log for a window without building the lines outside it. A log holds days of lines and a window a few hours, so building
// every line only for [`super::load_cut`] to drop most of them was much of the time `make task-time` took. A line's time is read from its
// raw text where that is safe ([`lean::raw`]), else by a serde scan that builds no value.

use std::path::Path;
use std::sync::LazyLock;

use l7r_base::py_text::strip;
use l7r_event_log::guards::event_log_hooks::read::universal;
use serde_json::Value;

use memchr::memmem::Finder;

use super::super::lean::{
    self,
    raw::{Key, Raw},
};

// What [`dropped`] searches each line for. The finders are built once, because `str::contains` and `str::find` build their searcher again
// on every call, which cost several percent of the whole command.
static T: LazyLock<Key> = LazyLock::new(|| Key::new("t"));
static BG_END: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"BgEnd\""));
static PHASE: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"Phase\""));

// The lines of an event log, those [`dropped`] names left out unparsed. A line whose `t` is missing or no text is parsed all the same and
// left to the loader, which passes over the first and raises an error for the second. A line that is no JSON is passed over.
pub fn read(
    path: &Path,
    (since, until): (&str, &str),
    stream_until: &str,
) -> std::io::Result<Vec<Value>> {
    Ok(text(std::fs::read(path)?)
        .split('\n')
        .map(strip)
        .filter(|l| !l.is_empty() && !dropped(l, (since, until), stream_until))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

// A log's text: invalid UTF-8 replaced, and each `\r\n` and `\r` made a `\n`. The text is copied only where one of these changes it: the
// logs the hooks write need neither, and copying a whole log twice took a noticeable part of the time.
fn text(bytes: Vec<u8>) -> String {
    let text = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    if text.contains('\r') {
        universal(&text)
    } else {
        text
    }
}

// Whether the loader would drop `line` for its time: `t` is empty, outside [since, until], or past `stream_until` on a line that is of no
// set-aside kind. The raw values of every `"t":` in the line settle it where they are plain texts and all agree; else serde reads the
// top-level one.
fn dropped(line: &str, (since, until): (&str, &str), stream_until: &str) -> bool {
    // Searched at most once a line, however many `"t":` it holds.
    let aside = std::cell::OnceCell::new();
    let aside = || {
        *aside.get_or_init(|| {
            BG_END.find(line.as_bytes()).is_some() || PHASE.find(line.as_bytes()).is_some()
        })
    };
    let drops = |t: &str| {
        t.is_empty()
            || (!since.is_empty() && t < since)
            || (!until.is_empty() && t > until)
            || (!stream_until.is_empty() && t > stream_until && !aside())
    };
    // Both are false in the end where the values disagree or one of them is no plain text.
    let (mut all, mut none, mut any) = (true, true, false);
    for v in lean::raw::values(line, &T) {
        any = true;
        match v {
            Raw::Text(t) if drops(t) => none = false,
            Raw::Text(_) => all = false,
            Raw::Escaped | Raw::Other => (all, none) = (false, false),
        }
    }
    match (any, all, none) {
        (true, true, _) => true,
        (true, _, true) => false,
        _ => lean::top_text(line, "t").is_some_and(|t| drops(&t)),
    }
}

#[cfg(test)]
mod tests;
