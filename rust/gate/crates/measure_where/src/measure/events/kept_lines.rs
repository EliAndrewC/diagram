// An event log's lines as the reports read them, kept from one report to the next. A log is only ever appended to, so a later report reads
// the kept lines and the bytes added since.
//
// WHY. Every report read every log from its first byte, 1,059 MB in 116 logs (2026-12-25), whatever its window: 29 of the 194 s of processor
// time of a week's report (docs/process/audits/task-time-memory.md).
//
// The lines are kept in blocks of about a megabyte of the log, each with its least and greatest time, and a block wholly outside the
// window is passed over. The lines themselves are far out of time order (539,277 stood over an hour behind an earlier one of their log), so
// no block's end says where the next one starts. A block's lines are packed as an [`Event`] is, their keys and shared texts numbered by the
// block's own tables, and take this process's numbers as they are read.
//
// They stand at `<common>/karo-cache/lines-<log>-<stamp>.kept`, the log being `<common>/karo-events/<log>.jsonl`; a log elsewhere is read whole and
// keeps nothing. The stamp is of the source that decides a kept line ([`SOURCES`]). Builds of two stamps keep their lines apart, and a third's
// takes the place of the one written longest ago.
//
// A log that was rewritten (another inode, shorter, or its last kept bytes changed) is read afresh, and one with a damaged block afresh
// from there. A last line with no `\n` yet is read and never kept.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::{FileExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use karo_base::kept_file::{fnv, tail_of, CACHE};
use karo_base::transcript::grown;
use karo_text::py_text::strip;
use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::{Map, Value};

use super::packed::{self, Fields};
use super::{field, Event, Raised, ASIDE};

// How much of a log one block holds. GUESS, a knob: smaller ones are passed over more often, and repeat more texts.
// PROCESS: NONE
const BLOCK: u64 = 1 << 20;

// The fields no report reads, left out as a line is read: the names of the tests that a part of a crate's run was held to, `only`
// (`rustc/only.rs`, 343 MB of the 640 MB of lines that nine days of logs held, 2026-12-25), the crates a build reached beside its own,
// `wide`, and the files a call wrote, `writes`. The readers of the last two parse the logs themselves.
// PROCESS: NONE
const UNREAD: [&str; 3] = ["only", "wide", "writes"];

// The source of what decides a kept line and how it is written. A time is packed only where its text comes back exactly, so the calendar
// it is read by needs no stamp.
// PROCESS: NONE
const SOURCES: [&str; 2] = [include_str!("kept_lines.rs"), include_str!("packed.rs")];

// PROCESS: NONE
static STAMP: LazyLock<String> = LazyLock::new(|| grown::stamp(&SOURCES));

// How much of a time a block's head holds; a log's times are 20 or 24 bytes long.
// PROCESS: NONE
const TIME: usize = 32;
// The bytes of a block's head: four numbers and two times.
// PROCESS: NONE
const HEAD: usize = 4 * 8 + 2 * TIME;
// The bytes before the first block: the log's device and inode.
// PROCESS: NONE
const FIRST: usize = 2 * 8;

// What stands before a block's bytes.
#[derive(Clone, Debug, PartialEq)]
struct Head {
    // The bytes of the block, and their hash.
    size: u64,
    sum: u64,
    // Where in the log its lines end, and the hash of the log's bytes before that place.
    to: u64,
    tail: u64,
    // The least and the greatest time of its lines, filled with zeros. Of a longer time the least is cut, which is no greater, and the
    // greatest ends in a byte that no text holds.
    least: [u8; TIME],
    most: [u8; TIME],
}

