//! THE CANONICAL LIST IS A FOLDER OF PARTS (477 T202; 484 spec US4 scenario 3): `research/to-download/part-001.md`, `part-002.md`
//! and on, each a run of the list's sections cut before a `## ` or `### ` heading, so the parts joined in order are the list's text
//! byte for byte. Every verb reads the joined text ([`read`], [`at`]) and writes the whole text back ([`write`]), which keeps the
//! parts' cuts where they stand and starts the next part where an appended entry would pass [`FILL`]. The GM's copy stays one file:
//! `sync` writes the joined text, and the GM marks it as before.
//!
//! WHY: the one file had reached 400,672 bytes (2026-12-08), past what a session can read; the GM's size bar (484 request.md, "The
//! size bar": "Something like 20 KB?") holds every tracked .md, and a file a tool appends to rolls over at it as the review ledger's
//! month files do (484 T04).
//!
//! A file `research/to-download.md` left from before (another tree, or a commit older than the folder) is read as the list; the
//! first write rolls it into parts and removes it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::read as read_file;
use crate::cohort::git;
use crate::measure::text_err;

/// The list as one file, before 477 T202.
pub const LEGACY: &str = "research/to-download.md";
/// PROCESS: GUESS
/// The bar a part stays within: the GM's "Something like 20 KB?" (484 request.md, "The size bar"), read as 20,000 bytes as `check
/// md-size` reads it. Text already in a part moves on to a new one only past it.
pub const CAP: usize = 20_000;
/// PROCESS: GUESS
/// Where an appended entry starts the next part: 4,000 bytes short of [`CAP`], so the lines an ingest adds to a part's entries (a
/// `- Marks recorded` line is 28 bytes) are held within the bar without moving entries between parts.
pub const FILL: usize = 16_000;

/// A part's file name.
#[must_use]
pub fn name(n: usize) -> String {
    format!("part-{n:03}.md")
}

/// The part a file name gives, from 1; any other name none.
#[must_use]
pub fn number(name: &str) -> Option<usize> {
    let digits = name.strip_prefix("part-")?.strip_suffix(".md")?;
    let n: usize = digits.parse().ok()?;
    (n >= 1 && digits.bytes().all(|b| b.is_ascii_digit())).then_some(n)
}

/// The folder's parts in order; none where it is no folder.
#[must_use]
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<(usize, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((number(&e.file_name().to_string_lossy())?, e.path())))
        .collect();
    out.sort();
    out.into_iter().map(|(_, p)| p).collect()
}

/// Whether the clone at `root` holds the list, as parts or as the file left from before.
#[must_use]
pub fn exists(root: &Path) -> bool {
    !files(&root.join(super::CANON)).is_empty() || root.join(LEGACY).is_file()
}

/// The list's text: the parts joined, else the file left from before.
///
/// # Errors
///
/// A part that cannot be read, or no list at all (the file left from before named, as the reader before the folder did).
pub fn read(root: &Path) -> Result<String, String> {
    let parts = files(&root.join(super::CANON));
    if parts.is_empty() {
        return read_file(&root.join(LEGACY));
    }
    parts.iter().map(|p| read_file(p)).collect()
}

/// The list's text at `rev`: its parts joined, else the file left from before; none where the commit holds neither.
#[must_use]
pub fn at(root: &Path, rev: &str) -> Option<String> {
    at_prefixed(root, rev, "")
}

/// [`at`] with the list under `prefix` (where the project lived before feature 329 moved it).
#[must_use]
pub fn at_prefixed(root: &Path, rev: &str, prefix: &str) -> Option<String> {
    let dir = format!("{prefix}{}/", super::CANON);
    let (_, listed) = git(root, &["ls-tree", "--name-only", rev, "--", &dir]);
    let mut parts: Vec<(usize, &str)> = listed
        .lines()
        .filter_map(|p| Some((number(p.strip_prefix(dir.as_str())?)?, p)))
        .collect();
    parts.sort_unstable();
    if parts.is_empty() {
        let (ok, text) = git(root, &["show", &format!("{rev}:{prefix}{LEGACY}")]);
        return ok.then_some(text);
    }
    parts
        .iter()
        .map(|(_, path)| {
            let (ok, part) = git(root, &["show", &format!("{rev}:{path}")]);
            ok.then_some(part)
        })
        .collect()
}

/// The text cut before each line that opens `## ` or `### `; the cuts joined are the text.
fn sections(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices('\n') {
        let next = at + 1;
        let rest = &text[next..];
        if next > from && (rest.starts_with("## ") || rest.starts_with("### ")) {
            out.push(&text[from..next]);
            from = next;
        }
    }
    if from < text.len() || out.is_empty() {
        out.push(&text[from..]);
    }
    out
}

/// What names a section across a rewrite: an entry's `### <id>.`, so a heading retagged or edited keeps its place; else its first
/// line.
fn key(section: &str) -> &str {
    let line = section.split('\n').next().unwrap_or("");
    let id_end = line
        .strip_prefix("### ")
        .and_then(|rest| rest.find(". "))
        .map(|at| at + "### ".len() + 1);
    id_end.map_or(line, |end| &line[..end])
}

/// `text` cut into parts: a part of `old` starts where its first section still stands, a section `old` held moves on only past
/// [`CAP`], and a section new to the list starts the next part past [`FILL`].
#[must_use]
pub fn split(text: &str, old: &[String]) -> Vec<String> {
    let starts: HashSet<&str> = old
        .iter()
        .skip(1)
        .filter_map(|p| sections(p).first().map(|s| key(s)))
        .collect();
    let held: HashSet<&str> = old.iter().flat_map(|p| sections(p)).map(key).collect();
    let mut out: Vec<String> = Vec::new();
    let mut part = String::new();
    for section in sections(text) {
        let k = key(section);
        let bar = if held.contains(k) { CAP } else { FILL };
        if !part.is_empty() && (starts.contains(k) || part.len() + section.len() > bar) {
            out.push(std::mem::take(&mut part));
        }
        part.push_str(section);
    }
    out.push(part);
    out
}

/// `text` written as the list's parts ([`split`] against the parts there now): a part whose text is unchanged is left alone, a part
/// past the last is removed, and the file left from before is removed.
///
/// # Errors
///
/// A part that cannot be read, written or removed.
pub fn write(root: &Path, text: &str) -> Result<(), String> {
    let dir = root.join(super::CANON);
    let now = files(&dir);
    let old = now
        .iter()
        .map(|p| read_file(p))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = split(text, &old);
    std::fs::create_dir_all(&dir).map_err(text_err)?;
    for (at, part) in parts.iter().enumerate() {
        if old.get(at) != Some(part) {
            std::fs::write(dir.join(name(at + 1)), part).map_err(text_err)?;
        }
    }
    for gone in now.iter().skip(parts.len()) {
        std::fs::remove_file(gone).map_err(text_err)?;
    }
    let legacy = root.join(LEGACY);
    if legacy.is_file() {
        std::fs::remove_file(legacy).map_err(text_err)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
