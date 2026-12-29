// The items of a Rust file, each with the comment above it, and the blocks of a Markdown section: what a claim of either kind sits on.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::sha256;
use karo_gate_comments::comment_form;
use karo_text::py_text::{collapse, strip};

use crate::re;

// The form of every fingerprint here: the first 16 hex digits of the text's SHA-256.
pub fn sha(text: &str) -> String {
    sha256::hex(text.as_bytes())[..16].to_owned()
}

pub static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?-->"));
static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"\A\s{0,3}(?:[-*+]|\d+[.)])\s"));

// A procedure section's blocks (its paragraphs, list items and table rows), each with its whitespace folded and its comments out.
pub fn section_blocks(body: &str) -> Vec<String> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for raw in COMMENT.replace_all(body, " ").split('\n') {
        let line = strip(raw);
        if line.is_empty() || line.chars().all(|c| "|-: ".contains(c)) {
            out.push(Vec::new());
            continue;
        }
        let starts = line.starts_with(['|', '#']) || LIST_ITEM.is_match(raw).unwrap_or(false);
        let after_table = out
            .last()
            .and_then(|b| b.first())
            .is_none_or(|first| first.starts_with(['|', '#']));
        if starts || after_table {
            out.push(vec![line.to_owned()]);
        } else if let Some(last) = out.last_mut() {
            last.push(line.to_owned());
        }
    }
    out.iter()
        .filter(|b| !b.is_empty())
        .map(|b| collapse(&b.join(" ")))
        .collect()
}

static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"\A\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern\s+"C")\s+)*(fn|struct|enum|trait|impl|const|static|type|mod)\b\s*(?:<[^>]*>\s*)?([A-Za-z_][A-Za-z0-9_]*)?"#,
    )
});
static IMPL_FOR: LazyLock<Regex> = LazyLock::new(|| re(r"\bfor\s+([A-Za-z_][A-Za-z0-9_]*)"));
static IMPL_OF: LazyLock<Regex> =
    LazyLock::new(|| re(r"impl\s*(?:<[^>]*>\s*)?([A-Za-z_][A-Za-z0-9_]*)"));
// The lines of `text`, each with its line end. A line ends wherever Python's `str.splitlines` ends one, which is at more characters
// than `\n`.
pub fn splitlines_keep(text: &str) -> Vec<String> {
    // sliced at each line end, not built a char at a time: the char pushes were about 9% of the claims walk
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let end = match c {
            '\r' => match chars.peek() {
                Some(&(j, '\n')) => {
                    chars.next();
                    j + 1
                }
                _ => i + 1,
            },
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(text[start..end].to_owned());
        start = end;
    }
    if start < text.len() {
        out.push(text[start..].to_owned());
    }
    out
}

// [`splitlines_keep`] with the line ends dropped.
pub fn splitlines(text: &str) -> Vec<String> {
    const ENDS: &str = "\r\n\x0b\x0c\x1c\x1d\x1e\u{85}\u{2028}\u{2029}";
    splitlines_keep(text)
        .into_iter()
        .map(|l| {
            if let Some(s) = l.strip_suffix("\r\n") {
                return s.to_owned();
            }
            l.strip_suffix(|c: char| ENDS.contains(c))
                .map_or_else(|| l.clone(), str::to_owned)
        })
        .collect()
}

// The char just past the item that opens at char `start`: past its matching `}`, or past the `;` of an item with no body. Strings,
// char literals and comments are skipped.
fn item_end(text: &[char], start: usize) -> usize {
    let len = text.len();
    let (mut at, mut depth, mut nest) = (start, 0i64, 0i64);
    let find = |from: usize, needle: &[char]| (from..len).find(|&k| text[k..].starts_with(needle));
    while at < len {
        let ch = text[at];
        if text[at..].starts_with(&['/', '/']) {
            at = find(at, &['\n']).unwrap_or(len);
            continue;
        }
        if text[at..].starts_with(&['/', '*']) {
            at = find(at + 2, &['*', '/']).map_or(len, |k| k + 2);
            continue;
        }
        // a raw literal (`r"..."`, `r#"..."#`, `br#"..."#`) ends at a quote followed by its own hashes, and a backslash inside it
        // escapes nothing. Read as a plain string, its first inner quote would close it, and the unit would run on past the next
        // items, which would then have no key
        if let Some(close) = raw_literal_end(text, at) {
            at = close;
            continue;
        }
        if ch == '"' {
            let mut k = at + 1;
            while k < len && text[k] != '"' {
                k += if text[k] == '\\' { 2 } else { 1 };
            }
            at = k + 1;
            continue;
        }
        if ch == '\'' && at + 2 < len && (text[at + 2] == '\'' || text[at + 1] == '\\') {
            at = find(at + 2, &['\'']).map_or(len, |k| k + 1);
            continue;
        }
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            '(' | '[' => nest += 1,
            ')' | ']' => nest -= 1,
            ';' if depth == 0 && nest == 0 => return at + 1,
            _ => {}
        }
        at += 1;
    }
    len
}

