//! The units claims sit on (`l7r/diagram/tools/claims.py`'s `Unit`, `doc_units` and `section_blocks`, and `claims_rust.py` whole, ported
//! by feature 449 T82): a Mode A procedure section, and a Rust item read from its doc comments. A `.py` unit, read by the Python's own reader
//! through the runner, left with the engine's Python (feature 449 T158).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::comment_form;
use l7r_shared::py_text::{collapse, strip};
use l7r_shared::sha256;
#[cfg(test)]
use serde_json::Value;

use super::grammar::{claims_of, lstrip, parse_claim, Claim};
use crate::record::repo::Fail;
use crate::record::units::re;

/// `hashlib.sha256(text.encode()).hexdigest()[:16]`.
pub fn sha(text: &str) -> String {
    sha256::hex(text.as_bytes())[..16].to_owned()
}

/// A function, method, class, constant or procedure section, with its claims (own or inherited) and its code's core.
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
    /// A Rust unit's constant reads as its core holds them, fingerprinted; empty where it reads none, and for any other unit (feature 449
    /// T166). A check records it on the row, so a changed value owes the claim though the unit's text is unchanged.
    pub reads: String,
}

/// A unit and its module's errors, as the Python's `all_units` yields them.
pub type Pair = (Unit, Vec<String>);

impl Unit {
    /// Its claims fingerprinted by their own line: a procedure section, and a claimed dictionary (feature 385 T83).
    pub fn line_keyed(&self) -> bool {
        self.kind == "section" || !self.blocks.is_empty()
    }

    /// `path::qualname`.
    pub fn uid(&self) -> String {
        format!("{}::{}", self.path, self.qualname)
    }

    /// The index key of one claim of this unit.
    pub fn key(&self, claim: &Claim) -> String {
        format!("{}::{}#{}", self.path, self.qualname, claim.label)
    }

    /// The code fingerprint of one claim: the core plus the normalized claim line, or a line-keyed claim's own line alone.
    pub fn code(&self, claim: &Claim) -> String {
        self.code_of(&claim.normalized())
    }

