//! A first filter cheaper than any serde scan (462 T608): the values a JSON line writes after its key `"<key>":`, read as raw text, so a
//! reader passes over a line outside its window without scanning it.
//!
//! WHY. After 462 T571 `make task-time` over 2026-11-27T02:00Z-05:00Z (`--back 6h`) still spent 10.2 G instructions in
//! `events::load_all` and 16.1 G in `read_subagents` of 35.3 G (callgrind, 2026-11-29): each event-log line and each transcript usage
//! row was scanned whole by serde (`lean::top_text`, `lean::usage_row`) only to learn its time lay outside the window.
//!
//! WHY IT KEEPS THE SAME ROWS. Every writer of these lines (`serde_json`, `JSON.stringify`, Python's `json.dumps`) writes a key as
//! `"<key>":`, no escape in it and no space before its colon, so the line's top-level value of `key` is ONE of the occurrences found
//! here (a nested object's key of the same name, and a key ending `\"<key>`, are found too). A reader that skips a line only where
//! EVERY occurrence would have it skipped therefore skips only lines its full reading drops. Inside a JSON text a quote is escaped, so
//! no text's content is taken for a key; a text value holding a backslash is not read raw ([`Raw::Escaped`]), the caller parsing it.

/// One value written after `"<key>":`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raw<'a> {
    /// A JSON text with no backslash: its content.
    Text(&'a str),
    /// A text holding a backslash, or one never closed: not read raw.
    Escaped,
    /// Any other value (a number, `null`, a list, an object).
    Other,
}

/// A key's `"<key>":` as a `memmem` finder, built once and kept by its reader (472 T10).
///
/// WHY. `make task-time` over 2026-11-27T02:00Z-05:00Z (`--back 6h`) searched each line by `str::find` on a pattern formatted afresh
/// for it: 1.08 G of 29.8 G instructions under `events::window::dropped` (`StrSearcher::next_match`, 1,365,660 calls) and 1.09 G under
/// `spent::usage_rows` (callgrind, measured 2026-11-30 on 462 T621's build) - each call building its searcher again.
pub struct Key(memchr::memmem::Finder<'static>);

impl Key {
    /// The finder of `"<key>":`.
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self(memchr::memmem::Finder::new(format!("\"{key}\":").as_bytes()).into_owned())
    }
}

/// Each value `line` writes after `"<key>":`, in order.
pub fn values<'a>(line: &'a str, key: &'a Key) -> impl Iterator<Item = Raw<'a>> {
    let step = key.0.needle().len();
    let mut rest = line;
    std::iter::from_fn(move || {
        // the needle is ASCII and starts and ends at a char boundary, so the cut after it does too
        let at = key.0.find(rest.as_bytes())?;
        rest = &rest[at + step..];
        Some(value(rest))
    })
}

/// Whether `line` writes `"<key>":` at least once and `skip` holds for every value so written: a line the caller may pass over.
#[must_use]
pub fn every(line: &str, key: &Key, skip: impl Fn(Raw<'_>) -> bool) -> bool {
    let mut any = false;
    for v in values(line, key) {
        any = true;
        if !skip(v) {
            return false;
        }
    }
    any
}

/// The value at the head of `rest` (white space before it passed over).
fn value(rest: &str) -> Raw<'_> {
    let rest = rest.trim_start_matches([' ', '\t', '\n', '\r']);
    let Some(body) = rest.strip_prefix('"') else {
        return Raw::Other;
    };
    match body.find(['"', '\\']) {
        Some(end) if body.as_bytes()[end] == b'"' => Raw::Text(&body[..end]),
        _ => Raw::Escaped,
    }
}

#[cfg(test)]
mod tests;
