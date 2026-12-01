//! What a Rust unit's code turns on, carried into its claims bundle as context: `scripts/record/claims_context.py`'s rules (feature 385
//! T25, plan D47) on a Rust item (feature 449 T165). Before T165 a `.rs` unit's bundle carried only the constants of its own file it
//! named (feature 444 T16), where a `.py` unit's carries the functions of its module it calls, the constants it reads wherever they are
//! defined, what a distance claim turns on two calls down, and what a CANNOT-TELL's note names - so a Rust unit judged CANNOT-TELL for
//! want of a callee had no bundle that would show it.
//!
//! THE RULES, the Python's: a FIRST bundle (`callees`) carries the unit's own file's functions it calls, at most [`CALLEES_MAX`], then
//! every constant it reads; a claim whose label names a distance (`direct`) carries every function it calls and theirs, two calls down,
//! with every constant any of them reads, uncapped; a re-bundle of a CANNOT-TELL (`chase`) carries each name its note puts in
//! backticks and, breadth first, what each calls or reads, within [`CHASE_CHARS`].
//!
//! THE NAMES, read from the item's tokens: a call by a bare name (`drawn(`), by a path (`crate::course::drawn(`, `Brook::new(`,
//! `Self::lay(`), and a constant read (an all-capitals name). A name resolves in the unit's own file first; else a path, or a bare name a
//! `use` of the file brings in (a glob `use super::*;` too), resolves to the one item of its crate (`rust/<crate>/`, test files left
//! out) that defines it - the path's or the `use`'s module choosing among several, a type naming its method (`Brook.new`). A method
//! whose receiver's type the tokens tell is followed as that type's (feature 449 T184, past the Python's bare-name rule): `self.lay(` its
//! own type's, and `Brook::new(..).lay(` the type's whose path call made the value - so `caption_clears_ways`' bundle carries the
//! index's `cost` and `score`. A bare name the file neither defines nor imports (a closure's, a local's), a name no item of the crate
//! defines (the standard library's, another crate's) and a method called on any other value (`x.lay(`, whose type the tokens cannot
//! tell) are not followed.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::units::{items, rel, rglob, walked, Unit};
use crate::record::units::re;

/// The most of a unit's own file's functions a first bundle carries (`claims.CALLEES_MAX`).
pub const CALLEES_MAX: usize = 6;
/// The most characters a CANNOT-TELL's chase adds to a bundle (`claims_context.CHASE_CHARS`, D47b).
pub const CHASE_CHARS: usize = 30_000;
/// The calls a distance claim's context follows down (`claims_context.direct`'s `depth`).
const DEPTH: usize = 2;

/// One file of a crate: its path, the bodies of its `use` statements, and its items' (qualname, kind, source).
struct File {
    path: String,
    uses: Vec<String>,
    items: Vec<(String, String, String)>,
}

/// One crate's files, in walk order, and the files defining each qualname, so a name resolves by a lookup and not a scan of every
/// item of the crate (462 T619: [`Tables::resolve`] scanned them for each name a body reads, 101M of `claims triage-owed`'s 2,208M
/// instructions, callgrind 2026-11-29).
#[derive(Default)]
struct Table {
    files: Vec<File>,
    /// A file's path -> its place in `files`, the first where two share one.
    at: HashMap<String, usize>,
    /// A qualname -> the files (their places, ascending, once each) with an item of that name a call resolves to: neither a constant
    /// nor a class.
    calls: HashMap<String, Vec<usize>>,
    /// A qualname -> the files with a constant of that name.
    consts: HashMap<String, Vec<usize>>,
}

impl Table {
    fn new(files: Vec<File>) -> Self {
        let mut t = Self::default();
        for (i, f) in files.iter().enumerate() {
            t.at.entry(f.path.clone()).or_insert(i);
            for (q, kind, _) in &f.items {
                let by = match kind.as_str() {
                    "constant" => &mut t.consts,
                    "class" => continue,
                    _ => &mut t.calls,
                };
                let list = by.entry(q.clone()).or_default();
                if list.last() != Some(&i) {
                    list.push(i);
                }
            }
        }
        t.files = files;
        t
    }

    /// The files defining `want` as [`Tables::resolve`] asks: a function or a method where `called`, else a constant.
    fn defining(&self, want: &str, called: bool) -> &[usize] {
        let by = if called { &self.calls } else { &self.consts };
        by.get(want).map_or(&[], Vec::as_slice)
    }
}

