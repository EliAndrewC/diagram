// WHAT ONLY DELETES: whether a change of code takes something out and adds nothing, for a light builder's tree, which compiles nothing.
// Its hand-in takes such a change where a reason it is safe is stated ([`reason`]) and no code still names a file that is gone
// ([`Deletions::named`]); promotion then tests it, and a red there is ejected. `make builder-checks` reads a change by the same rule
// (the rustc crate's `comments.rs`), so a tree it passes is not turned back.
//
// A file that stays is read by its words and marks, comments left out: those left must be old ones, in the old order. So a deletion may
// cut within a line what it leaves behind there: a name of a `use` item, an argument of a call, a word of a string a test pins, a
// comma. The one thing it may write is an array's length, made smaller. Any other word or mark that is new, a file moved, and a line
// that keeps its words and loses a mark that has a meaning (`!ready`, `-5`) are code added or rewritten.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use super::only::{document, hashed, uncommented};
use super::strip;
use l7r_gate_core::record::repo::cat_blobs;

// What a hand-in's message opens the line with that says why its deletion is safe.
pub const SAFE: &str = "Deletion safe:";

// The line of `message` that says what goes and why that is safe, `Deletion safe: <what goes> - <why>`; none where either is missing.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
#[must_use]
pub fn reason(message: &str) -> Option<&str> {
    message.lines().map(str::trim).find(|line| {
        line.strip_prefix(SAFE)
            .and_then(|said| said.split_once(" - "))
            .is_some_and(|(what, why)| !what.trim().is_empty() && !why.trim().is_empty())
    })
}

// A mark that only parts what stands about it: a line that loses one may still say what it said.
fn parts(token: &str) -> bool {
    matches!(
        token,
        "," | ";" | "(" | ")" | "[" | "]" | "{" | "}" | "<" | ">" | "|" | "\\"
    )
}