// The char just past the raw string literal that opens at char `at` (`r` or `br`, then hashes and a quote), or None where none
// opens there. An `r` that ends an identifier opens nothing.
fn raw_literal_end(text: &[char], at: usize) -> Option<usize> {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    if at > 0 && ident(text[at - 1]) {
        return None;
    }
    let mut k = at;
    if text.get(k) == Some(&'b') {
        k += 1;
    }
    if text.get(k) != Some(&'r') {
        return None;
    }
    k += 1;
    let hashes = text[k..].iter().take_while(|&&c| c == '#').count();
    k += hashes;
    if text.get(k) != Some(&'"') {
        return None;
    }
    let mut j = k + 1;
    while j < text.len() {
        if text[j] == '"'
            && text[j + 1..]
                .iter()
                .take(hashes)
                .filter(|&&c| c == '#')
                .count()
                == hashes
        {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(text.len())
}

// One Rust item: (qualname, kind, first line, last line, doc, item text).
pub type Item = (String, String, usize, usize, String, String);

fn bracket_balance(line: &str) -> i64 {
    let count = |c: char| i64::try_from(line.matches(c).count()).unwrap_or(0);
    count('[') - count(']')
}

// The words [`ITEM`] can open with, after its leading whitespace. A line that opens with none of them cannot match it and is not
// asked, since asking the pattern costs about 12,000 instructions a line and most lines between items are blank lines, `use`s and
// comments.
const ITEM_OPENERS: [&str; 13] = [
    "pub", "const", "async", "unsafe", "extern", "fn", "struct", "enum", "trait", "impl", "static",
    "type", "mod",
];

// Whether `line` can match [`ITEM`]: its `\s*` is Unicode's `White_Space`, as `char::is_whitespace` is.
fn may_open_item(line: &str) -> bool {
    let rest = line.trim_start_matches(char::is_whitespace);
    ITEM_OPENERS.iter().any(|w| rest.starts_with(w))
}

// The byte offset of char `at` of `text`, `text.len()` past its end.
fn byte_of(text: &str, at: usize) -> usize {
    text.char_indices().nth(at).map_or(text.len(), |(b, _)| b)
}

// Each item in `text`; an `impl` block gives the items inside it.
pub fn items(text: &str, base_line: usize, prefix: &str, in_impl: bool) -> Vec<Item> {
    let chars: Vec<char> = text.chars().collect();
    let lines = splitlines_keep(text);
    // each line's first char and first byte, so that an item's text is sliced from `text` and not collected a char at a time
    let (mut offsets, mut bytes) = (vec![0usize], vec![0usize]);
    for line in &lines {
        offsets.push(offsets[offsets.len() - 1] + line.chars().count());
        bytes.push(bytes[bytes.len() - 1] + line.len());
    }
    let mut out = Vec::new();
    let mut doc: Vec<String> = Vec::new();
    let mut k = 0;
    while k < lines.len() {
        let stripped = strip(&lines[k]);
        // an item's doc is the comment run directly above it, which a blank line ends
        if let Some(said) = comment_form::text(stripped) {
            doc.push(said.to_owned());
            k += 1;
            continue;
        }
        if stripped.is_empty() {
            doc.clear();
            k += 1;
            continue;
        }
        if stripped.starts_with("#[") || stripped.starts_with("#![") {
            let mut depth = 0;
            while k < lines.len() {
                depth += bracket_balance(&lines[k]);
                k += 1;
                if depth <= 0 {
                    break;
                }
            }
            continue;
        }
        let m = if may_open_item(&lines[k]) {
            #[cfg(test)]
            ITEM_ASKED.with(|n| n.set(n.get() + 1));
            ITEM.captures(&lines[k]).ok().flatten()
        } else {
            None
        };
        let Some(m) = m else {
            doc.clear();
            k += 1;
            continue;
        };
        let start = offsets[k];
        let end = item_end(&chars, start);
        let last = (k..lines.len())
            .find(|&i| offsets[i + 1] >= end)
            .unwrap_or(lines.len() - 1);
        let end_byte = bytes[last] + byte_of(&lines[last], end - offsets[last]);
        let body = &text[bytes[k]..end_byte];
        let (word, name) = (&m[1], m.get(2).map_or("", |g| g.as_str()));
        if word == "impl" {
            let head = body.split('{').next().unwrap_or_default();
            let target = IMPL_FOR
                .captures(head)
                .ok()
                .flatten()
                .or_else(|| IMPL_OF.captures(body).ok().flatten())
                .map(|c| c[1].to_owned());
            // `{` is one byte, so its byte offset stands where its char offset did; the inside ends before the body's last char
            let inner = body.find('{');
            if let (Some(target), Some(inner)) = (target, inner) {
                let head_lines = body[..=inner].matches('\n').count();
                let last_char = body.char_indices().next_back().map_or(0, |(b, _)| b);
                let stop = last_char.max(inner + 1);
                out.extend(items(
                    &body[inner + 1..stop],
                    base_line + k + head_lines,
                    &format!("{prefix}{target}."),
                    true,
                ));
            }
        } else if word != "mod" && !name.is_empty() {
            let kind = match word {
                "fn" if in_impl => "method",
                "fn" => "function",
                "const" | "static" => "constant",
                _ => "class",
            };
            out.push((
                format!("{prefix}{name}"),
                kind.to_owned(),
                base_line + k + 1,
                base_line + last + 1,
                doc.join("\n"),
                body.to_owned(),
            ));
        }
        doc.clear();
        k = last + 1;
    }
    out
}

// Each Rust item of `source` as the claims walk reads it - (qualname, kind, first line, last line, doc, item text), an `impl`
// block's items inside it, a `mod` block and a function's body not entered. `check process-idents` reads the tooling crates with
// it, which the claims walk itself leaves out.
#[must_use]
pub fn rust_items(source: &str) -> Vec<Item> {
    items(source, 0, "", false)
}

// This module's patterns, for a command's start to compile side by side.
pub static WARM: [&LazyLock<Regex>; 5] = [&COMMENT, &LIST_ITEM, &ITEM, &IMPL_FOR, &IMPL_OF];

#[cfg(test)]
thread_local! {
    // The lines [`items`] asked its item pattern of.
    // PROCESS: NONE
    pub static ITEM_ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests;