/// The items of each crate a bundle has read, built once a bundle.
/// Each crate's table, built once, and each constant's `<name>=<value fingerprint>` once worked out (462 T560).
#[derive(Default)]
pub struct Tables {
    crates: HashMap<String, Table>,
    values: HashMap<String, String>,
}

/// What a bundle's units carry as context so far, and the crates' items it has read.
pub struct Gather {
    pub refs: Vec<String>,
    pub tables: Tables,
}

static USE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]*);"));
/// This module's patterns, for the command's start to compile side by side ([`super::warm`], feature 449 T167).
pub(super) static WARM: [&LazyLock<Regex>; 1] = [&USE];

/// `rust/<crate>` of a repository path under `rust/`: the path to its second `/`, or the whole path where it has none.
fn crate_key(path: &str) -> &str {
    path.match_indices('/')
        .nth(1)
        .map_or(path, |(i, _)| &path[..i])
}

/// [`crate_key`], owned.
fn crate_of(path: &str) -> String {
    crate_key(path).to_owned()
}

/// Python's `str.isupper()`: a cased character, and every cased one upper case.
fn caps(name: &str) -> bool {
    name.chars().any(char::is_uppercase) && !name.chars().any(char::is_lowercase)
}

fn ident(tok: &str) -> bool {
    tok.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

/// A test file (`tests.rs`, or under `tests/`): what its items define is no engine code's context.
fn test_file(path: &str) -> bool {
    path.ends_with("/tests.rs") || path.contains("/tests/")
}

/// The module a `use` of `file` names `name` from - by name, or by a glob (`use super::*;`) - empty where it names none; None where no
/// `use` names it.
fn imported(file: &File, name: &str) -> Option<String> {
    file.uses.iter().find_map(|u| {
        if !(u.trim_end().ends_with('*') || names_word(u, name)) {
            return None;
        }
        // the segment before the `::` that leads to the name (or to the glob): `crate::course::drawn` -> `course`
        let before = u.split(name).next().unwrap_or(u);
        Some(
            before
                .rsplit_once("::")
                .map_or_else(String::new, |(left, _)| {
                    let last = left.rsplit("::").next().unwrap_or(left);
                    last.trim_matches(|c: char| !c.is_alphanumeric() && c != '_')
                        .to_owned()
                }),
        )
    })
}

/// Whether `text` holds `name` as a whole word, as `\b{name}\b` matches it: scanned where both are ASCII and the name a word, else
/// by the pattern. A pattern was compiled a call, about 6% of the claims walk (462 T560, callgrind over `claims triage-owed`).
fn names_word(text: &str, name: &str) -> bool {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    if !(text.is_ascii() && !name.is_empty() && name.bytes().all(word)) {
        return re(&format!(r"\b{name}\b")).is_match(text).unwrap_or(false);
    }
    let bytes = text.as_bytes();
    text.match_indices(name).any(|(i, _)| {
        let end = i + name.len();
        (i == 0 || !word(bytes[i - 1])) && bytes.get(end).is_none_or(|c| !word(*c))
    })
}

impl Tables {
    /// Each walked crate's table from the walk's own reading of its files (462 T560: [`Tables::of`] read and parsed each again), in
    /// the walk's order, which is the crate's own; a crate with a file whose newlines the walk normalized is left to [`Tables::of`],
    /// which parses the text as it stands.
    pub(super) fn seed(&mut self, files: &[super::units::Parsed]) {
        let mut built: HashMap<String, (Vec<File>, bool)> = HashMap::new();
        for f in files {
            let entry = built
                .entry(crate_of(&f.path))
                .or_insert_with(|| (Vec::new(), true));
            entry.1 &= f.as_read;
            if test_file(&f.path) {
                continue;
            }
            entry.0.push(File {
                path: f.path.clone(),
                uses: USE
                    .captures_iter(&f.text)
                    .map_while(Result::ok)
                    .map(|c| c[1].to_owned())
                    .collect(),
                items: f
                    .items
                    .iter()
                    .map(|(q, kind, _, _, _, body)| (q.clone(), kind.clone(), body.clone()))
                    .collect(),
            });
        }
        for (krate, (table, whole)) in built {
            if whole {
                self.crates
                    .entry(krate)
                    .or_insert_with(|| Table::new(table));
            }
        }
    }

    /// `<name>=<value fingerprint>` of the constant `reference` names, worked out once a walk (462 T560).
    pub(super) fn value(&mut self, root: &Path, reference: &str) -> String {
        if let Some(v) = self.values.get(reference) {
            return v.clone();
        }
        // every reference resolved from a crate's items has its source there
        let src = self.source(root, reference).unwrap_or_default();
        let name = reference.split_once("::").map_or(reference, |p| p.1);
        let v = format!("{name}={}", super::reads::value_of(&src));
        self.values.insert(reference.to_owned(), v.clone());
        v
    }

    /// The files of `path`'s crate, its test files left out (a file that does not read, empty).
    fn of(&mut self, root: &Path, path: &str) -> &Table {
        // looked up before the key is made: a resolve asks it a name, about 9,600 times a walk, 12M of `claims triage-owed`'s
        // instructions in a `String` key each (472 T09, callgrind 2026-12-01)
        let krate = crate_key(path);
        if self.crates.contains_key(krate) {
            return &self.crates[krate];
        }
        let krate = krate.to_owned();
        self.crates.entry(krate.clone()).or_insert_with(|| {
            let base = root.join("rust");
            let files = rglob(&root.join(&krate), ".rs")
                .into_iter()
                .filter(|p| walked(&rel(p, &base)) && !test_file(&rel(p, root)))
                .map(|p| {
                    let text = super::units::source_text(&p).unwrap_or_default();
                    File {
                        path: rel(&p, root),
                        uses: USE
                            .captures_iter(&text)
                            .map_while(Result::ok)
                            .map(|c| c[1].to_owned())
                            .collect(),
                        items: items(&text, 0, "", false)
                            .into_iter()
                            .map(|(q, kind, _, _, _, body)| (q, kind, body))
                            .collect(),
                    }
                })
                .collect();
            Table::new(files)
        })
    }

    /// `path::qualname` of what `name` names from `path` (a function when `called`, else a constant), or None. The unit's own file
    /// first; else, for a path (`course::drawn`, `Brook::new`) or a name a `use` of the file brings in, the one item of its crate that
    /// defines it - a module (the path's, or the `use`'s) choosing among several, a type naming its method. A bare name the file
    /// neither defines nor imports - a closure's, a local's - is no item's.
    fn resolve(
        &mut self,
        root: &Path,
        path: &str,
        name: &str,
        called: bool,
        qual: Option<&str>,
    ) -> Option<String> {
        let typed = qual.filter(|q| q.starts_with(char::is_uppercase));
        let want: std::borrow::Cow<'_, str> = typed.map_or(std::borrow::Cow::Borrowed(name), |t| {
            format!("{t}.{name}").into()
        });
        let table = self.of(root, path);
        let defining = table.defining(&want, called);
        let own = table.at.get(path).copied();
        if own.is_some_and(|i| defining.contains(&i)) {
            return Some(format!("{path}::{want}"));
        }
        let module = match qual {
            Some(q) => (typed.is_none()).then(|| q.to_owned()),
            None => Some(own.and_then(|i| imported(&table.files[i], name))?),
        };
        let mut hits: Vec<&String> = defining.iter().map(|&i| &table.files[i].path).collect();
        if let Some(module) = module
            .filter(|m| hits.len() > 1 && !["", "crate", "super", "self"].contains(&m.as_str()))
        {
            hits.retain(|p| {
                p.split('/')
                    .any(|part| part == module || part.strip_suffix(".rs") == Some(module.as_str()))
            });
        }
        (hits.len() == 1).then(|| format!("{}::{want}", hits[0]))
    }

    /// `path::qualname` of each function or constant `source` (an item of `path`, named `own`) uses that its crate defines: its own
    /// file's first, then the rest (`claims_context._refs`).
    pub(super) fn refs(&mut self, root: &Path, path: &str, source: &str, own: &str) -> Vec<String> {
        self.refs_of_tokens(root, path, &super::units::tokens(source), own)
    }

    /// [`Tables::refs`] of a text already tokenized (`codeid::rust_tokens`), so the walk tokenizes a body once (462 T560).
    pub(super) fn refs_of_tokens(
        &mut self,
        root: &Path,
        path: &str,
        raw: &[u8],
        own: &str,
    ) -> Vec<String> {
        let own_type = own.rsplit_once('.').map(|p| p.0);
        let own_name = own.rsplit('.').next().unwrap_or(own);
        let (mut local, mut far) = (Vec::new(), Vec::new());
        for (name, called, qual) in named(raw) {
            if name == own_name && qual.is_none() {
                continue;
            }
            let qual = if qual == Some("Self") { own_type } else { qual };
            if let Some(r) = self.resolve(root, path, name, called, qual) {
                let list = if r.strip_prefix(path).is_some_and(|t| t.starts_with("::")) {
                    &mut local
                } else {
                    &mut far
                };
                if !list.contains(&r) {
                    list.push(r);
                }
            }
        }
        local.extend(far);
        local
    }

    /// Each crate definition of `name` (a function or a constant) - every walked crate's, at most three (`claims_context.defined_in`).
    fn defined_in(&mut self, root: &Path, name: &str) -> Vec<String> {
        let crates: Vec<String> = std::fs::read_dir(root.join("rust"))
            .map(|d| {
                d.flatten()
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| walked(n))
                    .collect()
            })
            .unwrap_or_default();
        let mut crates = crates;
        crates.sort();
        let mut out = Vec::new();
        for c in crates {
            for f in &self.of(root, &format!("rust/{c}/")).files {
                if f.items
                    .iter()
                    .any(|(q, kind, _)| q == name && kind != "class")
                {
                    out.push(format!("{}::{name}", f.path));
                }
            }
        }
        out.truncate(3);
        out
    }

    pub(super) fn source(&mut self, root: &Path, reference: &str) -> Option<String> {
        let (path, qual) = reference.split_once("::")?;
        self.of(root, path)
            .files
            .iter()
            .filter(|f| f.path == path)
            .flat_map(|f| &f.items)
            .find(|(q, _, _)| q == qual)
            .map(|(_, _, body)| body.clone())
    }
}

