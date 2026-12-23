// The reversal tripwire's index of a feature's log: the path and `old` of every `PreToolUse` Edit line, kept beside the log, so
// that the tripwire reads the index and the log's end since it and not the whole log.
//
// The answer is the index's rows for the bytes it covers and the full read's scan ([`super::scan`]) of the rest, on one open file.
// The reader alone writes the index and no writer of the log keeps it in step, so an index that is stale, lost, torn or another
// log's costs a rebuild and never a line.
//
// What ties an index to its log: the log's device and inode, which a new file under the same name changes; the length it covers,
// which a log cut short falls below; and the first and last [`WINDOW`] bytes of what it covers, which a rewrite in place changes.
// Where any of these disagrees, or the header does not parse, or the body has the wrong length or number of rows, the index is
// rebuilt by a full scan.
//
// It cannot see a file with the same device and inode, at least as long, that differs only between those two windows; to see that
// it would have to read all that the index saves. No writer of the log makes such a file with other Edits in it: `write_line` and
// the merge in `scripts/state-sync.sh` append, and `make events-refile` replaces the file by a rename, where it either moves lines,
// which shifts the last window, or changes a line's task and never its `path` or `old`.
//
// It lives at `<events dir>/reversal/<feature>.idx`, in a directory of its own because some readers take every file beside the logs
// for a log: `scripts/state-sync.sh` would push an index and merge another clone's rows into it, and `measure::events::lines_of`
// would read it. Both pass over a directory.
//
// It is written on a rebuild, and when the log has grown more than [`STALE`] past what it covers. The write goes through a
// temporary file and a rename, so that a reader never meets half an index, and of two hooks that write at once either's index is
// whole and true of the log.

use std::fs::File;
use std::io::Read;
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use memchr::memmem::Finder;
use serde_json::Value;

use super::{scan, EDIT};

// The event that a kept line names, as its JSON holds it: the build's second screen, after [`EDIT`]. Both pass every line that the
// parse would keep, because each word is printable ASCII with no quote and no backslash, which a writer that escapes no more than
// JSON asks spells in one way, and every writer of a log does so. A line whose `ev` was spelled with a `\u` escape would be missed.
const PRE: &str = "\"PreToolUse\"";

// The index's first word and version: a file without them is no index of this form, and is rebuilt.
const MAGIC: &str = "l7r-reversal-index 1";

// GUESS knob: the bytes at each end of what the index covers that it keeps and checks against the log. 4 KiB holds the log's last
// 10 to 15 lines.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
const WINDOW: u64 = 4096;

// GUESS knob: how far the log may grow past the index before a hook rewrites it. Until then every call scans the growth, about 0.5
// ms a MB, so this sets that scan against a write of the index.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
const STALE: u64 = 1024 * 1024;

// GUESS knob: how old a temporary index file must be before a write removes it. A hook killed between [`store`]'s write and its
// rename leaves one that nothing else removes. A running writer's is seconds old at most, so an hour is far past any writer still
// alive.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
const SWEEP_AGE: std::time::Duration = std::time::Duration::from_secs(3600);

// The index of a log at `log`: `<its directory>/reversal/<its stem>.idx`; None for a path with no directory or name.
pub(super) fn index_path(log: &Path) -> Option<PathBuf> {
    let stem = log.file_stem()?.to_string_lossy();
    Some(log.parent()?.join("reversal").join(format!("{stem}.idx")))
}

// What ties an index to its log: the file's identity, the bytes it covers, and the bytes at each end of them.
#[derive(Debug, PartialEq)]
struct Tie {
    dev: u64,
    ino: u64,
    covered: u64,
    head: Vec<u8>,
    tail: Vec<u8>,
}

