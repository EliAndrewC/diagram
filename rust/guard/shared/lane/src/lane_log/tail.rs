// The logs read once, then only their appended bytes. A long-lived process that turns this on ([`enable`], which the lane's runners call at
// their start) keeps the lane's and the pool's logs ([`KEPT_LOGS`]) parsed in memory, with each file's identity and the offset read to.
// Each later reading, from any of its threads ([`super::lines_of`], [`super::lines_with`], [`super::kept::lines_kept`] or [`rows`]), reads
// and parses only the bytes appended since. A runner reads both logs many times a poll; whole reads kept more than a core busy, and cost
// more as the logs grew.
//
// It is off by default. A short-lived process (a guard, `make lane`) reads each log a few times and exits, so a kept copy beside the one
// its caller holds would only raise its peak memory; there every reading parses the whole file, but for a short log ([`whole`]).
//
// A rewritten file is read afresh. A file of another device or inode, one shorter than the kept offset, or one whose first 64 bytes, or the
// 64 before that offset, hash otherwise is parsed again from its start; a missing file drops what was kept. A last line with no `\n` yet (a
// writer mid-line) is parsed into that reading alone and never kept, so its whole line is read once it ends. A rewrite that keeps the
// inode, grows the file and leaves both runs of 64 bytes alike is read as an append, as the index of `l7r_base::kept_file` reads one.
//
// A hand-in's `built_on`, the commits its base held, is kept beside the rows and not in them ([`Built`]): those lists were 27 of the pool's
// log's 33 MB, each `done` line naming most of the commits the one before it named (2026-12-24). [`super::lines_of`] puts it back in the
// objects it copies; the token readers' objects come without it, and [`Rows::built_on`] gives it for a row of [`rows`]. A list
// may stand in a file of its own beside the pool's log instead ([`super::built`]), kept the same way.
//
// The kept rows are most of a runner's memory, so a runner about to wait minutes on a check, with nothing reading the logs meanwhile, drops
// them ([`release`]); its next reading parses the files whole once.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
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

// In this crate's test build the switch is the thread's own, so that a test which turns it on leaves alone the tests that run beside it.
#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's switch)
    static ON: AtomicBool = const { AtomicBool::new(false) };
}

// What is kept of each file read while on, by its path.
static KEPT: Mutex<BTreeMap<PathBuf, Kept>> = Mutex::new(BTreeMap::new());

// The bytes at a file's start whose hash, with that of the bytes before the kept offset (`TAIL` of `l7r_base::kept_file`), tells an append
// from a rewrite. GUESS: a knob, as `TAIL` is.
// PROCESS: GUESS
const HEAD: u64 = 64;

// A file's objects in order, each with its line's text (a [`super::lines_with`] token is matched on the text); a slice of the
// objects by `Deref`.
#[derive(Debug, Clone, Default)]
pub struct Rows {
    values: Vec<Value>,
    texts: Vec<Box<str>>,
    built: Built,
}

// The `built_on` lists taken out of the rows, by row: each commit's text once, and a list as its commits' numbers.
#[derive(Debug, Clone, Default)]
struct Built {
    of: HashMap<usize, Box<[u32]>>,
    names: Vec<Box<str>>,
    at: HashMap<Box<str>, u32>,
}

impl Built {
    // The list of the `done` line `v`, whose text is `line`, kept as row `row`'s and taken out of `v`: the text without it. None, and
    // nothing taken, for any other line, or a list of anything but commits.
    fn take(&mut self, row: usize, v: &mut Value, line: &str) -> Option<String> {
        let done = v
            .as_object_mut()
            .filter(|o| o.get("event").is_some_and(|e| e == "done"))?;
        let commit = |c: &Value| {
            let sha = c
                .as_str()
                .filter(|c| c.bytes().all(|b| b.is_ascii_hexdigit()));
            sha.map(Box::<str>::from)
        };
        let list: Vec<Box<str>> = done
            .get("built_on")?
            .as_array()?
            .iter()
            .map(commit)
            .collect::<Option<_>>()?;
        let (before, rest) = line.split_once("\"built_on\"")?;
        let (_, after) = rest.split_once(']')?;
        let text = format!("{before}\"built_on\":[]{after}");
        done.shift_remove("built_on");
        let ids = list.into_iter().map(|c| self.id(c)).collect();
        self.of.insert(row, ids);
        Some(text)
    }

    // The number of commit `c`, given it here where it has none.
    fn id(&mut self, c: Box<str>) -> u32 {
        let next = u32::try_from(self.names.len()).unwrap_or(u32::MAX);
        let names = &mut self.names;
        *self.at.entry(c).or_insert_with_key(|c| {
            names.push(c.clone());
            next
        })
    }

    // Row `row`'s list, where one was taken.
    fn of(&self, row: usize) -> Option<Vec<&str>> {
        let ids = self.of.get(&row)?.iter();
        Some(ids.map(|i| &*self.names[*i as usize]).collect())
    }
}

