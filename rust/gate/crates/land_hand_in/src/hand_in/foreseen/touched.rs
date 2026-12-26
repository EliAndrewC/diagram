// Which files the tree may hold otherwise than its index does, told from git's record of each file's time and size.
//
// `git diff` looks at every file of the tree for this, 41,000 of them. On a machine whose memory other trees fill, those looks go to the
// disk, and one took 8.6 s of the ask's 10 (S8). Naming the files to `git diff` is no way round: it holds each name against each
// file of the index, 3 s for 2,000 names. So the index's own record is read, which looks at no file, and then the named files alone.

use std::collections::HashSet;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use super::super::super::carry::foresee;
use super::super::super::unfinished::{git_apart, git_dir, lines};
use super::super::staging;

// How many files are looked at together: a look that goes to the disk is a wait, not work.
// PROCESS: GUESS
const TOGETHER: usize = 16;

// A file as the index recorded it, or as it stands, its two times in seconds and nanoseconds.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Stamp {
    changed: (i64, i64),
    written: (i64, i64),
    inode: u32,
    size: u32,
}

// Every path at or below `places` at which the work may differ from its base: those of `staged`, which the index holds otherwise than the
// base does, those touched since the index, and the new files git does not ignore.
//
// They are named one by one since the ask writes the work through an index that knows no file's time, where a directory named has git read
// every file in it, one after another: some 950 files took 2 to 19 s while other work wrote to the disk, the changed ones alone mostly 0.1 to 0.2 s (S8).
pub(super) fn below(
    top: &Path,
    staged: &[(char, String)],
    held: &Held,
    places: &[String],
) -> Result<Vec<String>, String> {
    if places.is_empty() {
        return Ok(Vec::new());
    }
    let at: HashSet<&str> = places.iter().map(String::as_str).collect();
    let within = |p: &str| foresee::under(&at, p);
    let staged = staged.iter().map(|(_, p)| p);
    let mut all: Vec<String> = staged.filter(|p| within(p)).cloned().collect();
    let records = held.records(&within);
    all.extend(held.touched(top, &records));
    // a file named by itself is new where the index holds none: no listing is asked for it
    let (dirs, files): (Vec<String>, Vec<String>) =
        places.iter().cloned().partition(|p| top.join(p).is_dir());
    let known: HashSet<&str> = records.iter().map(|(path, _)| *path).collect();
    all.extend(files.into_iter().filter(|p| !known.contains(p.as_str())));
    all.extend(staging::new_below(top, &dirs)?);
    Ok(all)
}

// `paths` as git's path arguments, each for itself alone whatever signs its name holds.
pub(super) fn literal(paths: &[String]) -> Vec<String> {
    paths.iter().map(|p| format!(":(literal){p}")).collect()
}

// A path the index holds, and what it recorded of the file, none where that cannot be read.
pub(super) type Record<'a> = (&'a str, Option<Stamp>);

// What the index records of every file it holds, listed once an ask.
pub(super) struct Held {
    index: Stamp,
    out: String,
}

impl Held {
    pub(super) fn of(top: &Path) -> Result<Self, String> {
        // before the index is read, so one written meanwhile is never taken for older than it is
        let index = stamp(&git_dir(top)?.join("index")).unwrap_or_default();
        let (rc, out, err) = git_apart(top, &["ls-files", "--debug", "-z"])?;
        if rc == 0 {
            Ok(Self { index, out })
        } else {
            Err(format!("git ls-files said: {}", lines(&err).join(" | ")))
        }
    }

    // Each path that `named` holds of, and its record ([`records`]).
    pub(super) fn records(&self, named: &dyn Fn(&str) -> bool) -> Vec<Record<'_>> {
        records(&self.out, named)
    }

    // The paths of `held`, records of this index, that the tree may hold otherwise: gone, or not of the time, inode and size
    // recorded. A file written no earlier than the index is among them, as git too reads it again, and so is a path left unmerged or whose
    // record cannot be read. So a file that only looks changed may be named, and git is asked of it; a changed one is never left out.
    pub(super) fn touched(&self, top: &Path, held: &[Record]) -> Vec<String> {
        let touched = |(path, kept): &&Record| {
            !kept.is_some_and(|k| {
                k.written < self.index.written && stamp(&top.join(path)) == Some(k)
            })
        };
        let looked = |some: &[Record]| -> Vec<String> {
            let some = some.iter().filter(touched);
            some.map(|(path, _)| (*path).to_owned()).collect()
        };
        let part = held.len().div_ceil(TOGETHER).max(1);
        std::thread::scope(|s| {
            let parts = held.chunks(part).map(|some| s.spawn(|| looked(some)));
            let looks: Vec<_> = parts.collect();
            let found = looks.into_iter().map(|l| l.join().expect("a look"));
            found.flatten().collect()
        })
    }
}

// The file at `at` as it stands, a link's own; none where it is gone.
fn stamp(at: &Path) -> Option<Stamp> {
    let m = at.symlink_metadata().ok()?;
    Some(Stamp {
        changed: (m.ctime(), m.ctime_nsec()),
        written: (m.mtime(), m.mtime_nsec()),
        // the index keeps the low 32 bits of each
        inode: m.ino() as u32,
        size: m.size() as u32,
    })
}

// Each path of `git ls-files --debug -z` that `named` holds of, and its record, none where it cannot be read: git promises no form for it.
// The path ends in a NUL, the record in the line that names its flags. Of 41,000 records only those asked for are taken apart.
fn records<'a>(out: &'a str, named: &dyn Fn(&str) -> bool) -> Vec<Record<'a>> {
    let mut all = Vec::new();
    let mut rest = out;
    while let Some((path, after)) = rest.split_once('\0') {
        let flags = after.find("flags: ").unwrap_or(after.len());
        let end = after[flags..]
            .find('\n')
            .map_or(after.len(), |n| flags + n + 1);
        if named(path) {
            all.push((path, recorded(&after[..end])));
        }
        rest = &after[end..];
    }
    all
}

fn recorded(record: &str) -> Option<Stamp> {
    let word = |name: &str| {
        let mut words = record.split_whitespace();
        words.find(|w| *w == name)?;
        words.next()
    };
    let time = |name: &str| {
        let (seconds, nanos) = word(name)?.split_once(':')?;
        Some((seconds.parse().ok()?, nanos.parse().ok()?))
    };
    Some(Stamp {
        changed: time("ctime:")?,
        written: time("mtime:")?,
        inode: word("ino:")?.parse().ok()?,
        size: word("size:")?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests;