impl Tie {
    // The tie of the open log's first `covered` bytes as the log holds them now; None where a window cannot be read.
    fn of(log: &File, covered: u64) -> Option<Tie> {
        let m = log.metadata().ok()?;
        let n = covered.min(WINDOW);
        let at = |from: u64| -> Option<Vec<u8>> {
            let mut b = vec![0; usize::try_from(n).ok()?];
            log.read_exact_at(&mut b, from).ok()?;
            Some(b)
        };
        Some(Tie {
            dev: m.dev(),
            ino: m.ino(),
            covered,
            head: at(0)?,
            tail: at(covered - n)?,
        })
    }
}

// One row of the index: the path's JSON and the `old` digest's JSON (serde's compact text, which holds no raw tab or newline).
fn row(rows: &mut Vec<u8>, path: &Value, old: &Value) {
    rows.extend_from_slice(path.to_string().as_bytes());
    rows.push(b'\t');
    rows.extend_from_slice(old.to_string().as_bytes());
    rows.push(b'\n');
}

// Adds a log line's row where the full read would keep it for its path: valid UTF-8, a `PreToolUse` Edit with a `path` key, its
// `old` Null where it has none. This is [`super::Kept::line`]'s test, for every path at once. Answers whether the line was parsed,
// by which the tests count the build's parses. A `PostToolUse` Edit line lacks [`PRE`] and is dropped as text.
fn indexed(line: &[u8], rows: &mut Vec<u8>) -> bool {
    if memchr::memmem::find(line, PRE.as_bytes()).is_none() {
        return false;
    }
    let Ok(l) = std::str::from_utf8(line) else {
        return false;
    };
    if !l.contains(EDIT) {
        return false;
    }
    let Ok(e) = serde_json::from_str::<Value>(l.trim()) else {
        return true;
    };
    if e.get("ev") == Some(&Value::from("PreToolUse"))
        && e.get("tool") == Some(&Value::from("Edit"))
    {
        if let Some(p) = e.get("path") {
            row(rows, p, e.get("old").unwrap_or(&Value::Null));
        }
    }
    true
}

// The `old` of each row of `rows` whose path is `path`, in order: a string path compared as its one serialized spelling, any other
// parsed and compared as the full read compares it.
fn matching(rows: &[u8], path: &Value, out: &mut Vec<Value>) {
    let spelled = path.is_string().then(|| path.to_string());
    for r in rows.split(|&b| b == b'\n').filter(|r| !r.is_empty()) {
        let Some(tab) = memchr::memchr(b'\t', r) else {
            continue;
        };
        let (p, old) = (&r[..tab], &r[tab + 1..]);
        let hit = match &spelled {
            Some(s) => p == s.as_bytes(),
            None => serde_json::from_slice::<Value>(p).is_ok_and(|v| v == *path),
        };
        if hit {
            out.push(serde_json::from_slice(old).unwrap_or(Value::Null));
        }
    }
}

// The index's text: its header, the two windows and the rows.
fn encode(tie: &Tie, rows: &[u8]) -> Vec<u8> {
    let rows_n = memchr::memchr_iter(b'\n', rows).count();
    let mut out = format!(
        "{MAGIC} {} {} {} {} {} {} {rows_n}\n",
        tie.dev,
        tie.ino,
        tie.covered,
        tie.head.len(),
        tie.tail.len(),
        rows.len()
    )
    .into_bytes();
    out.extend_from_slice(&tie.head);
    out.extend_from_slice(&tie.tail);
    out.extend_from_slice(rows);
    out
}

// An index's tie and rows; None for any text [`encode`] did not write whole.
fn decode(text: &[u8]) -> Option<(Tie, &[u8])> {
    let nl = memchr::memchr(b'\n', text)?;
    let header = std::str::from_utf8(&text[..nl]).ok()?.strip_prefix(MAGIC)?;
    let n: Vec<u64> = header
        .split(' ')
        .skip(1)
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [dev, ino, covered, head, tail, len, rows_n] = n[..] else {
        return None;
    };
    let body = &text[nl + 1..];
    let (head, tail, len) = (
        usize::try_from(head).ok()?,
        usize::try_from(tail).ok()?,
        usize::try_from(len).ok()?,
    );
    if body.len() != head.checked_add(tail)?.checked_add(len)? {
        return None;
    }
    let rows = &body[head + tail..];
    if memchr::memchr_iter(b'\n', rows).count() as u64 != rows_n
        || rows.last().is_some_and(|&b| b != b'\n')
    {
        return None;
    }
    let tie = Tie {
        dev,
        ino,
        covered,
        head: body[..head].to_vec(),
        tail: body[head..head + tail].to_vec(),
    };
    Some((tie, rows))
}

