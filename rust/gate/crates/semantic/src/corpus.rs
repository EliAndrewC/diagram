// What the index holds, shard by shard: every text in a folder of the archive, named by its path from the archive, its shard its first
// folder; and every page of the record but its originals, named by its path from the repository, its shard `record-<n>` a hundred
// questions.
//
// The order is fixed: the archive's `*.txt` files, their paths compared part by part, then the record's pages by name. Hidden files and
// links to files are taken; linked folders are not entered. A shard is a run of neighboring files with one shard name, so a shard name met
// again later makes a second run.

use std::path::{Path, PathBuf};

use crate::{text, Error, Result, INDEX_DIR, QUESTIONS, RECORD_SHARD};

// One file of the corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub shard: String,
    pub rel: String,
    pub path: PathBuf,
    pub record: bool,
}

fn names(dir: &Path) -> Vec<(String, std::fs::FileType)> {
    let mut out: Vec<(String, std::fs::FileType)> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    Some((
                        e.file_name().to_string_lossy().into_owned(),
                        e.file_type().ok()?,
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

// Every `*.txt` under `dir`, as parts relative to it; a link to a folder is not entered.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "`rglob(\"*.txt\")` is case-sensitive on POSIX, as the Python ran it"
)]
fn rglob_txt(dir: &Path, parts: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    for (name, kind) in names(&dir.join(parts.join("/"))) {
        parts.push(name.clone());
        if name.ends_with(".txt") {
            out.push(parts.clone());
        }
        if kind.is_dir() {
            rglob_txt(dir, parts, out);
        }
        parts.pop();
    }
}

// The record shard of a page's name: the hundred its number falls in, or 0 where the name does not open with four digits.
//
// # Errors
// A name opening with four digits whose number does not parse.
pub fn record_shard(name: &str) -> Result<String> {
    let num = if name.chars().take(4).filter(char::is_ascii_digit).count() == 4 {
        let head = name.split('-').next().unwrap_or_default();
        head.parse::<i64>()
            .map_err(|_| Error(format!("invalid literal for int() with base 10: '{head}'")))?
    } else {
        0
    };
    Ok(format!("record-{:02}", num.div_euclid(RECORD_SHARD)))
}

// The archive's texts, in their order.
#[must_use]
pub fn archived(archive_dir: &Path) -> Vec<File> {
    let mut out = Vec::new();
    if archive_dir.is_dir() {
        let mut found = Vec::new();
        rglob_txt(archive_dir, &mut Vec::new(), &mut found);
        found.sort();
        for parts in found {
            if parts.len() < 2 || parts[0] == ".git" || parts[0] == INDEX_DIR {
                continue;
            }
            let rel = parts.join("/");
            out.push(File {
                shard: parts[0].clone(),
                path: archive_dir.join(&rel),
                rel,
                record: false,
            });
        }
    }
    out
}

// The record's pages but their originals, by name.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "`glob(\"*.html\")` is case-sensitive on POSIX, as the Python ran it"
)]
#[must_use]
pub fn record_pages(root: &Path) -> Vec<String> {
    names(&root.join(QUESTIONS))
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| name.ends_with(".html") && !name.ends_with(".originals.html"))
        .collect()
}

// Every file of the corpus, in its order.
//
// # Errors
// A record page's number does not parse.
pub fn files(archive_dir: &Path, root: &Path) -> Result<Vec<File>> {
    let mut out = archived(archive_dir);
    for name in record_pages(root) {
        out.push(File {
            shard: record_shard(&name)?,
            rel: format!("{QUESTIONS}/{name}"),
            path: root.join(QUESTIONS).join(&name),
            record: true,
        });
    }
    Ok(out)
}

// A file's text as the index reads it: an archived text as it is, a record page as its visible text.
//
// # Errors
// It cannot be read.
pub fn text_of(f: &File) -> Result<String> {
    let raw = text::read_lossy(&f.path)?;
    Ok(if f.record {
        text::strip_html(&raw)
    } else {
        raw
    })
}

// The files of each shard, the shards in the order each is first met. Files of one shard may stand apart (a record page whose name opens
// with no number is of `record-00`, after the numbered pages), and a shard is one file, so they are brought together here.
#[must_use]
pub fn groups(files: Vec<File>) -> Vec<(String, Vec<File>)> {
    let mut out: Vec<(String, Vec<File>)> = Vec::new();
    for f in files {
        match out.iter_mut().rev().find(|(shard, _)| *shard == f.shard) {
            Some((_, group)) => group.push(f),
            None => out.push((f.shard.clone(), vec![f])),
        }
    }
    out
}

#[cfg(test)]
mod tests;
