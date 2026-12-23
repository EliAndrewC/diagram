// Finds the values a JSON line has under a key by searching its raw text. Even a serde scan that builds little or nothing took a large
// part of `make task-time`, and most lines are scanned only to learn that they lie outside the window; this search is cheaper.
//
// The search also finds keys of the same name in nested objects, so it cannot tell which value is the line's own. It can still prove that
// a line may be skipped: the writers of these lines put a key as `"<key>":`, with no escape and no space before the colon, so the line's
// own value is always ONE of those found, and a line for which EVERY value found says skip is one that a full reading would skip. A key
// inside a text is never found, because its quotes are escaped there.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raw<'a> {
    // The content of a text that holds no backslash.
    Text(&'a str),
    // A text that holds a backslash, or one that is never closed. The caller must parse the line.
    Escaped,
    Other,
}

// A searcher for one key. It is built once and kept, because `str::find` builds its searcher again on every call, which cost several
// percent of `make task-time` over a log's many lines.
pub struct Key(memchr::memmem::Finder<'static>);

impl Key {
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self(memchr::memmem::Finder::new(format!("\"{key}\":").as_bytes()).into_owned())
    }
}

// Each value `line` has after `"<key>":`, nested ones included, in order.
pub fn values<'a>(line: &'a str, key: &'a Key) -> impl Iterator<Item = Raw<'a>> {
    let step = key.0.needle().len();
    let mut rest = line;
    std::iter::from_fn(move || {
        // The needle is ASCII, so the text can be cut right after it.
        let at = key.0.find(rest.as_bytes())?;
        rest = &rest[at + step..];
        Some(value(rest))
    })
}

// Whether a reader may pass over `line`: it has the key at least once, and `skip` holds for every value found.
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

// The value that `rest` begins with, white space before it passed over.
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
