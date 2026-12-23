// GUARD_EDIT_OK: 477 T733 - the lane runner's logs read once, their appended bytes alone after
// THE LOGS READ ONCE, THEN ONLY THEIR APPENDED BYTES (477 T733): a long-lived process that turns this on ([`enable`], the lane's
// runner at its start) keeps the lane's and the pool's logs ([`KEPT_LOGS`]) parsed in memory, with each file's identity and the
// offset read to, and each later reading - [`super::lines_of`], [`super::lines_with`], [`super::kept::lines_kept`] or [`rows`],
// from any of its threads - reads and parses only the bytes appended since. WHY: the runner's main thread read 1,102.7 MB and spent 24.2 s CPU in 30 s,
// about 11 whole reads a 5 s poll of `lane.jsonl` (11.66 MB) and `builder-pool.log` (4.49 MB), and its run-list sweep thread
// 100.5 MB and 21.2 s more: 1.5 cores and 49 GB read in its first 30 minutes, every read growing with the logs (477 T730,
// `docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md`).
//
// OFF BY DEFAULT: a short-lived process (a guard, `make lane`) reads each log a few times and exits, so a kept copy beside the one
// its caller holds would only raise its peak; there every reading is the whole-file parse it was.
//
// A REWRITE IS READ AFRESH, as `kept`'s index tells one: a file of another device or inode, shorter than the kept offset, or whose
// 64 bytes before that offset, or its first 64, hash otherwise is parsed again from its start; a missing file drops what was
// kept. A last line with no `\n` yet (a writer mid-line) is parsed into that reading alone and never kept, so its whole line is
// read once it ends. A rewrite that keeps the inode, grows the file and leaves both runs of 64 bytes alike is read as an append
// (`kept`'s `TAIL` GUESS).
//
// GIVEN UP FOR A LONG WAIT (502 T26, [`release`]): the kept rows are most of a runner's memory, so one that waits minutes on a check
// with nothing reading the logs meanwhile drops them, and its next reading parses the files whole once.
// GUARD_EDIT_OK: feature 502 T26 - adding an operation, the kept rows dropped before a runner's long wait

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use l7r_base::kept_file::tail_of;

// Whether this process keeps its logs parsed ([`enable`]).
#[cfg(not(test))]
static ON: AtomicBool = AtomicBool::new(false);

// In this crate's test build the switch is the thread's, so a test that turns it on leaves the tests beside it (`kept`'s counts
// of bytes scanned and indexes written) as they were.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's switch)
    static ON: AtomicBool = const { AtomicBool::new(false) };
}

// What is kept of each file read while on, by its path.
static KEPT: Mutex<BTreeMap<PathBuf, Kept>> = Mutex::new(BTreeMap::new());

// The bytes at a file's start whose hash, with `kept`'s `TAIL` bytes before the kept offset, tells an append from a rewrite (a GUESS
// knob, as `TAIL` is).
// PROCESS: GUESS
const HEAD: u64 = 64;

// A file's objects in order, each with its line's text (a [`super::lines_with`] token is matched on the text); a slice of the
// objects by `Deref`.
#[derive(Debug, Clone, Default)]
pub struct Rows {
    values: Vec<Value>,
    texts: Vec<Box<str>>,
}

impl std::ops::Deref for Rows {
    type Target = [Value];
    fn deref(&self) -> &[Value] {
        &self.values
    }
}

impl Rows {
    // Each line of `text` that parses to an object, with its text.
    fn parse(text: &str) -> Self {
        let mut rows = Self::default();
        rows.extend(text);
        rows
    }

    // `text`'s lines that parse to objects, added in order.
    fn extend(&mut self, text: &str) {
        for line in text.lines() {
            if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(line) {
                self.values.push(v);
                self.texts.push(line.into());
            }
        }
    }

    // The objects whose line holds one of `tokens` (as [`super::lines_with`] keeps them), in order.
    fn holding(&self, tokens: &[&str]) -> Vec<Value> {
        self.values
            .iter()
            .zip(&self.texts)
            .filter(|(_, t)| tokens.iter().any(|k| t.contains(k)))
            .map(|(v, _)| v.clone())
            .collect()
    }
}

// One file's kept reading: its identity, the offset read to, the hashes of the bytes before it and of its first [`HEAD`] bytes,
// and its complete lines' rows.
struct Kept {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
    head: u64,
    rows: Arc<Rows>,
}

// Keep this process's logs parsed from now on: the lane's runner, whose step and sweep read the same logs every poll.
pub fn enable() {
    #[cfg(not(test))]
    ON.store(true, Ordering::Relaxed);
    #[cfg(test)]
    ON.with(|on| on.store(true, Ordering::Relaxed));
}

