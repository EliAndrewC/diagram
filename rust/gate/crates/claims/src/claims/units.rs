// The units that claims sit on, and how each is read: a section of a building-map procedure document, and an item of a Rust file
// with the comment above it.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::sha256;
use l7r_gate_comments::comment_form;
use l7r_text::py_text::{collapse, strip};
#[cfg(test)]
use serde_json::Value;

use super::grammar::{claims_of, lstrip, parse_claim, Claim};
use crate::record::repo::Fail;
use crate::record::units::re;

// The form of every fingerprint here: the first 16 hex digits of the text's SHA-256.
pub fn sha(text: &str) -> String {
    sha256::hex(text.as_bytes())[..16].to_owned()
}

// What a claim sits on, a Rust item or a procedure section, with its claims (its own, or its module's inherited) and the
// fingerprint of its code or text (`core`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub path: String,
    pub qualname: String,
    pub kind: String,
    pub lineno: usize,
    pub end_lineno: usize,
    pub claims: Vec<Claim>,
    pub inherited: bool,
    pub core: String,
    pub errors: Vec<String>,
    pub names: Vec<String>,
    pub blocks: Vec<String>,
    // The constant values a Rust unit's core holds, fingerprinted; empty where it reads none, and for any other unit. A check
    // records it on the claim's row, so that a changed value owes the claim though the unit's text is unchanged.
    pub reads: String,
}

// A unit, and the errors in its file's module claims.
pub type Pair = (Unit, Vec<String>);

impl Unit {
    // Whether each claim here is fingerprinted by its own line alone and not with the text around it, as a procedure section's is.
    pub fn line_keyed(&self) -> bool {
        self.kind == "section" || !self.blocks.is_empty()
    }

    // `path::qualname`.
    pub fn uid(&self) -> String {
        format!("{}::{}", self.path, self.qualname)
    }

    // The index key of one claim of this unit.
    pub fn key(&self, claim: &Claim) -> String {
        format!("{}::{}#{}", self.path, self.qualname, claim.label)
    }

    // The code fingerprint of one claim: the core plus the normalized claim line, or a line-keyed claim's own line alone.
    pub fn code(&self, claim: &Claim) -> String {
        self.code_of(&claim.normalized())
    }

    // The code fingerprint `claim` had before it named its items, its class word kept ([`Claim::unanchored`]). A row recorded in
    // that form still matches, so that naming a claim's items, and nothing else, owes it no new check.
    pub fn code_unanchored(&self, claim: &Claim) -> String {
        self.code_of(&claim.unanchored())
    }

    fn code_of(&self, claim: &str) -> String {
        if self.line_keyed() {
            return sha(&format!("section-claim\x1f{claim}"));
        }
        sha(&format!("{}\x1f{claim}", self.core))
    }
}