/// (name, called, its path's last qualifier) for each call and each all-capitals name read in `source`, in order of first use.
///
/// Each a slice of `raw`'s tokens, owned by no one (462 T620: the names and their seen-set were a `String` each, and the token vector
/// grew as it was split, 69M of `refs_of_tokens`' 173M in `claims triage-owed`, callgrind 2026-11-29).
fn named(raw: &[u8]) -> Vec<(&str, bool, Option<&str>)> {
    let text = std::str::from_utf8(raw).unwrap_or_default();
    // split at each `\0` by a byte loop: the tokens are a few bytes each, so a `memchr` a token cost more than the scan (462 T620)
    let mut t: Vec<&str> = Vec::with_capacity(raw.len() / 4 + 1);
    let mut start = 0;
    for (i, b) in text.bytes().enumerate() {
        if b == 0 {
            t.push(&text[start..i]);
            start = i + 1;
        }
    }
    t.push(&text[start..]);
    let at = |k: usize| t.get(k).copied().unwrap_or_default();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (i, &tok) in t.iter().enumerate() {
        let before = i.checked_sub(1).map_or("", at);
        // a `.` before a name is a field or a method, but `..` is a range or a struct's rest: `0..BINS` reads `BINS`
        let field = before == "." && (i < 2 || at(i - 2) != ".");
        if field && ident(tok) && at(i + 1) == "(" {
            // a method whose receiver's type the tokens tell (feature 449 T184): `self.m(` is its own type's, and `T::f(..).m(` is `T`'s,
            // as a constructor's value is - so `ObstacleIndex::new(..).cost(` reads the index's cost
            if let Some(owner) = receiver(&t, i - 1) {
                if seen.insert((tok, true, Some(owner))) {
                    out.push((tok, true, Some(owner)));
                }
            }
            continue;
        }
        if !ident(tok) || before == "fn" || field {
            continue;
        }
        let called = at(i + 1) == "(";
        if !called && (!caps(tok) || at(i + 1) == "!") {
            continue;
        }
        let qual =
            (i >= 3 && before == ":" && at(i - 2) == ":" && ident(at(i - 3))).then(|| at(i - 3));
        if seen.insert((tok, called, qual)) {
            out.push((tok, called, qual));
        }
    }
    out
}

