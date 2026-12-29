// The scans of a whole tree, run side by side, and what they read files by: the tools' own (`check tree-scans`, the `checks` crate's
// `tree_scans.rs`) and those that a project lists beside them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;

use crate::checks::Outcome;

// A scan: its name, and what it asks of the tree at a root, each problem naming its fix.
pub type Scan = (&'static str, fn(&Path) -> Vec<String>);

// `pattern`, one of a scan's own, built.
//
// # Panics
// It is no pattern.
#[must_use]
pub fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap()
}

// A file's text with `\r\n` and `\r` read as `\n`, or "" where it cannot be read: a missing file fails the check that asked for its words.
#[must_use]
pub fn read(path: &Path) -> String {
    karo_records::features::read_text(path).unwrap_or_default()
}

// The Makefile of the tree at `root` with its pieces, "" where one cannot be read.
#[must_use]
pub fn makefile(root: &Path) -> String {
    karo_text::makefile::text(root).unwrap_or_default()
}

// Every directory under `dir`, itself first. A symlinked directory is not entered.
#[must_use]
pub fn dirs_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![dir.to_path_buf()];
    let mut at = 0;
    while let Some(next) = out.get(at).cloned() {
        at += 1;
        let mut found: Vec<PathBuf> = std::fs::read_dir(&next)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        found.sort();
        out.extend(found);
    }
    out
}

// The problems of a scan that asks another tool: its words where it refused (its code and what it said), or could not run at all.
#[must_use]
pub fn told<E: std::fmt::Display>(said: Result<(i32, String), E>) -> Vec<String> {
    match said {
        Ok((0, _)) => Vec::new(),
        Ok((_, words)) => vec![words.trim_end().to_owned()],
        Err(e) => vec![format!("it cannot be asked: {e}")],
    }
}

// Each of `scans` asked of the tree at `root`, side by side: its name and its problems, in the table's order.
fn asked(scans: &[Scan], root: &Path) -> Vec<(&'static str, Vec<String>)> {
    std::thread::scope(|threads| {
        let running: Vec<_> = scans
            .iter()
            .map(|(name, scan)| (*name, threads.spawn(|| scan(root))))
            .collect();
        running
            .into_iter()
            .map(|(name, run)| {
                let fell = |_| vec!["the scan panicked; its words are above".to_owned()];
                (name, run.join().unwrap_or_else(fell))
            })
            .collect()
    })
}

// Each of `scans` asked of the tree at `root`: the clean counted, or every problem and which scans are red.
#[must_use]
pub fn run(scans: &[Scan], root: &Path) -> Outcome {
    let said = asked(scans, root);
    let red: Vec<&str> = said
        .iter()
        .filter(|s| !s.1.is_empty())
        .map(|s| s.0)
        .collect();
    if red.is_empty() {
        return Outcome::out(format!("tree-scans: all {} scans clean\n", scans.len()));
    }
    let mut err = String::new();
    for (name, problems) in &said {
        for p in problems {
            let _ = writeln!(err, "tree-scans: {name}: {p}");
        }
    }
    let _ = writeln!(
        err,
        "tree-scans: {} of {} scans red: {}",
        red.len(),
        scans.len(),
        red.join(", ")
    );
    Outcome::refuse(err)
}

#[cfg(test)]
mod tests;