impl Head {
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD);
        for n in [self.size, self.sum, self.to, self.tail] {
            out.extend_from_slice(&n.to_le_bytes());
        }
        out.extend_from_slice(&self.least);
        out.extend_from_slice(&self.most);
        out
    }

    fn of(bytes: &[u8; HEAD]) -> Self {
        let mut time = [[0; TIME]; 2];
        time[0].copy_from_slice(&bytes[4 * 8..4 * 8 + TIME]);
        time[1].copy_from_slice(&bytes[4 * 8 + TIME..]);
        Self {
            size: number(bytes, 0),
            sum: number(bytes, 1),
            to: number(bytes, 2),
            tail: number(bytes, 3),
            least: time[0],
            most: time[1],
        }
    }

    // Whether every line of the block is outside the window, by the comparison of texts that the reports cut a line by.
    fn outside(&self, (since, until): (&str, &str)) -> bool {
        let text = |t: &[u8; TIME]| t.iter().position(|b| *b == 0).unwrap_or(TIME);
        &self.most[..text(&self.most)] < since.as_bytes()
            || (!until.is_empty() && &self.least[..text(&self.least)] > until.as_bytes())
    }
}

// The `i`th number of `bytes`.
fn number(bytes: &[u8], i: usize) -> u64 {
    let mut n = [0; 8];
    n.copy_from_slice(&bytes[i * 8..(i + 1) * 8]);
    u64::from_le_bytes(n)
}

// Texts numbered in the order they first came.
#[derive(Default)]
struct Names {
    all: Vec<String>,
    at: HashMap<String, u64>,
}

impl Names {
    fn number(&mut self, text: &str) -> u64 {
        if let Some(n) = self.at.get(text) {
            return *n;
        }
        let n = self.all.len() as u64;
        self.all.push(text.to_owned());
        self.at.insert(text.to_owned(), n);
        n
    }

    fn save(&self, out: &mut Vec<u8>) {
        packed::put(out, self.all.len() as u64);
        for t in &self.all {
            packed::put(out, t.len() as u64);
            out.extend_from_slice(t.as_bytes());
        }
    }
}

// A log line's fields but for the [`UNREAD`] ones, which are scanned and never built.
struct Read(Map<String, Value>);

struct ReadVisitor;

impl<'de> Visitor<'de> for ReadVisitor {
    type Value = Read;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Read, A::Error> {
        let mut out = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if UNREAD.contains(&key.as_str()) {
                map.next_value::<IgnoredAny>()?;
            } else {
                out.insert(key, map.next_value()?);
            }
        }
        Ok(Read(out))
    }
}

impl<'de> Deserialize<'de> for Read {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(ReadVisitor)
    }
}

// A block being made of a log's lines.
#[derive(Default)]
struct Block {
    keys: Names,
    texts: Names,
    lines: Vec<u8>,
    // The least and the greatest time.
    span: Option<(String, String)>,
}

impl Block {
    // Adds the lines of `raw`: invalid UTF-8 is replaced, and a `\r` ends a line as a `\n` does. A line that is no JSON is passed over, and
    // so is one that names no time or no event, which no report takes.
    //
    // # Errors
    //
    // A line is JSON and no object.
    fn add(&mut self, raw: &[u8]) -> Result<(), Raised> {
        for l in String::from_utf8_lossy(raw).split('\r').map(strip) {
            if !l.starts_with('{') {
                if !l.is_empty() && serde_json::from_str::<IgnoredAny>(l).is_ok() {
                    return Err("AttributeError: an event log line is no object".to_owned());
                }
                continue;
            }
            let Ok(Read(fields)) = serde_json::from_str(l) else {
                continue;
            };
            let t = field(&fields, "t");
            if t.is_empty() || field(&fields, "ev").is_empty() {
                continue;
            }
            let (keys, texts) = (&mut self.keys, &mut self.texts);
            let line = packed::packed(&fields, &mut |k| keys.number(k), &mut |x| texts.number(x));
            packed::put(&mut self.lines, line.len() as u64);
            self.lines.extend_from_slice(&line);
            self.span = Some(match self.span.take() {
                None => (t.clone(), t),
                Some((a, b)) if t < a => (t, b),
                Some((a, b)) if t > b => (a, t),
                Some(both) => both,
            });
        }
        Ok(())
    }

