// A LOG'S LINES KEPT BY ITS GROWTH (477 T371; the GM 2026-12-10, 477 request.md: "an index that we consult ... check only the
// still open features and new features since the last time"): the lane's log and the pool's are append-only, so which of their
// lines a reader can read is kept at `<common>/l7r-cache/kept-<log>-<tokens>.idx` - each such line's byte span and the offset
// scanned to - and each reading scans only the bytes appended since, then parses the kept lines alone. WHY: after 477 T356 a
// pool-idle Stop with a tree free still parsed both logs whole (6.0 MB and 3.4 MB; `lane_log::objects` 460M of a 2.19G-instruction
// Stop, callgrind 2026-12-10), though about 40% of their bytes (`owed`, `moved`, `knob`, `rebuilt`, `prewarm`, `lane`, `release`
// lines) are read by no reader of the Stop.
//
// A REWRITE IS READ AFRESH: a log of another inode, shorter than its kept offset, or whose last kept bytes changed is scanned from
// its start, as is a missing, torn or foreign index, and a token set of another stamp keeps an index of its own. A last line with
// no `\n` yet (a writer mid-line) is scanned each reading and never kept, so its whole line is read once it ends.
// GUARD_EDIT_OK: 477 T371 - a slow guard: a new operation, the logs' kept lines folded over their appended bytes

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::{Path, PathBuf};

use serde_json::Value;

// The kept index's directory under the git common directory.
pub const CACHE: &str = "l7r-cache";

// The bytes before the kept offset whose hash tells an appended log from a rewritten one (a GUESS knob, 477 T371: a rewrite that
// keeps the length, the inode and these bytes alike is read as grown).
// PROCESS: GUESS
const TAIL: u64 = 64;

// The index's format: a change to it, or to what a span means, reads every kept index as foreign.
const VERSION: &str = "kept-1";

