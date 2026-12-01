//! An event log read for a window: a line [`super::load_cut`] would drop is never built (462 T571), and since 462 T608 never scanned
//! by serde either where its time can be read raw ([`lean::raw`]).
//!
//! WHY. `make task-time` over 2026-11-27T02:00Z-05:00Z (`--back 6h`) read every log line from its read-back to the logs' end, two days
//! of lines for a window of nine hours, each line scanned by serde for its `t` (`lean::top_text`) and each after the window built whole
//! as a `Value` map, only for the caller to drop it.

use std::path::Path;
use std::sync::LazyLock;

use l7r_shared::guards::event_log_hooks::read::universal;
use l7r_shared::py_text::strip;
use serde_json::Value;

use memchr::memmem::Finder;

use super::super::lean::{
    self,
    raw::{Key, Raw},
};

/// Each finder [`dropped`] searches a line with, built once (472 T10): a `str::contains` or `str::find` builds its searcher on every
/// call - 1.08 G of 29.8 G instructions under `dropped` over 2026-11-27T02:00Z-05:00Z `--back 6h` (callgrind, measured 2026-11-30).
/// A line's `"t":`.
static T: LazyLock<Key> = LazyLock::new(|| Key::new("t"));
/// A set-aside kind's name, `"BgEnd"`.
static BG_END: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"BgEnd\""));
/// A set-aside kind's name, `"Phase"`.
static PHASE: LazyLock<Finder<'static>> = LazyLock::new(|| Finder::new(b"\"Phase\""));

/// `read_jsonl` of an event log, a line whose top-level `t` is a text the loader drops left unparsed: empty, outside [since, until],
/// or past `stream_until` on a line that cannot be a set-aside kind's (neither `"BgEnd"` nor `"Phase"` written in it). A line whose
/// `t` is missing or no text is parsed whole, so its error is raised as before.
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

/// A log's bytes as `read_jsonl` reads them - invalid UTF-8 replaced, each `\r\n` and `\r` a `\n` - copied only where that changes
/// them (462 T617): a log written by the hooks is UTF-8 with no `\r`, and `from_utf8_lossy` and `universal` each copied it whole
/// (1.1 G instructions each over 2026-11-27T02:00Z-05:00Z `--back 6h`, callgrind, measured 2026-11-29).
fn text(bytes: Vec<u8>) -> String {
    let text = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    if text.contains('\r') {
        universal(&text)
    } else {
        text
    }
}

/// Whether the loader drops `line` by its time: read raw where every `"t":` it writes is a plain text and the loader drops all of
/// them or none, else by its top-level `t` as serde reads it.
fn dropped(line: &str, (since, until): (&str, &str), stream_until: &str) -> bool {
    // searched at most once a line, however many `"t":` it writes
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
    // each value read raw: dropped by all, by none, or neither said (a value not a plain text among them, or none written)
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