// Objects read some other way, as a test's are: each as it is, with no text.
impl From<Vec<Value>> for Rows {
    fn from(values: Vec<Value>) -> Self {
        Self {
            values,
            ..Self::default()
        }
    }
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
                self.push(v, line);
            }
        }
    }

    // The object `v` of the line `line` added, its `built_on` beside it ([`Built`]).
    fn push(&mut self, mut v: Value, line: &str) {
        let text = self.built.take(self.values.len(), &mut v, line);
        self.values.push(v);
        self.texts
            .push(text.map_or_else(|| line.into(), String::into_boxed_str));
    }

    // Row `row`'s object as its line has it, copied.
    fn object(&self, row: usize) -> Value {
        let mut v = self.values[row].clone();
        if let Some(list) = self.built.of(row) {
            v["built_on"] = list.into();
        }
        v
    }

    // The commits that row `row`, a hand-in's `done` line, says its base held (`built_on`); none for a line that names none.
    #[must_use]
    pub fn built_on(&self, row: usize) -> Vec<&str> {
        self.built.of(row).unwrap_or_else(|| {
            let list = self.values[row]["built_on"].as_array();
            list.into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect()
        })
    }

    // The numbers from `from` on of the rows whose line holds one of `tokens` (as [`super::lines_with`] keeps them), in order.
    fn holding(&self, tokens: &[&str], from: usize) -> Vec<usize> {
        let holds = |t: &str| tokens.iter().any(|k| t.contains(k));
        (from..self.texts.len())
            .filter(|i| holds(&self.texts[*i]))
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
    // By the tokens asked for: how many of the rows were searched, and those that hold one. A sweep asks the same few sets many times
    // over tens of megabytes, so only the rows added since are searched again; the sets are the readers' own constants, a few dozen.
    holding: HashMap<Vec<String>, (usize, Vec<usize>)>,
}

// Keeps this process's logs parsed from now on: for the lane's runners, whose steps and sweeps read the same logs every poll.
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

// The logs kept: the lane's and the pool's, which every poll reads and each writer only appends to. Any other file is read whole, so that
// one which a writer rewrites in place is never read stale.
// The hand-ins' lists stand third: a runner asks them at each poll that reads what a hand-in was built on.
pub const KEPT_LOGS: [&str; 3] = [
    l7r_base::names::LANE_LOG,
    l7r_base::names::POOL_LOG,
    l7r_base::names::POOL_BUILT,
];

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
        return whole(file);
    }
    let (rows, unended) = read(file);
    if unended.values.is_empty() {
        return rows;
    }
    let mut all = Rows::clone(&rows);
    all.push(unended.object(0), &unended.texts[0]);
    Arc::new(all)
}

// The most bytes of a log that [`whole`] keeps parsed: a log that [`super::parse_lines`] parses on one thread. A longer one, as a working
// clone's are, would hold megabytes for a process that reads it a few times.
// PROCESS: GUESS
const SHORT: usize = 2 * super::PART_BYTES;

thread_local! {
    // The last text [`whole`] read of each of [`KEPT_LOGS`], where it was a short one, and its rows.
    static LAST: RefCell<[(String, Arc<Rows>); 3]> = RefCell::default();
}

// While off, `file`'s objects in order, the file read whole at every call. A short log's rows are kept for the text they came from: the
// same text gives them again, and a text that begins with it has only the rest parsed. The text itself is compared, so a log rewritten
// in place is never read stale.
fn whole(file: &Path) -> Arc<Rows> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let log = KEPT_LOGS.iter().position(|n| file.ends_with(n));
    let Some(log) = log.filter(|_| text.len() < SHORT) else {
        return Arc::new(super::parse_lines(&text).into());
    };
    LAST.with_borrow_mut(|last| {
        let (was, rows) = &mut last[log];
        if *was != text {
            // an unended last line may have grown since, so its text is no start to add to
            if !(was.ends_with('\n') && text.starts_with(was.as_str())) {
                was.clear();
                *rows = Arc::default();
            }
            let added = super::parse_lines(&text[was.len()..]);
            Arc::make_mut(rows).values.extend(added);
            *was = text;
        }
        Arc::clone(rows)
    })
}

// While on, [`super::lines_of`]'s reading of `file`: its objects in order, copied out of the kept rows; None while off.
pub(super) fn lines(file: &Path) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let (rows, unended) = read(file);
        let mut out = Vec::with_capacity(rows.len() + unended.len());
        out.extend((0..rows.len()).map(|i| rows.object(i)));
        out.extend((0..unended.len()).map(|i| unended.object(i)));
        out
    })
}

// While on, [`super::lines_with`]'s reading of `file`: the objects whose line holds one of `tokens`, each `done`
// line's without its `built_on`, which no such reader asks for; None while off.
pub(super) fn lines_holding(file: &Path, tokens: &[&str]) -> Option<Vec<Value>> {
    kept_here(file).then(|| {
        let (rows, unended) = read(file);
        let at = held_rows(file, &rows, tokens);
        let mut out: Vec<Value> = at.into_iter().map(|i| rows[i].clone()).collect();
        let last = unended.holding(tokens, 0).into_iter();
        out.extend(last.map(|i| unended[i].clone()));
        out
    })
}

// The numbers of the rows of `rows`, just read of `file`, that hold one of `tokens`: from what is kept of them, only the rows added
// since searched, or all of `rows` searched where another thread's reading has replaced them meanwhile.
fn held_rows(file: &Path, rows: &Arc<Rows>, tokens: &[&str]) -> Vec<usize> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let entry = kept.get_mut(file).filter(|k| Arc::ptr_eq(&k.rows, rows));
    let Some(entry) = entry else {
        return rows.holding(tokens, 0);
    };
    let set = tokens.iter().map(|t| (*t).to_owned()).collect();
    let (searched, held) = entry.holding.entry(set).or_default();
    held.extend(rows.holding(tokens, *searched));
    *searched = rows.len();
    held.clone()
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
            holding: HashMap::new(),
        },
    };
    let mut appended = Vec::new();
    let _ = f
        .seek(SeekFrom::Start(entry.len))
        .and_then(|_| f.read_to_end(&mut appended));
    // bytes that are not UTF-8 read as the whole-file read reads them: no line, and nothing kept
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
