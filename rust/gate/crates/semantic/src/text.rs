// A page as the index reads and cuts it. Offsets count characters (code points), not bytes, as the spans stored in the index do.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::py_text::is_space;

use crate::{Error, Result, MODEL};

static COMMENT: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?s)<!--.*?-->").unwrap_or_else(|e| unreachable!("{e}"))
});
static TAG: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"<[^>]+>").unwrap_or_else(|e| unreachable!("{e}")));

// A file's text: bad bytes as U+FFFD, `\r\n` and a lone `\r` as `\n`.
//
// # Errors
// The file cannot be read, a folder named `*.txt` among them.
pub fn read_lossy(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| Error(format!("{e}: '{}'", path.display())))?;
    Ok(String::from_utf8_lossy(&bytes)
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}

// Each run of whitespace made one space, at the ends too.
#[must_use]
pub fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if is_space(c) {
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

// A record page's visible text: comments and tags dropped, entities read, whitespace collapsed.
#[must_use]
pub fn strip_html(text: &str) -> String {
    let text = COMMENT.replace_all(text, " ");
    let text = TAG.replace_all(&text, " ");
    let text = karo_os::html_text::unescape(&text);
    karo_text::py_text::strip(&squeeze(&text)).to_owned()
}

// The (start, end) of each passage of `text`: each at most `size` characters, cut at the last space in its second half, or at `size` where
// that half has none (Japanese and Chinese). Together they cover the text but for whitespace.
#[must_use]
pub fn passages(text: &[char], size: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut i, n) = (0, text.len());
    while i < n {
        while i < n && is_space(text[i]) {
            i += 1;
        }
        if i >= n {
            break;
        }
        let mut end = (i + size).min(n);
        if end < n {
            let from = i + size / 2;
            let cut = (from..end).rev().find(|&j| text[j] == ' ');
            if let Some(cut) = cut.filter(|&c| c > i) {
                end = cut;
            }
        }
        out.push((i, end));
        i = end;
    }
    out
}

// A passage's key, a hash of the model and its text, so that a changed passage or a new model is embedded again.
#[must_use]
pub fn fingerprint(text: &str) -> String {
    let mut h = karo_os::sha1::hex(format!("{MODEL}\n{text}").as_bytes());
    h.truncate(20);
    h
}

// The characters of `chars` from `start` to `end`: a negative offset counts from the end, and one past the end stops there.
#[must_use]
pub fn slice(chars: &[char], start: i64, end: i64) -> String {
    let n = i64::try_from(chars.len()).unwrap_or(i64::MAX);
    let at = |v: i64| usize::try_from(if v < 0 { (n + v).max(0) } else { v.min(n) }).unwrap_or(0);
    let (s, e) = (at(start), at(end));
    if s >= e {
        return String::new();
    }
    chars[s..e].iter().collect()
}

// `s` cut to `width` characters.
#[must_use]
pub fn first(s: &str, width: usize) -> String {
    s.chars().take(width).collect()
}

#[cfg(test)]
mod tests;