// Whether [`enable`] was called in this process.
#[must_use]
pub fn on() -> bool {
    #[cfg(not(test))]
    return ON.load(Ordering::Relaxed);
    #[cfg(test)]
    ON.with(|on| on.load(Ordering::Relaxed))
}

// The rows kept of the logs under `common` dropped, for a wait of minutes no reader of them runs beside: the next reading parses its
// file whole. A log some reader still holds stays kept, since dropping it here frees nothing and would cost a second copy.
pub fn release(common: &Path) {
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|file, k| !file.starts_with(common) || Arc::strong_count(&k.rows) > 1);
}

// The logs kept: the lane's and the pool's, each written only by appending (`lane_log::write::append`; the task crate's
// `builder_tree` pool-log writer, `append(true)`), which the step and the sweep read every poll. Any other file is read whole as
// ever, so a file some writer rewrites in place is never read stale.
pub const KEPT_LOGS: [&str; 2] = [l7r_base::names::LANE_LOG, l7r_base::names::POOL_LOG];

// Whether `file` is read through the kept rows: the switch on and `file` one of [`KEPT_LOGS`] by its name.
fn kept_here(file: &Path) -> bool {
    on() && file
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| KEPT_LOGS.contains(&n))
}

// `file`'s objects in order, shared and not copied: while on, the kept rows (copied only where the file has an unended last line,
// or where an append meets another reader still holding them); while off, the whole file parsed. Empty for a missing file.
#[must_use]
pub fn rows(file: &Path) -> Arc<Rows> {
    if !kept_here(file) {
        return Arc::new(Rows {
            values: super::parse_lines(&std::fs::read_to_string(file).unwrap_or_default()),
            texts: Vec::new(),
        });
    }
    let (rows, unended) = read(file);
    if unended.values.is_empty() {
        return rows;
    }
    let mut all = Rows::clone(&rows);
    all.values.extend(unended.values);
    all.texts.extend(unended.texts);
    Arc::new(all)
}

// While on, [`super::lines_of`]'s reading of `file`: its objects in order, copied out of the kept rows; None while off.
pub(super) fn lines(file: &Path) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let (rows, unended) = read(file);
        let mut out = Vec::with_capacity(rows.len() + unended.len());
        out.extend_from_slice(&rows);
        out.extend(unended.values);
        out
    })
}

// While on, [`super::lines_with`]'s reading of `file`: the objects whose line holds one of `tokens`; None while off.
pub(super) fn lines_holding(file: &Path, tokens: &[&str]) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let (rows, unended) = read(file);
        let mut out = rows.holding(tokens);
        out.extend(unended.holding(tokens));
        out
    })
}

// `file`'s kept rows brought up to its end, and the rows of its unended last line (none or one): only the bytes past the kept
// offset read, or the whole file where it was rewritten or never read.
fn read(file: &Path) -> (Arc<Rows>, Rows) {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let opened = File::open(file).and_then(|f| f.metadata().map(|m| (f, m)));
    let Ok((mut f, meta)) = opened else {
        kept.remove(file);
        return (Arc::default(), Rows::default());
    };
    let same = |k: &Kept| {
        k.dev == meta.dev()
            && k.ino == meta.ino()
            && k.len <= meta.len()
            && tail_of(&f, k.len) == k.tail
            && tail_of(&f, k.len.min(HEAD)) == k.head
    };
    let entry = match kept.remove(file).filter(same) {
        Some(k) => k,
        None => Kept {
            dev: meta.dev(),
            ino: meta.ino(),
            len: 0,
            tail: 0,
            head: 0,
            rows: Arc::default(),
        },
    };
    let mut appended = Vec::new();
    let _ = f
        .seek(SeekFrom::Start(entry.len))
        .and_then(|_| f.read_to_end(&mut appended));
    // GUARD_EDIT_OK: 477 T733 - a byte no UTF-8 holds reads as the whole-file read reads it: no line, nothing kept
    let Ok(appended) = String::from_utf8(appended) else {
        return (Arc::default(), Rows::default());
    };
    let whole = memchr::memrchr(b'\n', appended.as_bytes()).map_or(0, |i| i + 1);
    let (ended, unended) = appended.split_at(whole);
    let mut entry = entry;
    if !ended.is_empty() {
        Arc::make_mut(&mut entry.rows).extend(ended);
        entry.len += whole as u64;
        entry.tail = tail_of(&f, entry.len);
        entry.head = tail_of(&f, entry.len.min(HEAD));
    }
    let rows = Arc::clone(&entry.rows);
    kept.insert(file.to_path_buf(), entry);
    (rows, Rows::parse(unended))
}

#[cfg(test)]
mod tests;
