//! A quiz file stored in parts within the md-size bar (483 T25): `questions.md`, a reader's `answers-<reader>.md` and `grades.md`
//! past the bar are written as `<name>.md`, `<name>-2.md` and on, each within it, and read back joined, byte for byte, so a run's
//! `run.json`, which records the questions by the blob of their whole text, reads the same whichever way they are stored.
//!
//! WHY: the pilot's first run (159503c5b7) stored a 22,678-byte questions.md and a 20,629-byte answers file, and `make quick`'s
//! md-size check went red on every lane batch; the quiz writes and rereads these files itself, so the tool splits them, by the bar
//! md-size holds them to, rather than a hand split the next run would not read.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::checks::md_size::CAP;

/// `text` cut into parts each at most `cap` bytes, joined back to `text`: each cut before the last `## ` heading within reach,
/// else after the last whole line, else at the last character boundary.
pub(super) fn split(text: &str, cap: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text;
    while rest.len() > cap {
        let heading = rest
            .match_indices("\n## ")
            .map(|(i, _)| i + 1)
            .take_while(|p| *p <= cap)
            .last();
        let boundary = (1..=cap)
            .rev()
            .find(|b| rest.is_char_boundary(*b))
            .unwrap_or(cap);
        let line = rest[..boundary].rfind('\n').map(|i| i + 1);
        let cut = heading.or(line).unwrap_or(boundary);
        parts.push(&rest[..cut]);
        rest = &rest[cut..];
    }
    parts.push(rest);
    parts
}

/// The `n`th part of `path`: the file itself, then `<stem>-<n>.md` beside it.
fn part(path: &Path, n: usize) -> PathBuf {
    if n == 1 {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!("{stem}-{n}.md"))
}

/// `text` written to `path` in parts within the bar, a part a longer text left before removed.
pub(super) fn write(path: &Path, text: &str) -> Result<(), String> {
    let parts = split(text, CAP);
    for (at, text) in parts.iter().enumerate() {
        super::write(&part(path, at + 1), text)?;
    }
    let mut n = parts.len() + 1;
    while std::fs::remove_file(part(path, n)).is_ok() {
        n += 1;
    }
    Ok(())
}

/// `path` and its parts joined, none where `path` cannot be read.
pub(super) fn read(path: &Path) -> Option<String> {
    let mut text = std::fs::read_to_string(path).ok()?;
    let mut n = 2;
    while let Ok(more) = std::fs::read_to_string(part(path, n)) {
        text.push_str(&more);
        n += 1;
    }
    Some(text)
}

/// `text`'s blob id as git would store it whole, the record of what a run read.
pub(super) fn blob(root: &Path, text: &str) -> String {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()
        .and_then(|mut child| {
            child.stdin.take()?.write_all(text.as_bytes()).ok()?;
            child.wait_with_output().ok()
        })
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}
