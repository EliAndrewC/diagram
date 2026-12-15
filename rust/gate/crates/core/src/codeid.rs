//! A file's content id (feature 449 T062, from `scripts/gates/codeid.py` and `l7r-gate stamp`): what a gate actually exercised, so that a comment's edit keeps the engine key. A `.rs` file's id is its
//! comment-free tokens; any other file's is its blob id. A `.py` file's id was Python's own `ast.dump` of its docstring-blind tree, asked of `codeid.py` once a run (the round arbiter's
//! `ask:449-T062-py-id`), until T247 deleted that script with the last `.py` file outside `specs/` (`ask:449-T158-codeid`): no tree the gate keys holds a `.py` file now, so its id is its bytes'.
//! The `.rs` ids are kept by raw blob id in one file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_shared::{sha1, sha256};
use serde_json::Value;

const CACHE_NAME: &str = "semantic-id-cache-2.json";

/// Python's `str.isspace`: Rust's whitespace and the four information separators it leaves out.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// A raw string's opening at `at` (`r"`, `r#"`, `br##"`...): its hash run and where its text starts.
pub(crate) fn raw_open(s: &[char], at: usize) -> Option<(usize, usize)> {
    let mut i = at + usize::from(s[at] == 'b');
    if s.get(i) != Some(&'r') {
        return None;
    }
    i += 1;
    let start = i;
    while s.get(i) == Some(&'#') {
        i += 1;
    }
    (s.get(i) == Some(&'"')).then_some((i - start, i + 1))
}

pub(crate) fn find(s: &[char], needle: &[char], from: usize) -> Option<usize> {
    (from..=s.len().saturating_sub(needle.len())).find(|&i| s[i..].starts_with(needle))
}

/// The tokens [`rust_tokens`] writes, each into one buffer behind a `\0` - not a `String` each, joined at the end: the allocations were
/// half of the claims walk's tokenizing (462 T605).
struct Tokens<'a> {
    s: &'a [char],
    out: String,
    /// Where the identifier being read starts, if one is.
    ident: Option<usize>,
}

impl Tokens<'_> {
    fn sep(&mut self) {
        if !self.out.is_empty() {
            self.out.push('\0');
        }
    }

    /// The identifier read up to `at`, if any, as a token.
    fn flush(&mut self, at: usize) {
        if let Some(from) = self.ident.take() {
            self.sep();
            self.out.extend(&self.s[from..at]);
        }
    }

    /// Chars `a..b` (`b` clipped to the end) as a token.
    fn push(&mut self, a: usize, b: usize) {
        self.sep();
        self.out.extend(&self.s[a..b.min(self.s.len())]);
    }
}