    // The block's bytes: its keys, its shared texts, and its lines, each after its length.
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.keys.save(&mut out);
        self.texts.save(&mut out);
        out.extend_from_slice(&self.lines);
        out
    }

    // The head of `body`, this block's bytes, its lines ending at `to` in `log`.
    fn head(&self, body: &[u8], log: &File, to: u64) -> Head {
        let (a, b) = self.span.clone().unwrap_or_default();
        let time = |t: &str| {
            let mut out = [0; TIME];
            let n = t.len().min(TIME);
            out[..n].copy_from_slice(&t.as_bytes()[..n]);
            out
        };
        let mut most = time(&b);
        if b.len() > TIME {
            most[TIME - 1] = 0xff;
        }
        Head {
            size: body.len() as u64,
            sum: fnv(body),
            to,
            tail: tail_of(log, to),
            least: time(&a),
            most,
        }
    }
}

// The lines a report asks for.
#[derive(Clone, Copy)]
pub struct Cut<'a> {
    // Those inside [since, until], each an empty text where that end is open.
    pub window: (&'a str, &'a str),
    // The end of the stream, where the window's is later: past it only the lines of the [`ASIDE`] kinds are given.
    pub stream_until: &'a str,
}

// Each line of a block's bytes that `cut` asks for given to `each`. A text is written to this process's table only once such a line names it.
fn give(
    body: &[u8],
    cut: Cut,
    each: &mut dyn FnMut(Event) -> Result<(), Raised>,
) -> Result<(), Raised> {
    let mut at = Fields::of(body);
    let mut names = || -> Vec<&str> {
        let n = at.number();
        (0..n)
            .map(|_| std::str::from_utf8(at.slice()).unwrap_or_default())
            .collect()
    };
    let (keys, texts) = (names(), names());
    let key = |name: &str| keys.iter().position(|k| *k == name).unwrap_or_default() as u64;
    let (time, kind) = (key("t"), key("ev"));
    let keys: Vec<u64> = keys.into_iter().map(packed::key).collect();
    let mut ours: Vec<Option<u64>> = vec![None; texts.len()];
    while !at.done() {
        let line = at.slice();
        let past = |t: &str, end: &str| !end.is_empty() && t > end;
        let aside =
            || packed::shared_in(line, kind).is_some_and(|n| ASIDE.contains(&texts[n as usize]));
        let (since, until) = cut.window;
        let out = |t: String| {
            t.as_str() < since || past(&t, until) || (past(&t, cut.stream_until) && !aside())
        };
        if packed::time_in(line, time).is_some_and(out) {
            continue;
        }
        each(packed::renumbered(
            line,
            &mut |k| keys[k as usize],
            &mut |n| *ours[n as usize].get_or_insert_with(|| packed::shared(texts[n as usize])),
        ))?;
    }
    Ok(())
}

// Where the lines of `log` are kept; none for a log that is not in an `karo-events` directory.
fn kept_at(log: &Path) -> Option<PathBuf> {
    let dir = log.parent().filter(|d| d.ends_with("karo-events"))?;
    let name = format!("lines-{}-{}.kept", log.file_stem()?.to_str()?, *STAMP);
    Some(dir.with_file_name(CACHE).join(name))
}

// The kept lines of a log: the file, and each block's head and where its bytes start.
struct Old {
    file: File,
    blocks: Vec<(Head, u64)>,
}

impl Old {
    // Those kept at `at` of `log`, where they are its own: the file is of this inode, and the log still holds what was kept.
    fn open(at: &Path, log: &File) -> Option<Self> {
        let (file, meta) = (File::open(at).ok()?, log.metadata().ok()?);
        let size = file.metadata().ok()?.len();
        let mut first = [0; FIRST];
        file.read_exact_at(&mut first, 0).ok()?;
        if (number(&first, 0), number(&first, 1)) != (meta.dev(), meta.ino()) {
            return None;
        }
        let (mut blocks, mut from) = (Vec::new(), FIRST as u64);
        let mut head = [0; HEAD];
        while file.read_exact_at(&mut head, from).is_ok() {
            let h = Head::of(&head);
            let body = from + HEAD as u64;
            // a file cut short, or no head at all
            let Some(end) = body.checked_add(h.size).filter(|e| *e <= size) else {
                break;
            };
            blocks.push((h, body));
            from = end;
        }
        let last = &blocks.last()?.0;
        (last.to <= meta.len() && tail_of(log, last.to) == last.tail)
            .then_some(Self { file, blocks })
    }