/// The type whose method a `.` at token `dot` calls, where the tokens tell it: `Self` for `self.`, and `T` for a call by a type's path
/// just before it (`T::f(..).`, `T` capitalized); else None - a value's type the tokens cannot tell.
fn receiver<'a>(t: &[&'a str], dot: usize) -> Option<&'a str> {
    let at = |k: usize| t.get(k).copied().unwrap_or_default();
    let prev = dot.checked_sub(1).map_or("", at);
    if prev == "self" {
        return Some("Self");
    }
    if prev != ")" {
        return None;
    }
    // back to the `(` that opens the call
    let mut depth = 0_usize;
    let mut k = dot - 1;
    loop {
        match at(k) {
            ")" => depth += 1,
            "(" => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        k = k.checked_sub(1)?;
    }
    let ty = k.checked_sub(4).map(at)?;
    (ident(at(k - 1)) && at(k - 2) == ":" && at(k - 3) == ":" && ty.starts_with(char::is_uppercase))
        .then_some(ty)
}

/// The context a Rust unit's bundle carries (`bundle.py_context`'s rules): the first bundle's; when a claim's label names a distance,
/// what it turns on two calls down; and what the CANNOT-TELL notes `asked` for.
pub fn rust_context(
    tables: &mut Tables,
    root: &Path,
    unit: &Unit,
    src: &str,
    distance: bool,
    asked: &[String],
) -> Vec<String> {
    let refs = tables.refs(root, &unit.path, src, &unit.qualname);
    let own_file = format!("{}::", unit.path);
    let mut out: Vec<String> = refs
        .iter()
        .filter(|r| r.starts_with(&own_file) && !constant(r))
        .take(CALLEES_MAX)
        .cloned()
        .collect();
    out.extend(refs.iter().filter(|r| constant(r)).cloned());
    if distance {
        out.extend(direct(tables, root, unit, src));
    }
    out.extend(chase(tables, root, unit, asked));
    let mut seen = HashSet::new();
    out.retain(|r| seen.insert(r.clone()));
    out
}