// The index at `idx` where it is true of the open log: its tie the log's own now. None for no index, an unreadable or torn one, or
// one of another file or of bytes the log no longer holds.
fn load(idx: &Path, log: &File) -> Option<(u64, Vec<u8>)> {
    let text = std::fs::read(idx).ok()?;
    let (tie, rows) = decode(&text)?;
    let size = log.metadata().ok()?.len();
    (tie.covered <= size && Tie::of(log, tie.covered).as_ref() == Some(&tie))
        .then(|| (tie.covered, rows.to_vec()))
}

// The open log read from an offset by position, so the file's own offset is never moved.
struct From<'a> {
    log: &'a File,
    at: u64,
}

impl Read for From<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = self.log.read_at(out, self.at)?;
        self.at += n as u64;
        Ok(n)
    }
}

// Removes every index's temporary file in `dir`, `.<name>.idx.<pid>.<n>.tmp`, older than [`SWEEP_AGE`]. Every feature's are removed
// and not only those of the one being written, because a feature whose index is never written again would keep its own for good. A
// file of any other name, or one whose age cannot be read, is left.
fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.map_while(Result::ok) {
        let name = e.file_name();
        let name = name.to_string_lossy();
        let temp = name
            .strip_prefix('.')
            .and_then(|n| n.strip_suffix(".tmp"))
            .and_then(|n| n.rsplit_once(".idx."))
            .is_some_and(|(stem, n)| {
                !stem.is_empty()
                    && n.split_once('.').is_some_and(|(pid, seq)| {
                        [pid, seq]
                            .iter()
                            .all(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
                    })
            });
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > SWEEP_AGE);
        if temp && old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

// The index written over `idx` through a temporary file of this process's own and a rename; a failure leaves what was there.
fn store(idx: &Path, tie: &Tie, rows: &[u8]) {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let (Some(dir), Some(name)) = (idx.parent(), idx.file_name()) else {
        return;
    };
    let tmp = dir.join(format!(
        ".{}.{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    sweep(dir);
    let ok =
        std::fs::create_dir_all(dir).is_ok() && std::fs::write(&tmp, encode(tie, rows)).is_ok();
    if !(ok && std::fs::rename(&tmp, idx).is_ok()) {
        let _ = std::fs::remove_file(&tmp);
    }
}

// The `old` digest of each earlier Edit of `path` in the open log at `log`, in the log's order, the same as [`super::replaced`]
// gives. The bytes that the index covers are answered from it, and the rest scanned `chunk` bytes at a time. The index is rebuilt
// where it is not true of the log, and rewritten where the log has grown past it by more than [`STALE`].
pub(super) fn olds(log: &File, at: &Path, path: &Value, chunk: usize) -> Vec<Value> {
    let idx = index_path(at);
    let kept = idx.as_deref().and_then(|i| load(i, log));
    let fresh = kept.is_none();
    let (start, mut rows) = kept.unwrap_or_default();
    let mut partial = Vec::new();
    let key = Finder::new(EDIT.as_bytes());
    let tail = From { log, at: start };
    let read = scan(tail, &key, chunk, |l, whole| {
        indexed(l, if whole { &mut rows } else { &mut partial });
    });
    let covered = start + read.whole;
    if read.to_end && (fresh || read.whole > STALE) {
        if let (Some(i), Some(tie)) = (&idx, Tie::of(log, covered)) {
            store(i, &tie, &rows);
        }
    }
    let mut out = Vec::new();
    matching(&rows, path, &mut out);
    matching(&partial, path, &mut out);
    out
}

#[cfg(test)]
mod tests;