#[cfg(test)]
thread_local! {
    // The bytes [`lines_kept`] scanned for tokens on this thread (a test build's count).
    // PROCESS: NONE (a test build's counter)
    pub(crate) static SCANNED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

// What is kept of one log: its identity, the offset scanned to, the hash of the bytes before it and the kept lines' spans.
#[derive(Debug, Default, PartialEq)]
struct Index {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
    spans: Vec<(u64, u64)>,
}

// The lines of `file` holding one of `tokens` (as [`super::lines_with`] keeps them), parsed in order; the index of them kept under
// `common`'s [`CACHE`] and folded over only the bytes appended since. None for a missing file.
#[must_use]
pub fn lines_kept(file: &Path, common: &Path, tokens: &[&str]) -> Vec<Value> {
    #[cfg(test)]
    super::PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    if let Some(kept) = super::tail::lines_holding(file, tokens) {
        return kept; // GUARD_EDIT_OK: 477 T733 - while the tail reader is on, its kept rows serve, no index read or written
    }
    let opened = File::open(file).and_then(|f| f.metadata().map(|m| (f, m)));
    let Ok((mut f, meta)) = opened else {
        return Vec::new();
    };
    let stamp = stamp(tokens);
    let at = index_path(file, common, &stamp);
    let old = read_index(&at, &stamp)
        .filter(|i| i.dev == meta.dev() && i.ino == meta.ino() && i.len <= meta.len())
        .filter(|i| tail_of(&f, i.len) == i.tail);
    let fresh = old.is_none();
    let mut index = old.unwrap_or_else(|| Index {
        dev: meta.dev(),
        ino: meta.ino(),
        ..Index::default()
    });
    let grown = index.len;
    let mut appended = Vec::new();
    let _ = f
        .seek(SeekFrom::Start(index.len))
        .and_then(|_| f.read_to_end(&mut appended));
    #[cfg(test)]
    SCANNED.set(SCANNED.get() + appended.len() as u64);
    // the complete lines appended are kept; an unended last one is read now and scanned again next time
    let whole = memchr::memrchr(b'\n', &appended).map_or(0, |i| i + 1);
    let (ended, unended) = appended.split_at(whole);
    index
        .spans
        .extend(spans(ended, tokens).map(|(s, e)| (grown + s as u64, grown + e as u64)));
    index.len = grown + whole as u64;
    if fresh || index.len != grown {
        index.tail = tail_of(&f, index.len);
        write_index(&at, &stamp, &index);
    }
    let mut text = Vec::new();
    for (s, e) in merged(&index.spans) {
        let mut part = vec![0; usize::try_from(e - s).unwrap_or_default()];
        if f.read_exact_at(&mut part, s).is_ok() {
            text.extend_from_slice(&part);
        }
    }
    for (s, e) in spans(unended, tokens) {
        text.extend_from_slice(&unended[s..e]);
    }
    super::parse_lines(&String::from_utf8_lossy(&text))
}

// GUARD_EDIT_OK: 477 T377 - a slow guard: a reader's facts folded over the log's appended lines, kept beside the line index
// A READER'S FACTS FOLDED BY THE LOG'S GROWTH (477 T377): the state `S` that `fold` makes of `file`'s lines holding one of
// `tokens`, in order, kept at `<common>/l7r-cache/fold-<log>-<name>-<stamp>.json` with the offset folded to and each reading
// folding only the complete lines appended since. A rewrite is folded afresh from the log's start, as [`lines_kept`] reads one; a
// kept state that does not parse (a torn file, or `S` of another shape: `name` carries its version) is folded afresh too. An
// unended last line is folded into the state returned and never kept, so it is folded once more when it ends. The default state
// for a missing file.
pub fn folded<S>(
    file: &Path,
    common: &Path,
    name: &str,
    tokens: &[&str],
    fold: impl Fn(&mut S, &Value),
) -> S
where
    S: Default + serde::Serialize + serde::de::DeserializeOwned,
{
    let opened = File::open(file).and_then(|f| f.metadata().map(|m| (f, m)));
    let Ok((mut f, meta)) = opened else {
        return S::default();
    };
    let stamp = stamp(tokens);
    let log = file.file_name().unwrap_or_default().to_string_lossy();
    let at = common
        .join(CACHE)
        .join(format!("fold-{log}-{name}-{stamp}.json"));
    let old = std::fs::read(&at)
        .ok()
        .and_then(|b| serde_json::from_slice::<Folded<S>>(&b).ok())
        .filter(|k| k.dev == meta.dev() && k.ino == meta.ino() && k.len <= meta.len())
        .filter(|k| tail_of(&f, k.len) == k.tail);
    let fresh = old.is_none();
    let mut kept = old.unwrap_or_else(|| Folded {
        dev: meta.dev(),
        ino: meta.ino(),
        len: 0,
        tail: 0,
        state: S::default(),
    });
    let mut appended = Vec::new();
    let _ = f
        .seek(SeekFrom::Start(kept.len))
        .and_then(|_| f.read_to_end(&mut appended));
    #[cfg(test)]
    SCANNED.set(SCANNED.get() + appended.len() as u64);
    let whole = memchr::memrchr(b'\n', &appended).map_or(0, |i| i + 1);
    let (ended, unended) = appended.split_at(whole);
    let each = |bytes: &[u8], state: &mut S| {
        for (s, e) in spans(bytes, tokens) {
            match serde_json::from_slice::<Value>(&bytes[s..e]) {
                Ok(v) if v.is_object() => fold(state, &v),
                _ => {}
            }
        }
    };
    each(ended, &mut kept.state);
    if fresh || whole > 0 {
        kept.len += whole as u64;
        kept.tail = tail_of(&f, kept.len);
        if let Ok(text) = serde_json::to_vec(&kept) {
            write_atomic(&at, &text);
        }
    }
    let mut state = kept.state;
    each(unended, &mut state);
    state
}

// What [`folded`] keeps of one log: its identity, the offset folded to, the hash of the bytes before it and the state.
#[derive(serde::Serialize, serde::Deserialize)]
struct Folded<S> {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
    state: S,
}

// The stamp of `tokens` under [`VERSION`]: an index kept for other tokens is another file.
fn stamp(tokens: &[&str]) -> String {
    format!(
        "{:016x}",
        fnv(format!("{VERSION}\n{}", tokens.join("\n")).as_bytes())
    )
}

// Where `file`'s index for `stamp` is kept.
fn index_path(file: &Path, common: &Path, stamp: &str) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    common.join(CACHE).join(format!("kept-{name}-{stamp}.idx"))
}

