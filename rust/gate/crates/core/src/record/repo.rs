// What the record's checks read of the repository: git's answers, many of a revision's files by one git process, and files with
// their line ends made `\n`.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use karo_text::{data_dir, settings_dir};

use crate::blobs::{at, NAMED};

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
    crate::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(String::new, |o| {
            universal(&String::from_utf8_lossy(&o.stdout))
        })
}

// The stdout of `git -C root args...` whatever its exit: some of git's commands exit nonzero with an answer.
#[must_use]
pub fn git_out(root: &Path, args: &[&str]) -> String {
    crate::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .map(|o| universal(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

// The text of `path` at `rev`, or None where the revision has no such file. A file of a folder that moved is asked for by its other name
// too, the map data's ([`data_dir`]) and the settings' ([`settings_dir`]): a revision holds it by one of the two.
#[must_use]
pub fn git_show(root: &Path, rev: &str, path: &str) -> Option<String> {
    settings_dir::either(path, |path| shown(root, rev, path))
        .or_else(|| shown(root, rev, &data_dir::other(path)?))
}

fn shown(root: &Path, rev: &str, path: &str) -> Option<String> {
    let at = format!("{rev}:{path}");
    let done =
        crate::spawn::output(Command::new("git").arg("-C").arg(root).args(["show", &at])).ok()?;
    done.status
        .success()
        .then(|| universal(&String::from_utf8_lossy(&done.stdout)))
}

// Each object's text (`<rev>:<path>`), all by one git process, since one a file would be slow; a missing one is empty. Those missing
// that are files of a folder that moved are asked for once more, by their other names, as [`git_show`] asks.
#[must_use]
pub fn cat_blobs(root: &Path, objects: &[String]) -> Vec<String> {
    let mut read = blobs(root, objects);
    let (at, again): (Vec<usize>, Vec<String>) = objects
        .iter()
        .enumerate()
        .filter(|(i, _)| read[*i].is_none())
        .flat_map(|(i, object)| {
            let (rev, path) = object.split_once(':').unwrap_or_default();
            let others =
                data_dir::other(path).map_or_else(|| settings_dir::others(path), |o| vec![o]);
            others
                .into_iter()
                .map(move |other| (i, format!("{rev}:{other}")))
        })
        .unzip();
    for (i, text) in at.into_iter().zip(blobs(root, &again)) {
        read[i] = read[i].take().or(text);
    }
    read.into_iter().map(Option::unwrap_or_default).collect()
}

// Each object's text by one git process; None for a missing one.
fn blobs(root: &Path, objects: &[String]) -> Vec<Option<String>> {
    if objects.is_empty() {
        return Vec::new();
    }
    let input = by_id(root, objects).join("\n") + "\n";
    let data = git_stdin(root, &["cat-file", "--batch"], &input);
    let (mut out, mut i) = (Vec::with_capacity(objects.len()), 0);
    for _ in objects {
        let Some(newline) = data[i..].iter().position(|b| *b == b'\n') else {
            out.push(None);
            continue;
        };
        let head = String::from_utf8_lossy(&data[i..i + newline]).into_owned();
        let parts: Vec<&str> = head.split_whitespace().collect();
        let body_at = i + newline + 1;
        if parts.len() < 3 || head.ends_with(" missing") {
            out.push(None);
            i = body_at;
            continue;
        }
        let size: usize = parts[2].parse().unwrap_or(0);
        let end = (body_at + size).min(data.len());
        out.push(Some(
            String::from_utf8_lossy(&data[body_at..end]).into_owned(),
        ));
        i = (end + 1).min(data.len());
    }
    out
}

// The names to ask `git cat-file` for `objects` by, in order: where they are many, each file's id, from one listing of its commit. Asked
// by its path, a file has git read the path's directories again: S1627's 8,033 moved files, in two folders of about 4,000, kept
// three such asks at work for about 110 s of processor time (2026-12-25, S1809). One the listing lacks is
// asked for by an id no object has.
fn by_id(root: &Path, objects: &[String]) -> Vec<String> {
    let mut names = objects.to_vec();
    if objects.len() <= NAMED {
        return names;
    }
    let mut revs: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for (i, object) in objects.iter().enumerate() {
        if let Some((rev, path)) = object.split_once(':') {
            revs.entry(rev).or_default().push((i, path));
        }
    }
    for (rev, asked) in revs {
        let paths: Vec<&str> = asked.iter().map(|(_, path)| *path).collect();
        // a commit git cannot list leaves its objects their names
        let ids = at(root, rev, &paths).unwrap_or_default();
        for ((i, _), id) in asked.iter().zip(ids) {
            // no object has this id, so git answers `missing` without a look at any directory
            names[*i] = id.unwrap_or_else(|| "0".repeat(40));
        }
    }
    names
}

// The bytes `git -C root args...` prints when fed `input`, whatever its exit.
fn git_stdin(root: &Path, args: &[&str], input: &str) -> Vec<u8> {
    let mut cmd = Command::new("git");
    crate::spawn::fed(cmd.arg("-C").arg(root).args(args), input.to_owned())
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

// The tree the gate's files are read from: the one the launcher names in `KARO_GATE_TREE`, else the root.
#[cfg(not(test))]
pub fn tree_of(root: &Path) -> std::path::PathBuf {
    std::env::var_os("KARO_GATE_TREE").map_or_else(|| root.to_path_buf(), Into::into)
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
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// The main checkout that the tree holding `root` belongs to, as the layout resolver finds it from the common directory: a
// worktree's own `.git` is a file, so nothing may be joined onto it. Where no `.git` stands above `root`, the root itself. `make
// download-add` and `make claim` take their locks under it, so that two trees of one checkout meet at one lock.
#[must_use]
pub fn mirror_of(root: &Path) -> std::path::PathBuf {
    karo_text::layout::Layout::of(root)
        .map_or_else(|| root.to_owned(), |layout| layout.main_checkout())
}

// A lock on the file at `path`, held for as long as the file given back stays open, or None when `timeout` seconds passed first: a
// holder that hangs makes a refusal and not a second hang. It is the guards' own `karo_os::tool::flock_within`, so that a guard
// and the gate writing one file wait on the same lock.
//
// # Errors
// The lock's directory cannot be made, or its file cannot be opened.
pub fn flock_within(path: &Path, timeout: f64) -> Result<Option<std::fs::File>, Fail> {
    karo_os::tool::flock_within(path, timeout).map_err(fail)
}

#[cfg(test)]
mod tests;