    // The bytes of block `i`, where they are whole.
    fn body(&self, i: usize) -> Option<Vec<u8>> {
        let (h, at) = &self.blocks[i];
        let mut out = vec![0; usize::try_from(h.size).ok()?];
        self.file.read_exact_at(&mut out, *at).ok()?;
        (fnv(&out) == h.sum).then_some(out)
    }

    // Where in the log the first `n` blocks end.
    fn to(&self, n: usize) -> u64 {
        n.checked_sub(1).map_or(0, |i| self.blocks[i].0.to)
    }

    // Where in the file the first `n` blocks end.
    fn end(&self, n: usize) -> u64 {
        n.checked_sub(1)
            .map_or(FIRST as u64, |i| self.blocks[i].1 + self.blocks[i].0.size)
    }
}

// The next lines, about [`BLOCK`] bytes of them; none at the log's end.
fn next_lines(log: &mut impl BufRead) -> std::io::Result<Vec<u8>> {
    let mut raw = Vec::new();
    while (raw.len() as u64) < BLOCK && log.read_until(b'\n', &mut raw)? > 0 {}
    Ok(raw)
}

// The block of the lines `raw`, and its bytes.
fn block_of(raw: &[u8]) -> Result<(Block, Vec<u8>), Raised> {
    let mut block = Block::default();
    for l in raw.split(|b| *b == b'\n') {
        block.add(l)?;
    }
    let body = block.bytes();
    Ok((block, body))
}

// A log's kept file being written anew, beside the one it takes the place of: the blocks that stay are copied from file to file, and each
// new one is written as it is made, so that no more than one block is held. Nothing is told of a write that fails: the file is not put in
// place, and the next report reads the log again.
struct Keeping<'a> {
    at: &'a Path,
    // The blocks that stay, the first so many bytes of the file there was.
    stay: Option<(&'a File, u64)>,
    // The log's device and inode.
    log: [u64; 2],
    // Where it is written, and the file once there is a block to write.
    new: PathBuf,
    file: Option<std::io::Result<File>>,
}

impl<'a> Keeping<'a> {
    fn new(at: &'a Path, stay: Option<(&'a File, u64)>, log: [u64; 2]) -> Self {
        Self {
            at,
            stay,
            log,
            new: at.with_extension(format!("{}.tmp", std::process::id())),
            file: None,
        }
    }

    // The new file, up to the end of the blocks that stay.
    fn begun(&self) -> std::io::Result<File> {
        if let Some(dir) = self.at.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = File::create(&self.new)?;
        if let Some((old, n)) = self.stay {
            let copied = std::io::copy(&mut old.take(n), &mut file)?;
            // a file without some of them would pass for the whole
            return (copied == n)
                .then_some(file)
                .ok_or_else(|| ErrorKind::UnexpectedEof.into());
        }
        file.write_all(&self.log.map(u64::to_le_bytes).concat())?;
        Ok(file)
    }

    fn put(&mut self, head: &Head, body: &[u8]) {
        let file = self.file.take().unwrap_or_else(|| self.begun());
        self.file = Some(file.and_then(|mut f| {
            f.write_all(&head.bytes())?;
            f.write_all(body)?;
            Ok(f)
        }));
    }

    // Puts the file in its place, where it was written whole.
    fn done(&self) {
        if let Some(Ok(_)) = &self.file {
            let first = !self.at.exists();
            // A rename over a file that is there waits for the disk (`karo_os::file_swap`), so the old one goes first. A report that comes
            // in between finds none, and reads the log.
            let _ = std::fs::remove_file(self.at);
            let _ = std::fs::rename(&self.new, self.at);
            if first {
                clear_others(self.at);
            }
        }
    }
}