    /// The code fingerprint `claim` had before it named its items, its class word kept ([`Claim::unanchored`]): a row recorded then
    /// matches it while naming the items is the claim's one edit (feature 451 T204).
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

/// A unit from its JSON form (`tools/claims.unit_json`'s), with its module's errors, its claim lines parsed: the tests' way to write a
/// unit the walk no longer reads, a deleted `.py` one.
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

/// The Mode A procedure documents (spec FR-003, plan D9): None takes every section; a list takes those top sections and every heading under them.
pub const PROCEDURES: [(&str, Option<&[&str]>); 2] = [
    ("docs/guidance/maps/buildings.md", None),
    (
        "docs/guidance/maps/building-programs.md",
        Some(&[
            "Magistrate's manor (county magistracy)",
            "Country shrine (a village district's shrine)",
        ]),
    ),
];

/// The file `rel` under `root` as the claims tools read it, or None where it is no file: a procedure document read whole from its head
/// and the parts a split left beside it (484 T36: `docs/guidance/maps/buildings.md` and `building-programs.md` split within the
/// 20,000-byte bar, every key, line number and fingerprint as before), any other file as it stands.
///
/// # Errors
///
/// Where a file cannot be read: the error says which and why.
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

/// A procedure document whole at the commit `sha` (484 T36), its head and parts each read by `git show`; empty where it is not there.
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

/// The sections of one procedure document as units: every `##`-`####` heading, or only those under `tops`.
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

/// A procedure section's blocks, each with its whitespace folded and its comments out (feature 375, FR-002).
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
/// This module's patterns, for the command's start to compile side by side ([`super::warm`], feature 449 T167).
pub(super) static WARM: [&LazyLock<Regex>; 7] = [
    &MARKER, &COMMENT, &HEADING, &LIST_ITEM, &ITEM, &IMPL_FOR, &IMPL_OF,
];

/// `str.splitlines(keepends=True)`.
pub fn splitlines_keep(text: &str) -> Vec<String> {
    // sliced at each line end, not built a char at a time: the char pushes were about 9% of the claims walk (462 T560)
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

/// `str.splitlines()`.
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

/// Past the item that opens at char `start`: its matching `}`, or the `;` ending a body-less item - strings, chars and comments skipped.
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
        // A raw literal (`r"..."`, `r#"..."#`, `br#"..."#`) ends at a quote followed by its own hashes, and a backslash inside
        // escapes nothing: read as a plain string, its first inner quote closed it and the unit ran on past the next items,
        // which then had no key (feature 449 T172, found by T170's claims round).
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

/// Past the raw string literal opening at char `at` (`r`, or `br`, then hashes and a quote), or None where none opens there - an
/// `r` ending an identifier (`for"` cannot occur, but `bar#` style tokens must not read as one) opens nothing.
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

/// One Rust item: (qualname, kind, first line, last line, doc, item text).
pub type Item = (String, String, usize, usize, String, String);

fn bracket_balance(line: &str) -> i64 {
    let count = |c: char| i64::try_from(line.matches(c).count()).unwrap_or(0);
    count('[') - count(']')
}

/// The words [`ITEM`] can open with, after its leading whitespace: a line opening with none of them cannot match it, so it is never
/// asked - the pattern was asked of every line between items, blank lines, `use`s and comments, about 12k instructions each (462 T605).
const ITEM_OPENERS: [&str; 13] = [
    "pub", "const", "async", "unsafe", "extern", "fn", "struct", "enum", "trait", "impl", "static",
    "type", "mod",
];

/// Whether `line` can match [`ITEM`]: its `\s*` is Unicode's `White_Space`, as `char::is_whitespace` is.
fn may_open_item(line: &str) -> bool {
    let rest = line.trim_start_matches(char::is_whitespace);
    ITEM_OPENERS.iter().any(|w| rest.starts_with(w))
}

/// The byte offset of char `at` of `text`, `text.len()` past its end.
fn byte_of(text: &str, at: usize) -> usize {
    text.char_indices().nth(at).map_or(text.len(), |(b, _)| b)
}

/// Each item in `text`, an `impl` block's methods inside it (`claims_rust._items`).
pub fn items(text: &str, base_line: usize, prefix: &str, in_impl: bool) -> Vec<Item> {
    let chars: Vec<char> = text.chars().collect();
    let lines = splitlines_keep(text);
    // each line's first char and first byte, so an item's text is sliced from `text`, not collected a char at a time (462 T605)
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
        // an item's doc is the comment run directly above it in any form (477 T576), which a blank line or an old-form module
        // line (`//!`) ends
        if let Some(said) = comment_form::text(stripped).filter(|_| !stripped.starts_with("//!")) {
            doc.push(said.to_owned());
            k += 1;
            continue;
        }
        if stripped.is_empty() || stripped.starts_with("//!") {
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

/// A Rust item's core: its comment-free tokens, hashed (the counter-only clear rebuilds a base version's by it, feature 449 T165).
pub fn rust_core(body: &str) -> String {
    sha(&String::from_utf8_lossy(&tokens(body)))
}

/// A Rust text's tokens (`codeid::rust_tokens`): the claims walk's one door to the tokenizer, so a test counts each body's (462 T560).
pub fn tokens(body: &str) -> Vec<u8> {
    #[cfg(test)]
    TOKENIZED.with(|n| n.set(n.get() + 1));
    crate::codeid::rust_tokens(body.as_bytes())
}

/// A walked `.rs` file's text: the walk's one door to its sources, so a test counts each file's reads (462 T560).
pub(super) fn source_text(path: &Path) -> std::io::Result<String> {
    #[cfg(test)]
    SOURCE_READS.with(|n| n.set(n.get() + 1));
    std::fs::read_to_string(path)
}

#[cfg(test)]
thread_local! {
    /// The tokenizations and source reads of this thread, for the counted tests (462 T560).
    pub static TOKENIZED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static SOURCE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The lines [`items`] asked its item pattern of (462 T605).
    pub static ITEM_ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// (the file's errors, its units) for one `.rs` source text: each item's own claims, else its module header's (`comment_form::module_header`), inherited. Each core
// is the item's tokens alone; [`all_rust_units`] adds the constants it reads (feature 449 T166), and is the one reader outside the tests.
#[cfg(test)]
pub fn rust_units(source: &str, path: &str) -> (Vec<String>, Vec<Unit>) {
    let (errors, units) = rust_units_with_bodies(source, path, items(source, 0, "", false));
    (errors, units.into_iter().map(|(u, _, _)| u).collect())
}

/// A unit with its item's text and that text's tokens (`codeid::rust_tokens`), which its core is the fingerprint of.
type Bodied = (Unit, String, Vec<u8>);

/// [`rust_units`] of the items `found` in `source`, each unit [`Bodied`].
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

/// Every file under `dir` whose name ends `suffix`, in the order Python's `sorted(dir.rglob(...))` gives (component by component); symlinked directories not followed.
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

/// A path relative to `root`, with `/`.
pub fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Whether the claims walk reads a `.rs` file at `inner`, its path under `rust/`: every crate there but `target/`, the parked stages and
/// the tooling crates - the guard, the gate, the browser program (feature 449 T146) and the embedder (T138), which hold no research
/// claims. A crate NEW under `rust/` is walked with no list to join, so the engine's slices (S7-S12) port into crates beside
/// `rust/phases` and their claims are tracked from their first commit (feature 449 T165) - and every unit of it owes a claim from that
/// commit: its own `Research:` line, or a module-level one its units inherit (`- NONE` where the file decides nothing physical), which
/// `make static`'s form check names (`claims coverage --rust`, feature 449 T169). The stale-figure check asks this same test.
#[must_use]
pub fn walked(inner: &str) -> bool {
    let parts: Vec<&str> = inner.split('/').collect();
    !(parts.contains(&"target")
        || ["parked", "guard", "gate", "browser", "embed"].contains(&parts[0]))
}

/// Every unit of every `.rs` under `rust/` the walk reads ([`walked`]), with its file's errors. With `reads`, each core holds the value of
/// every crate constant the unit reads ([`super::reads`], feature 449 T166); without, the fingerprint before T166, which only
/// `claims refingerprint` asks for, to carry the rows still at it.
pub fn all_rust_units(root: &Path, repo_prefix: &str, reads: bool) -> Result<Vec<Pair>, Fail> {
    let base = root.join("rust");
    // each file read and parsed once, for its units and its crate's table both (462 T560)
    let mut files = Vec::new();
    for p in rglob(&base, ".rs") {
        if !walked(&rel(&p, &base)) {
            continue;
        }
        let raw = source_text(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let text = crate::record::repo::universal(&raw);
        files.push(Parsed {
            path: rel(&p, root),
            as_read: text == raw,
            items: items(&text, 0, "", false),
            text,
        });
    }
    let mut tables = super::context::Tables::default();
    if reads {
        tables.seed(&files);
    }
    let mut out = Vec::new();
    for f in files {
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
    Ok(out)
}

/// A walked `.rs` file as the walk read it: its path from the root, its text with its newlines made universal, whether that is
/// the text as it stands (no `\r`), and its items.
pub(super) struct Parsed {
    pub path: String,
    pub text: String,
    pub as_read: bool,
    pub items: Vec<Item>,
}

/// `lstrip` re-exported for the readers of a unit's source lines.
pub fn lstripped(text: &str) -> &str {
    lstrip(text)
}

#[cfg(test)]
mod tests;