#[cfg(test)]
fn strings(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|s| s.as_str().unwrap_or_default().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
fn number(v: &Value, key: &str) -> usize {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or_default()
}

// A unit from its JSON form, with its module's errors: the tests' way to write a unit the walk no longer reads, such as one of a
// deleted `.py` file.
#[cfg(test)]
pub fn from_json(v: &Value) -> Pair {
    let claims = strings(v, "claims")
        .iter()
        .filter_map(|l| parse_claim(l).ok())
        .collect();
    (
        Unit {
            path: text(v, "path"),
            qualname: text(v, "qualname"),
            kind: text(v, "kind"),
            lineno: number(v, "lineno"),
            end_lineno: number(v, "end_lineno"),
            claims,
            inherited: v.get("inherited").and_then(Value::as_bool).unwrap_or(false),
            core: text(v, "core"),
            errors: strings(v, "errors"),
            names: strings(v, "names"),
            blocks: strings(v, "blocks"),
            reads: String::new(),
        },
        strings(v, "module_errors"),
    )
}

// The building-map procedure documents. None takes every section; a list takes the sections it names and every heading under them.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
pub const PROCEDURES: [(&str, Option<&[&str]>); 3] = [
    ("map-data/buildings/drawing.md", None),
    (
        "map-data/buildings/programs/magistracies.md",
        Some(&["Magistrate's manor (county magistracy)"]),
    ),
    (
        "map-data/buildings/programs/country-shrines.md",
        Some(&["Country shrine (a village district's shrine)"]),
    ),
];

// The file `rel` under `root` as the claims tools read it, or None where it is no file. A procedure document that is split into
// parts is read whole, its head and then the parts beside it, so that a split made for its size changes no key, line number or
// fingerprint. Any other file is read as it stands.
//
// # Errors
//
// Where a file cannot be read: the error says which and why.
pub fn procedure_text(root: &Path, rel: &str) -> Result<Option<String>, Fail> {
    use crate::record::repo::read_universal;
    let Some(head) = read_universal(&root.join(rel))? else {
        return Ok(None);
    };
    if !PROCEDURES.iter().any(|(doc, _)| *doc == rel) {
        return Ok(Some(head));
    }
    l7r_gate_core::split_doc::whole(head, rel, |p| read_universal(&root.join(p))).map(Some)
}

// A procedure document whole at the commit `sha`, its head and parts each read by `git show`; empty where it is not there.
#[must_use]
pub fn procedure_at(root: &Path, sha: &str, rel: &str) -> String {
    let show = |p: &str| crate::record::repo::git(root, &["show", &format!("{sha}:{p}")]);
    l7r_gate_core::split_doc::whole(show(rel), rel, |p| {
        Ok::<_, std::convert::Infallible>(Some(show(p)).filter(|t| !t.is_empty()))
    })
    .unwrap_or_else(|never| match never {})
}

static MARKER: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--\s*Research:\s*(.*?)\s*-->"));
pub static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?-->"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"\A(#{1,6})\s+(.*?)\s*\z"));
static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"\A\s{0,3}(?:[-*+]|\d+[.)])\s"));

fn heading(line: &str) -> Option<(usize, String)> {
    let c = HEADING.captures(line).ok().flatten()?;
    Some((c[1].len(), c[2].to_owned()))
}

// The sections of one procedure document as units: every `##`-`####` heading, or only those under `tops`.
pub fn doc_units(text: &str, path: &str, tops: Option<&[&str]>) -> Vec<Unit> {
    let lines: Vec<&str> = text.split('\n').collect();
    let heads: Vec<(usize, usize, String)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| heading(l).map(|(level, title)| (i, level, title)))
        .collect();
    let mut units = Vec::new();
    let mut taking: Option<usize> = None;
    for (j, (i, level, title)) in heads.iter().enumerate() {
        if let Some(tops) = tops {
            if tops.contains(&title.as_str()) {
                taking = Some(*level);
            } else if taking.is_some_and(|t| *level <= t) {
                taking = None;
            }
            if taking.is_none() {
                continue;
            }
        } else if *level < 2 || *level > 4 {
            continue;
        }
        let end = heads.get(j + 1).map_or(lines.len(), |h| h.0);
        let body = lines[i + 1..end].join("\n");
        let (mut claims, mut errors) = (Vec::new(), Vec::new());
        for c in MARKER.captures_iter(&body).map_while(Result::ok) {
            match parse_claim(&c[1]) {
                Ok(claim) => claims.push(claim),
                Err(e) => errors.push(e),
            }
        }
        let core = sha(&collapse(&COMMENT.replace_all(&body, " ")));
        units.push(Unit {
            path: path.to_owned(),
            qualname: title.clone(),
            kind: "section".to_owned(),
            lineno: i + 1,
            end_lineno: end,
            claims,
            inherited: false,
            core,
            errors,
            names: Vec::new(),
            blocks: section_blocks(&body),
            reads: String::new(),
        });
    }
    units
}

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
// This module's patterns, which a command compiles side by side as it starts ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 7] = [
    &MARKER, &COMMENT, &HEADING, &LIST_ITEM, &ITEM, &IMPL_FOR, &IMPL_OF,
];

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

// A Rust item's core: its tokens, which hold no comment, hashed.
// PROCESS: RESEARCH_CLAIMS_CHECKED.verdict_fingerprinted
pub fn rust_core(body: &str) -> String {
    sha(&String::from_utf8_lossy(&tokens(body)))
}