// The words of `code`, each mark that is no part of a word its own.
fn tokens(code: &str) -> Vec<String> {
    let (mut out, mut word) = (Vec::new(), String::new());
    for c in code.chars() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
        if !c.is_whitespace() {
            out.push(c.to_string());
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

// The number the token at `i` is where it is an array's length, `; <number>]`.
fn length(tokens: &[String], i: usize) -> Option<u64> {
    let before = i.checked_sub(1).and_then(|b| tokens.get(b));
    let stands = before.is_some_and(|t| t == ";") && tokens.get(i + 1).is_some_and(|t| t == "]");
    stands.then(|| tokens[i].parse().ok()).flatten()
}

// Is `now` what is left of `was` with some taken out, the rest in its order, an array's length no greater?
fn left_of(now: &[String], was: &[String]) -> bool {
    let mut at = 0..was.len();
    now.len() < was.len()
        && (0..now.len()).all(|n| {
            at.any(|w| {
                now[n] == was[w]
                    || matches!((length(now, n), length(was, w)), (Some(a), Some(b)) if a < b)
            })
        })
}

// The code of the file at `path`, `text` its text: a Rust file's by the lexer, none where that cannot read it.
fn code(path: &str, text: &str) -> Option<String> {
    if Path::new(path).extension().is_some_and(|e| e == "rs") {
        strip(text)
    } else if hashed(path, text) {
        Some(uncommented(text).join("\n"))
    } else {
        Some(text.to_owned())
    }
}

// Does a line of `new` keep every word of a line of `old` that is gone, but not its marks: a `!` or a sign taken off?
fn turned(old: &str, new: &str) -> bool {
    let of = |text: &str| -> HashSet<Vec<String>> { text.lines().map(tokens).collect() };
    let (was, now) = (of(old), of(new));
    // a line's words, and its marks that have a meaning
    let read = |line: &Vec<String>| {
        let word = |t: &String| t.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        let (words, marks): (Vec<String>, Vec<String>) = line.iter().cloned().partition(word);
        let marks: Vec<String> = marks.into_iter().filter(|m| !parts(m)).collect();
        (words, marks)
    };
    let gone: HashMap<_, _> = was.difference(&now).map(read).collect();
    now.difference(&was).map(read).any(|(words, marks)| {
        !words.is_empty() && gone.get(&words).is_some_and(|before| *before != marks)
    })
}

// Does the file at `path`, which stays, only lose code from `old` to `new`?
fn cut(path: &str, old: &str, new: &str) -> bool {
    let (Some(was), Some(now)) = (code(path, old), code(path, new)) else {
        return false;
    };
    left_of(&tokens(&now), &tokens(&was)) && !turned(old, new)
}

// A change of code, its paths parted.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Deletions {
    // the paths that are no deletion: code added, rewritten or moved
    pub more: Vec<String>,
    // each file gone that code still names, with the first file that names it
    pub named: Vec<(String, String)>,
}

// The `code` paths of the tree at `root` ([`more_than`]'s), read against commit `from`.
//
// # Errors
//
// Where git could not search the tree.
pub fn read(root: &Path, from: &str, code: &[String]) -> Result<Deletions, String> {
    let objects: Vec<String> = code.iter().map(|p| format!("{from}:{p}")).collect();
    let (mut out, mut gone) = (Deletions::default(), Vec::new());
    for (path, old) in code.iter().zip(cat_blobs(root, &objects)) {
        if std::fs::symlink_metadata(root.join(path)).is_err() {
            gone.push(path.as_str());
            continue;
        }
        let new = std::fs::read(root.join(path)).unwrap_or_default();
        let text = !old.is_empty() && !old.contains(char::REPLACEMENT_CHARACTER);
        if !(text && String::from_utf8(new).is_ok_and(|new| cut(path, &old, &new))) {
            out.more.push(path.clone());
        }
    }
    out.named = named(root, &gone)?;
    Ok(out)
}

// The code of the file at `path` of the tree at `root`, its comments taken out; "" for a document or a file that is no text.
fn code_of(root: &Path, path: &str) -> String {
    if document(path) || Path::new(path).extension().is_some_and(|e| e == "md") {
        return String::new();
    }
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    code(path, &text).unwrap_or(text)
}

// The files that may hold the `mod` line of the Rust file at `path`, and that line.
fn module(path: &str) -> Option<([String; 4], String)> {
    let file = path.strip_suffix(".rs")?;
    let file = file.strip_suffix("/mod").unwrap_or(file);
    let (dir, name) = file.rsplit_once('/')?;
    let holders = [
        format!("{dir}.rs"),
        format!("{dir}/mod.rs"),
        format!("{dir}/lib.rs"),
        format!("{dir}/main.rs"),
    ];
    Some((holders, format!("mod {name};")))
}

// Each file of `gone` that the tree's code still names, by its path from the root or by its module's `mod` line, and where.
fn named(root: &Path, gone: &[&str]) -> Result<Vec<(String, String)>, String> {
    if gone.is_empty() {
        return Ok(Vec::new());
    }
    let mut grep = Command::new("git");
    grep.arg("-C").arg(root);
    grep.args(["grep", "--untracked", "-lzF", "-I"]);
    for path in gone {
        grep.args(["-e", path]);
    }
    let out = l7r_gate_core::spawn::output(&mut grep).map_err(|e| format!("git grep: {e}"))?;
    // 1 is git's word for no match
    if !matches!(out.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git grep: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let hits: Vec<(String, String)> = String::from_utf8_lossy(&out.stdout)
        .split_terminator('\0')
        .map(|p| (p.to_owned(), code_of(root, p)))
        .collect();
    let by = |path: &str| {
        let hit = hits.iter().find(|(_, text)| text.contains(path));
        hit.map(|(p, _)| p.clone()).or_else(|| {
            let (holders, line) = module(path)?;
            holders
                .into_iter()
                .find(|h| code_of(root, h).contains(&line))
        })
    };
    let still = |path: &&str| Some(((*path).to_owned(), by(path)?));
    Ok(gone.iter().filter_map(still).collect())
}

// What a light tree's hand-in would turn the change of `code` back for, a phrase each; none where it only deletes and no code names
// a file that is gone.
//
// # Errors
//
// As [`read`]'s.
pub fn stops(root: &Path, from: &str, code: &[String]) -> Result<Vec<String>, String> {
    let read = read(root, from, code)?;
    let named = read.named.iter();
    let named = named.map(|(path, by)| format!("{path}, which {by} still names"));
    Ok(read.more.iter().cloned().chain(named).collect())
}

#[cfg(test)]
mod tests;
