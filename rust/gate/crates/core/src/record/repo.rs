// What the record's checks read of the repository: git's answers, many of a revision's files by one git process, and files with
// their line ends made `\n`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

// Why something could not be read, written or run, in words for the one who ran the command; most callers answer it with exit 1.
pub type Fail = String;

pub fn fail<E: std::fmt::Display>(e: E) -> Fail {
    e.to_string()
}

// `text` with every line end as `\n`, so that a file compares and fingerprints the same whatever wrote it.
#[must_use]
pub fn universal(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

// The stdout of `git -C root args...`, or "" where it failed.
pub fn git(root: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(String::new, |o| {
            universal(&String::from_utf8_lossy(&o.stdout))
        })
}

// The stdout of `git -C root args...` whatever its exit: some of git's commands exit nonzero with an answer.
#[must_use]
pub fn git_out(root: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map(|o| universal(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

// The text of `path` at `rev`, or None where the revision has no such file.
#[must_use]
pub fn git_show(root: &Path, rev: &str, path: &str) -> Option<String> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["show", &format!("{rev}:{path}")])
        .output()
        .ok()?;
    done.status
        .success()
        .then(|| universal(&String::from_utf8_lossy(&done.stdout)))
}

// Each object's text (`<rev>:<path>`), all by one git process, since one a file would be slow; a missing one is empty.
#[must_use]
pub fn cat_blobs(root: &Path, objects: &[String]) -> Vec<String> {
    if objects.is_empty() {
        return Vec::new();
    }
    let input = objects.join("\n") + "\n";
    let data = git_stdin(root, &["cat-file", "--batch"], &input);
    let (mut out, mut i) = (Vec::with_capacity(objects.len()), 0);
    for _ in objects {
        let Some(newline) = data[i..].iter().position(|b| *b == b'\n') else {
            out.push(String::new());
            continue;
        };
        let head = String::from_utf8_lossy(&data[i..i + newline]).into_owned();
        let parts: Vec<&str> = head.split_whitespace().collect();
        let body_at = i + newline + 1;
        if parts.len() < 3 || parts[1] == "missing" {
            out.push(String::new());
            i = body_at;
            continue;
        }
        let size: usize = parts[2].parse().unwrap_or(0);
        let end = (body_at + size).min(data.len());
        out.push(String::from_utf8_lossy(&data[body_at..end]).into_owned());
        i = (end + 1).min(data.len());
    }
    out
}

// Runs `cmd` with `input` on its stdin. The input is written from a thread while the output is read: with one after the other, both
// pipes could fill and each side wait for the other.
fn piped(cmd: &mut Command, input: &str) -> std::io::Result<std::process::Output> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (pipe, body) = (child.stdin.take(), input.to_owned());
    let writer = std::thread::spawn(move || pipe.map(|mut p| p.write_all(body.as_bytes())));
    let done = child.wait_with_output();
    let _ = writer.join();
    done
}

// The bytes `git -C root args...` prints when fed `input`, whatever its exit.
fn git_stdin(root: &Path, args: &[&str], input: &str) -> Vec<u8> {
    piped(Command::new("git").arg("-C").arg(root).args(args), input)
        .map(|o| o.stdout)
        .unwrap_or_default()
}

// The text of the file at `path`, its line ends as `\n`; the failure names the path.
pub fn read_text(path: &Path) -> Result<String, Fail> {
    std::fs::read_to_string(path)
        .map(|t| universal(&t))
        .map_err(|e| format!("{}: {e}", path.display()))
}

// [`read_text`], or None where `path` is no file.
pub fn read_universal(path: &Path) -> Result<Option<String>, Fail> {
    if path.is_file() {
        read_text(path).map(Some)
    } else {
        Ok(None)
    }
}

// The tree the gate's files are read from: the one the launcher names in `L7R_GATE_TREE`, else the root.
#[cfg(not(test))]
pub fn tree_of(root: &Path) -> std::path::PathBuf {
    std::env::var_os("L7R_GATE_TREE").map_or_else(|| root.to_path_buf(), Into::into)
}

// The tests' tree: a scratch record is its own tree, so that a test reads only what its record holds.
#[cfg(test)]
#[must_use]
pub fn tree_of(root: &Path) -> std::path::PathBuf {
    root.to_path_buf()
}

// The current UTC time, as `2026-01-31T12:00:00Z`.
#[must_use]
pub fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = l7r_base::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// The main checkout that the tree holding `root` belongs to, as the layout resolver finds it from the common directory: a
// worktree's own `.git` is a file, so nothing may be joined onto it. Where no `.git` stands above `root`, the root itself. `make
// download-add` and `make claim` take their locks under it, so that two trees of one checkout meet at one lock.
#[must_use]
pub fn mirror_of(root: &Path) -> std::path::PathBuf {
    l7r_base::layout::Layout::of(root)
        .map_or_else(|| root.to_owned(), |layout| layout.main_checkout())
}

// A lock on the file at `path`, held for as long as the file given back stays open, or None when `timeout` seconds passed first: a
// holder that hangs makes a refusal and not a second hang. It is the guards' own `l7r_base::tool::flock_within`, so that a guard
// and the gate writing one file wait on the same lock.
//
// # Errors
// The lock's directory cannot be made, or its file cannot be opened.
pub fn flock_within(path: &Path, timeout: f64) -> Result<Option<std::fs::File>, Fail> {
    l7r_base::tool::flock_within(path, timeout).map_err(fail)
}

#[cfg(test)]
mod tests;