/// Whether `path::qualname` names a constant (its last name all capitals).
pub(super) fn constant(reference: &str) -> bool {
    let qual = reference.rsplit("::").next().unwrap_or_default();
    caps(qual.rsplit('.').next().unwrap_or(qual))
}

/// Every function the unit calls and theirs, [`DEPTH`] calls down, with every constant any of them reads - uncapped (D47a).
fn direct(tables: &mut Tables, root: &Path, unit: &Unit, src: &str) -> Vec<String> {
    let own = unit
        .qualname
        .rsplit('.')
        .next()
        .unwrap_or(&unit.qualname)
        .to_owned();
    let mut out: Vec<String> = Vec::new();
    let mut level = vec![(unit.path.clone(), unit.qualname.clone(), src.to_owned())];
    for _ in 0..DEPTH {
        let mut next = Vec::new();
        for (path, name, source) in &level {
            for r in tables.refs(root, path, source, name) {
                if out.contains(&r) || r.ends_with(&format!("::{own}")) {
                    continue;
                }
                out.push(r.clone());
                if !constant(&r) {
                    // every reference resolved from a crate's items has its source there
                    let s = tables.source(root, &r).unwrap_or_default();
                    let (p, q) = r.split_once("::").unwrap_or_default();
                    next.push((p.to_owned(), q.to_owned(), s));
                }
            }
        }
        level = next;
    }
    for (path, name, source) in &level {
        for r in tables.refs(root, path, source, name) {
            if constant(&r) && !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

/// Each name a CANNOT-TELL asked for that the unit's file or crate defines (else every walked crate's definition of it, at most
/// three) and, breadth first, what each calls or reads, within [`CHASE_CHARS`] (D47b).
fn chase(tables: &mut Tables, root: &Path, unit: &Unit, names: &[String]) -> Vec<String> {
    let mut queue: Vec<String> = Vec::new();
    for name in names {
        let called = !caps(name);
        match tables.resolve(root, &unit.path, name, called, None) {
            Some(r) => queue.push(r),
            None => queue.extend(tables.defined_in(root, name)),
        }
    }
    let (mut out, mut used) = (Vec::new(), 0);
    while !queue.is_empty() {
        let r = queue.remove(0);
        if out.contains(&r) {
            continue;
        }
        let src = tables.source(root, &r).unwrap_or_default();
        if used + src.chars().count() > CHASE_CHARS {
            break;
        }
        used += src.chars().count();
        out.push(r.clone());
        let (p, q) = r.split_once("::").unwrap_or_default();
        if !constant(&r) {
            queue.extend(
                tables
                    .refs(root, p, &src, q)
                    .into_iter()
                    .filter(|x| !out.contains(x)),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests;