// The spans of `bytes`' lines (each to one past its `\n`) holding one of `tokens`, in order.
fn spans<'a>(bytes: &'a [u8], tokens: &[&str]) -> impl Iterator<Item = (usize, usize)> + 'a {
    let mut ends: Vec<usize> = memchr::memchr_iter(b'\n', bytes).map(|i| i + 1).collect();
    if ends.last().is_none_or(|e| *e != bytes.len()) && !bytes.is_empty() {
        ends.push(bytes.len());
    }
    let mut keep = vec![false; ends.len()];
    for t in tokens {
        for at in memchr::memmem::find_iter(bytes, t) {
            keep[ends.partition_point(|e| *e <= at)] = true;
        }
    }
    let starts = std::iter::once(0).chain(ends.clone());
    starts
        .zip(ends)
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(span, _)| span)
}

// `spans` with each run of touching spans made one, so a run is one read.
fn merged(spans: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut out: Vec<(u64, u64)> = Vec::new();
    for &(s, e) in spans {
        match out.last_mut() {
            Some(last) if last.1 == s => last.1 = e,
            _ => out.push((s, e)),
        }
    }
    out
}

// The hash of the [`TAIL`] bytes of `f` before `len` (0 where they cannot be read); `transcript::grown` tells a rewrite so too.
// GUARD_EDIT_OK: 477 T373 - a slow guard: the rewrite test and its hash shared with the transcript's kept facts, unchanged
pub(crate) fn tail_of(f: &File, len: u64) -> u64 {
    let from = len.saturating_sub(TAIL);
    let mut bytes = vec![0; usize::try_from(len - from).unwrap_or_default()];
    f.read_exact_at(&mut bytes, from)
        .map_or(0, |()| fnv(&bytes))
}

// FNV-1a over `bytes`.
pub(crate) fn fnv(bytes: &[u8]) -> u64 {
    // GUARD_EDIT_OK: 477 T373 - shared with transcript::grown's stamp
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

// The index at `at` if it is whole and of `stamp`: a first line `<stamp> <dev> <ino> <len> <tail>`, then a line `<start> <end>`
// a span, and a last line `end`.
fn read_index(at: &Path, stamp: &str) -> Option<Index> {
    let text = std::fs::read_to_string(at).ok()?;
    let mut lines = text.lines();
    let mut head = lines.next()?.split(' ');
    if head.next()? != stamp {
        return None;
    }
    let mut num = || head.next()?.parse::<u64>().ok();
    let (dev, ino, len, tail) = (num()?, num()?, num()?, num()?);
    let mut spans = Vec::new();
    for l in lines {
        if l == "end" {
            return Some(Index {
                dev,
                ino,
                len,
                tail,
                spans,
            });
        }
        let (s, e) = l.split_once(' ')?;
        spans.push((s.parse().ok()?, e.parse().ok()?));
    }
    None
}

// `index` kept at `at` through a scratch file and a rename, so a reader never meets a torn file; a write that fails keeps nothing,
// and the next reading scans the log afresh.
fn write_index(at: &Path, stamp: &str, index: &Index) {
    use std::fmt::Write as _;
    let mut text = format!(
        "{stamp} {} {} {} {}\n",
        index.dev, index.ino, index.len, index.tail
    );
    for (s, e) in &index.spans {
        let _ = writeln!(text, "{s} {e}");
    }
    text.push_str("end\n");
    write_atomic(at, text.as_bytes()); // GUARD_EDIT_OK: 477 T377 - shared with the folds
}

// `bytes` written at `at` through a scratch file and a rename, so a reader never meets a torn file; a write that fails keeps
// nothing.
fn write_atomic(at: &Path, bytes: &[u8]) {
    let scratch = at.with_extension(format!("{}.tmp", std::process::id()));
    let _ = at
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&scratch, bytes))
        .and_then(|()| std::fs::rename(&scratch, at));
}

#[cfg(test)]
mod tests;