impl Drop for Keeping<'_> {
    // What a failure left of it.
    fn drop(&mut self) {
        if self.file.is_some() {
            let _ = std::fs::remove_file(&self.new);
        }
    }
}

// Takes away the lines of the log kept at `at` under every other stamp but the one written last.
fn clear_others(at: &Path) {
    let Some(dir) = at.parent() else { return };
    let name = at.to_string_lossy();
    // the name up to its stamp
    let log = &name[..name.len() - STAMP.len() - ".kept".len()];
    let mut others: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p != at && p.to_string_lossy().len() == name.len())
        .filter(|p| p.to_string_lossy().starts_with(log))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    others.sort();
    others.pop();
    for (_, p) in others {
        let _ = std::fs::remove_file(p);
    }
}

// The lines that `lines` reads of `log` from `from` on, a block at a time: each block's bytes given to `give`, and with its head to `keep`.
// The place in the log where the reading ended.
fn added(
    lines: &mut impl BufRead,
    (log, from): (&File, u64),
    keep: &mut dyn FnMut(&Head, &[u8]),
    give: &mut dyn FnMut(&[u8]) -> Result<(), Raised>,
) -> Result<u64, Raised> {
    let mut to = from;
    loop {
        let raw = next_lines(lines).map_err(|e| format!("OSError: an event log: {e}"))?;
        let ended = raw.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        let (whole, begun) = raw.split_at(ended);
        to += raw.len() as u64;
        if !whole.is_empty() {
            let (block, body) = block_of(whole)?;
            give(&body)?;
            keep(&block.head(&body, log, to - begun.len() as u64), &body);
        }
        // A last line with no end is read now and never kept. The reading ends there, since the rest of the line may be written meanwhile
        // and would read as a line of its own.
        if !begun.is_empty() {
            give(&block_of(begun)?.1)?;
        }
        if raw.is_empty() || !begun.is_empty() {
            return Ok(to);
        }
    }
}

// Each line of the event log at `path` that names a time and an event and that `cut` asks for, given to `each` in the log's order; and how
// many bytes of the log were read for it. A line whose time is written in no usual way is given whatever it is, for the loader to rule on.
//
// # Errors
//
// The log cannot be read, a line of it is JSON and no object, or `each` raises an error.
pub fn read(
    path: &Path,
    cut: Cut,
    each: &mut dyn FnMut(Event) -> Result<(), Raised>,
) -> Result<u64, Raised> {
    let bad = |e: std::io::Error| format!("OSError: {}: {e}", path.display());
    let log = File::open(path).map_err(bad)?;
    let meta = log.metadata().map_err(bad)?;
    let at = kept_at(path);
    let old = at.as_deref().and_then(|at| Old::open(at, &log));
    let mut good = 0;
    if let Some(old) = &old {
        let mut all = old.blocks.len();
        // a last block that is not full is made again with the bytes added, so that a log read often is not kept in crumbs
        if meta.len() > old.to(all) && old.to(all) - old.to(all - 1) < BLOCK {
            all -= 1;
        }
        while good < all {
            if !old.blocks[good].0.outside(cut.window) {
                let Some(body) = old.body(good) else {
                    break;
                };
                give(&body, cut, each)?;
            }
            good += 1;
        }
    }
    let from = old.as_ref().map_or(0, |o| o.to(good));
    if meta.len() == from {
        return Ok(0);
    }
    let mut lines = BufReader::new(&log);
    lines.seek(SeekFrom::Start(from)).map_err(bad)?;
    let stay = old
        .as_ref()
        .filter(|_| good > 0)
        .map(|o| (&o.file, o.end(good)));
    let mut kept = at
        .as_deref()
        .map(|at| Keeping::new(at, stay, [meta.dev(), meta.ino()]));
    let mut keep = |head: &Head, body: &[u8]| {
        if let Some(k) = &mut kept {
            k.put(head, body);
        }
    };
    let to = added(&mut lines, (&log, from), &mut keep, &mut |body| {
        give(body, cut, each)
    })?;
    if let Some(k) = &kept {
        k.done();
    }
    Ok(to - from)
}

#[cfg(test)]
mod tests;
