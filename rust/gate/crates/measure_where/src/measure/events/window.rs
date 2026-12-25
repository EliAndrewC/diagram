// Reads an event log for a window without building the lines outside it. A log holds days of lines and a window a few hours, so building
// every line only for [`super::load_cut`] to drop most of them was much of the time `make task-time` took. A line's time is read from its
// raw text where that is safe ([`lean::raw`]), else by a serde scan that builds no value.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use l7r_text::py_text::strip;
use serde_json::Value;

use memchr::memmem::Finder;

use super::super::lean::{
    self,
    raw::{Key, Raw},
};
use super::Raised;

// What [`dropped`] searches each line for. The finders are built once, because `str::contains` and `str::find` build their searcher again
// on every call, which cost several percent of the whole command.
static T: LazyLock<Key> = LazyLock::new(|| Key::new("t"));
static BG_END: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"BgEnd\""));
static PHASE: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"Phase\""));

// The fields no report reads, dropped as a line is read: the names of the tests that a part of a crate's run was held to, `only`
// (`rustc/only.rs`, 343 MB of the 640 MB of lines that nine days of logs held, 2026-12-25), the crates a build reached beside its own,
// `wide`, and the files a call wrote, `writes`. The readers of the last two parse the logs themselves.
// PROCESS: NONE
const UNREAD: [&str; 3] = ["only", "wide", "writes"];

// Each line of an event log given to `each`, those [`dropped`] names left out unparsed. The log is read a line at a time and never held
// whole. A line whose `t` is missing or no text is parsed all the same and left to the loader, which passes over the first and raises an
// error for the second. A line that is no JSON is passed over.
//
// # Errors
//
// The log cannot be read, or `each` raises one.
pub fn read(
    path: &Path,
    (since, until): (&str, &str),
    stream_until: &str,
    each: &mut dyn FnMut(Value) -> Result<(), Raised>,
) -> Result<(), Raised> {
    let bad = |e: std::io::Error| format!("OSError: {}: {e}", path.display());
    let mut file = BufReader::new(std::fs::File::open(path).map_err(bad)?);
    let mut line = Vec::new();
    while file.read_until(b'\n', &mut line).map_err(bad)? > 0 {
        // invalid UTF-8 is replaced, and a `\r` ends a line as a `\n` does
        for l in String::from_utf8_lossy(&line).split('\r').map(strip) {
            if l.is_empty() || dropped(l, (since, until), stream_until) {
                continue;
            }
            let Ok(mut v) = serde_json::from_str::<Value>(l) else {
                continue;
            };
            if let Some(fields) = v.as_object_mut() {
                for key in UNREAD {
                    fields.shift_remove(key);
                }
            }
            each(v)?;
        }
        line.clear();
    }
    Ok(())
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
