// The units that claims sit on, and how each is read: a section of a building-map procedure document, and an item of a Rust file
// with the comment above it.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_comments::comment_form;
use karo_text::py_text::{collapse, strip};
#[cfg(test)]
use serde_json::Value;

pub use karo_gate_process_claims::items::{items, section_blocks, sha, splitlines, Item, COMMENT};

use super::grammar::{claims_of, lstrip, parse_claim, Claim};
use crate::record::re;
use crate::record::repo::Fail;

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
pub const PROCEDURES: &[(&str, Option<&[&str]>)] = &[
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
    karo_gate_core::split_doc::whole(head, rel, |p| read_universal(&root.join(p))).map(Some)
}

// A procedure document whole at the commit `sha`, its head and parts each read by `git show`; empty where it is not there.
#[must_use]
pub fn procedure_at(root: &Path, sha: &str, rel: &str) -> String {
    let show = |p: &str| crate::record::repo::git(root, &["show", &format!("{sha}:{p}")]);
    karo_gate_core::split_doc::whole(show(rel), rel, |p| {
        Ok::<_, std::convert::Infallible>(Some(show(p)).filter(|t| !t.is_empty()))
    })
    .unwrap_or_else(|never| match never {})
}

static MARKER: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--\s*Research:\s*(.*?)\s*-->"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"\A(#{1,6})\s+(.*?)\s*\z"));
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

// This module's patterns, which a command compiles side by side as it starts ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 2] = [&MARKER, &HEADING];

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
// and the tooling crates (the guard, the gate, the programs of `rust/maps/`, the browser program and the embedder), which hold no research claims.
//
// A new crate is walked with no list to join, so that its claims are tracked from its first commit. From then on every unit of it
// owes a claim: its own `Research:` line, or a module-level one that its units inherit (`- NONE` where the file decides nothing
// physical). `make static` names a unit that has none (`claims coverage --rust`). The stale-figure check asks this same test.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
#[must_use]
pub fn walked(inner: &str) -> bool {
    let parts: Vec<&str> = inner.split('/').collect();
    !(parts.contains(&"target")
        || ["parked", "guard", "gate", "maps", "browser", "embed"].contains(&parts[0]))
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