// A Rust text's tokens. The claims walk reaches the tokenizer through here alone, so that a test can count each body's
// tokenizations.
pub fn tokens(body: &str) -> Vec<u8> {
    #[cfg(test)]
    TOKENIZED.with(|n| n.set(n.get() + 1));
    crate::codeid::rust_tokens(body.as_bytes())
}

// A walked `.rs` file's text. The walk reads its sources through here alone, so that a test can count each file's reads.
pub(super) fn source_text(path: &Path) -> std::io::Result<String> {
    #[cfg(test)]
    SOURCE_READS.with(|n| n.set(n.get() + 1));
    std::fs::read_to_string(path)
}

#[cfg(test)]
thread_local! {
    // The tokenizations and source reads of this thread, for the tests that count them.
    pub static TOKENIZED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static SOURCE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    // The lines [`items`] asked its item pattern of.
    pub static ITEM_ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// (the file's errors, its units) for one `.rs` source text. An item that states no claim of its own inherits its module header's
// (`comment_form::module_header`). Each core is the item's tokens alone; [`all_rust_units`], which everything outside the tests
// reads, adds the constants the item reads.
#[cfg(test)]
pub fn rust_units(source: &str, path: &str) -> (Vec<String>, Vec<Unit>) {
    let (errors, units) = rust_units_with_bodies(source, path, items(source, 0, "", false));
    (errors, units.into_iter().map(|(u, _, _)| u).collect())
}

// A unit with its item's text and that text's tokens (`codeid::rust_tokens`), which its core is the fingerprint of.
type Bodied = (Unit, String, Vec<u8>);

// [`rust_units`] of the items `found` in `source`, each unit [`Bodied`].
fn rust_units_with_bodies(
    source: &str,
    path: &str,
    found: Vec<Item>,
) -> (Vec<String>, Vec<Bodied>) {
    let module_doc = comment_form::module_header(source);
    let (mod_claims, mod_errors) = claims_of(Some(&module_doc));
    let mut units = Vec::new();
    for (qual, kind, first, last, doc, body) in found {
        let (claims, errors) = claims_of(Some(&doc));
        let raw = tokens(&body);
        let inherited = claims.is_empty() && errors.is_empty();
        let unit = Unit {
            path: path.to_owned(),
            qualname: qual,
            kind,
            lineno: first,
            end_lineno: last,
            claims: if claims.is_empty() && inherited {
                mod_claims.clone()
            } else {
                claims
            },
            inherited,
            core: sha(&String::from_utf8_lossy(&raw)),
            errors,
            names: Vec::new(),
            blocks: Vec::new(),
            reads: String::new(),
        };
        units.push((unit, body, raw));
    }
    (mod_errors, units)
}

// Every file under `dir` whose name ends in `suffix`, sorted by path component, so that `a/b.rs` comes before `a-x/c.rs`. A
// symlinked directory is not followed.
pub fn rglob(dir: &Path, suffix: &str) -> Vec<std::path::PathBuf> {
    fn walk(dir: &Path, suffix: &str, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                walk(&p, suffix, out);
            }
            if e.file_name().to_string_lossy().ends_with(suffix) && !t.is_dir() {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, suffix, &mut out);
    out.sort_by(|a, b| a.components().cmp(b.components()));
    out
}

// A path relative to `root`, with `/`.
pub fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

// Whether the claims walk reads a `.rs` file at `inner`, its path under `rust/`: every crate there but `target/`, the parked stages
// and the tooling crates (the guard, the gate, the browser program and the embedder), which hold no research claims.
//
// A new crate is walked with no list to join, so that its claims are tracked from its first commit. From then on every unit of it
// owes a claim: its own `Research:` line, or a module-level one that its units inherit (`- NONE` where the file decides nothing
// physical). `make static` names a unit that has none (`claims coverage --rust`). The stale-figure check asks this same test.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
#[must_use]
pub fn walked(inner: &str) -> bool {
    let parts: Vec<&str> = inner.split('/').collect();
    !(parts.contains(&"target")
        || ["parked", "guard", "gate", "browser", "embed"].contains(&parts[0]))
}

// Every unit of every `.rs` file under `rust/` that the walk reads ([`walked`]), with its file's errors. With `reads`, each core
// also holds the value of every crate constant the unit reads ([`super::reads`]). Without it, a core is of the tokens alone: enough
// for a caller that reads only the claims, and the older form that `claims refingerprint` needs, to carry over the rows still in
// it.
pub fn all_rust_units(root: &Path, repo_prefix: &str, reads: bool) -> Result<Vec<Pair>, Fail> {
    // each file read and parsed once, for its units and its crate's table both
    let files = sources(root, &|_| true)?
        .into_iter()
        .map(Source::parsed)
        .collect();
    Ok(units_of(root, repo_prefix, files, reads, &|_| true))
}

// A walked `.rs` file as read: its path from the root, its text with its newlines made universal, and whether that is the text as it
// stands (no `\r`).
pub(super) struct Source {
    pub path: String,
    pub text: String,
    pub as_read: bool,
}

impl Source {
    pub(super) fn parsed(self) -> Parsed {
        Parsed {
            items: items(&self.text, 0, "", false),
            path: self.path,
            text: self.text,
            as_read: self.as_read,
        }
    }
}

// The files the walk reads in each crate `of` answers for, asked by its path (`rust/<crate>`), in the walk's order. A directory the
// walk leaves out whole is not opened: the tooling crates and their build outputs hold most of the files under `rust/`.
pub(super) fn sources(root: &Path, of: &dyn Fn(&str) -> bool) -> Result<Vec<Source>, Fail> {
    let base = root.join("rust");
    let mut crates: Vec<std::path::PathBuf> = std::fs::read_dir(&base)
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    crates.retain(|p| walked(&rel(p, &base)) && of(&rel(p, root)));
    crates.sort();
    let mut out = Vec::new();
    for krate in crates {
        for p in walked_in(&krate, &base) {
            let raw = source_text(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let text = crate::record::repo::universal(&raw);
            out.push(Source {
                path: rel(&p, root),
                as_read: text == raw,
                text,
            });
        }
    }
    Ok(out)
}

// The walked `.rs` files of `entry`, a crate's directory or a file directly under `base` (`rust/`). A symlinked directory is not
// followed, as [`rglob`] follows none.
fn walked_in(entry: &Path, base: &Path) -> Vec<std::path::PathBuf> {
    let kind = entry.symlink_metadata().map(|m| m.file_type());
    let mut found = if kind.is_ok_and(|t| t.is_dir()) {
        rglob(entry, ".rs")
    } else if rel(entry, base).ends_with(".rs") {
        vec![entry.to_path_buf()]
    } else {
        Vec::new()
    };
    found.retain(|p| walked(&rel(p, base)));
    found
}

// The units, each with its file's errors, of the `files` that `wanted` answers for; the others are read only for the constants they
// define. `reads` as [`all_rust_units`] takes it.
pub(super) fn units_of(
    root: &Path,
    repo_prefix: &str,
    files: Vec<Parsed>,
    reads: bool,
    wanted: &dyn Fn(&str) -> bool,
) -> Vec<Pair> {
    let mut tables = super::context::Tables::default();
    if reads {
        tables.seed(&files);
    }
    let mut out = Vec::new();
    for f in files.into_iter().filter(|f| wanted(&f.path)) {
        let (errors, units) =
            rust_units_with_bodies(&f.text, &format!("{repo_prefix}{}", f.path), f.items);
        for (mut u, _, raw) in units {
            if reads {
                let vals =
                    super::reads::values_of_tokens(&mut tables, root, &f.path, &u.qualname, &raw);
                // a unit reading no constant keeps the core of its tokens alone
                if !vals.is_empty() {
                    u.core = super::reads::core_of_tokens(&raw, &vals);
                    u.reads = sha(&vals);
                }
            }
            out.push((u, errors.clone()));
        }
    }
    out
}

// A walked `.rs` file as the walk read it: its path from the root, its text with its newlines made universal, whether that is
// the text as it stands (no `\r`), and its items.
pub(super) struct Parsed {
    pub path: String,
    pub text: String,
    pub as_read: bool,
    pub items: Vec<Item>,
}

// `lstrip` re-exported for the readers of a unit's source lines.
pub fn lstripped(text: &str) -> &str {
    lstrip(text)
}

#[cfg(test)]
mod tests;