/// What runs, for a `.rs` file: its tokens with every comment dropped, whitespace between them collapsed, strings and char literals kept whole, a lifetime a token. A file that is not UTF-8 is its bytes.
#[must_use]
pub fn rust_tokens(data: &[u8]) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(data) else {
        return data.to_vec();
    };
    let s: Vec<char> = text.chars().collect();
    let stop = s.len();
    let mut toks = Tokens {
        s: &s,
        out: String::with_capacity(text.len()),
        ident: None,
    };
    let mut i = 0;
    while i < stop {
        let c = s[i];
        if s[i..].starts_with(&['/', '/']) {
            toks.flush(i);
            i = find(&s, &['\n'], i).unwrap_or(stop);
        } else if s[i..].starts_with(&['/', '*']) {
            toks.flush(i);
            let mut depth = 1;
            i += 2;
            while i < stop && depth > 0 {
                if s[i..].starts_with(&['/', '*']) {
                    depth += 1;
                    i += 2;
                } else if s[i..].starts_with(&['*', '/']) {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if let Some((hashes, text_at)) = Some(c)
            .filter(|c| matches!(c, 'r' | 'b'))
            .and_then(|_| raw_open(&s, i))
        {
            toks.flush(i);
            let close: Vec<char> = std::iter::once('"')
                .chain(std::iter::repeat_n('#', hashes))
                .collect();
            let end = find(&s, &close, text_at).map_or(stop, |at| at + 1 + hashes);
            toks.push(i, end);
            i = end;
        } else if c == '"' || s[i..].starts_with(&['b', '"']) {
            toks.flush(i);
            let mut j = i + if c == 'b' { 2 } else { 1 };
            while j < stop && s[j] != '"' {
                j += if s[j] == '\\' { 2 } else { 1 };
            }
            toks.push(i, j + 1);
            i = j + 1;
        } else if c == '\'' {
            toks.flush(i);
            let close = if s.get(i + 1) == Some(&'\\') {
                Some(find(&s, &['\''], i + 2).unwrap_or(stop - 1))
            } else if s.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            let mut j = close.unwrap_or(i);
            if close.is_none() {
                while j + 1 < stop && (s[j + 1].is_alphanumeric() || s[j + 1] == '_') {
                    j += 1;
                }
            }
            toks.push(i, j + 1);
            i = j + 1;
        } else if is_space(c) {
            toks.flush(i);
            i += 1;
        } else if c.is_alphanumeric() || c == '_' {
            toks.ident.get_or_insert(i);
            i += 1;
        } else {
            toks.flush(i);
            toks.push(i, i + 1);
            i += 1;
        }
    }
    toks.flush(stop.min(i));
    toks.out.into_bytes()
}

/// The id git gives these bytes as a blob.
#[must_use]
pub fn git_blob_id(data: &[u8]) -> String {
    let mut all = format!("blob {}\0", data.len()).into_bytes();
    all.extend_from_slice(data);
    sha1::hex(&all)
}

fn suffix(name: &str) -> &str {
    name.rsplit_once('.').map_or("", |(_, e)| e)
}

/// The ids kept beside a repository, by raw blob id (the file `codeid.py` shared until feature 449 T247).
pub struct Cache {
    path: Option<PathBuf>,
    table: BTreeMap<String, String>,
    dirty: bool,
}

fn read_table(path: &Path) -> BTreeMap<String, String> {
    let parsed: Value = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    parsed
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
        .collect()
}

/// The repository's common git directory (a worktree's and its parent's are the same one), or None outside a repository.
#[must_use]
pub fn common_git_dir(root: &Path) -> Option<PathBuf> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .ok()?;
    done.status
        .success()
        .then(|| PathBuf::from(String::from_utf8_lossy(&done.stdout).trim()))
}

impl Cache {
    /// The cache of the repository at `root`; with no repository, an empty one nothing is written to.
    #[must_use]
    pub fn at(root: &Path) -> Self {
        let path = common_git_dir(root).map(|d| d.join(CACHE_NAME));
        let table = path.as_deref().map(read_table).unwrap_or_default();
        Self {
            path,
            table,
            dirty: false,
        }
    }

    /// The id kept for this blob, if any.
    #[must_use]
    pub fn kept(&self, raw: &str) -> Option<&str> {
        self.table.get(raw).map(String::as_str)
    }

    /// Written whole and renamed into place, the entries another writer added since this one read them kept.
    pub fn save(&mut self) {
        let (Some(path), true) = (self.path.as_deref(), self.dirty) else {
            return;
        };
        let mut merged = read_table(path);
        merged.append(&mut self.table);
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        if serde_json::to_vec(&merged)
            .ok()
            .and_then(|text| std::fs::write(&tmp, text).ok())
            .is_some()
        {
            let _ = std::fs::rename(&tmp, path);
        }
        self.table = merged;
        self.dirty = false;
    }
}

/// A fallible call's error as this crate's text, naming what was being done.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn stated<T>(done: std::io::Result<T>, what: &str) -> Result<T, String> {
    done.map_err(said(what))
}

/// JSON text, or why not.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn parsed(text: &str, what: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("{what}: {e}"))
}

/// Outside the generic function, so the one closure is one piece of code to test rather than one for each `T`.
fn said(what: &str) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

/// The gate's own tree: the wrapper's (`L7R_GATE_TREE`), since a fixture repository the binary runs in is not it; without the wrapper, `root`.
#[must_use]
pub fn gate_tree(root: &Path) -> PathBuf {
    std::env::var_os("L7R_GATE_TREE").map_or_else(|| root.to_path_buf(), PathBuf::from)
}

/// `(path, data)` of each file; each one's id, in order: a `.rs` file's the sha256 of its comment-free tokens, kept by its blob id;
/// any other file's, a `.py` file among them, its blob id (feature 449 T247: `codeid.py`'s docstring-blind `ast.dump` left with the
/// last `.py` file outside `specs/`, so a `.py` id is no longer looked up, and an AST id another tree kept for its blob is never read).
pub fn content_ids(files: &[(PathBuf, Vec<u8>)], cache: &mut Cache) -> Vec<String> {
    let mut out = Vec::with_capacity(files.len());
    for (path, data) in files {
        let raw = git_blob_id(data);
        if suffix(&path.to_string_lossy()) != "rs" {
            out.push(raw);
        } else if let Some(id) = cache.table.get(&raw) {
            out.push(id.clone());
        } else {
            let id = sha256::hex(&rust_tokens(data));
            cache.table.insert(raw, id.clone());
            cache.dirty = true;
            out.push(id);
        }
    }
    cache.save();
    out
}

#[cfg(test)]
mod tests;
