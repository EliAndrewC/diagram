// Whether the plan holds' file (`plan-holds.json`, `store::HOLDS`) holds one key, for two prefilters that run on every Bash call:
// record-edit-hooks asks whether `"plan_holds":` has a non-empty object after it, checks-hooks whether `"plan_snaps"` stands anywhere.
//
// The file is read [`CHUNK`] bytes at a time into one reused buffer and the key searched for in the bytes, so that the cost stays small
// however large the held texts grow: a file of a few megabytes, read whole into a string, took more than half of each hook's time. The
// whole file is searched, never a prefix, since the key's place moves with the size of what stands before it.
//
// The answer is the one a read of the whole file as text would give. A file with one bad byte anywhere holds nothing, since a caller told
// yes would load it as empty and could write that empty reading over it. So every byte read is checked to be UTF-8: a no may stop the
// read early, but a yes reads on to the end to check the rest.

use std::io::Read;
use std::path::Path;

use memchr::memmem::Finder;

// The bytes read at a time: a guess, small enough to stay in cache, large enough that the read calls are few.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.state_read_chunk
pub const CHUNK: usize = 64 * 1024;

// What is asked of the text after the key: its UTF-8 prefix as read so far and whether the read is at its end; None reads more.
pub type Decide = dyn Fn(&str, bool) -> Option<bool>;

// UTF-8 checked a piece at a time: the bytes of a character the last piece cut, held for the next.
#[derive(Default)]
struct Utf8 {
    open: Vec<u8>,
}

impl Utf8 {
    // Whether `bytes`, after what came before, can still be UTF-8.
    fn feed(&mut self, mut bytes: &[u8]) -> bool {
        while !self.open.is_empty() {
            let Some((&b, rest)) = bytes.split_first() else {
                return true;
            };
            self.open.push(b);
            bytes = rest;
            match std::str::from_utf8(&self.open) {
                Ok(_) => self.open.clear(),
                Err(e) if e.error_len().is_some() => return false,
                Err(_) => {}
            }
        }
        match std::str::from_utf8(bytes) {
            Ok(_) => true,
            Err(e) if e.error_len().is_some() => false,
            Err(e) => {
                self.open = bytes[e.valid_up_to()..].to_vec();
                true
            }
        }
    }
}

// Whether `r` is UTF-8, holds `needle` and `decide` says yes to the text after its first place; a read that fails is no.
pub fn after_first(r: &mut dyn Read, needle: &[u8], chunk: usize, decide: &Decide) -> bool {
    let finder = Finder::new(needle);
    let keep = needle.len().saturating_sub(1);
    let mut utf8 = Utf8::default();
    let mut buf: Vec<u8> = Vec::with_capacity(chunk + keep);
    loop {
        let Some(n) = more(r, &mut buf, chunk) else {
            return false;
        };
        if !utf8.feed(&buf[buf.len() - n..]) {
            return false;
        }
        if let Some(at) = finder.find(&buf) {
            let tail = buf.split_off(at + needle.len());
            return decided(r, tail, n < chunk, chunk, decide, &mut utf8);
        }
        if n < chunk {
            return false;
        }
        // The last `keep` bytes may open the key: a key cut by the chunk's edge is found whole on the next read.
        buf.drain(..buf.len() - keep.min(buf.len()));
    }
}

// Up to `chunk` more bytes appended to `buf`: how many, None where the read failed.
fn more(r: &mut dyn Read, buf: &mut Vec<u8>, chunk: usize) -> Option<usize> {
    r.take(chunk as u64).read_to_end(buf).ok()
}

// `decide` asked of the text after the key, reading on until it answers; a yes then reads to the end, checking the rest.
fn decided(
    r: &mut dyn Read,
    mut tail: Vec<u8>,
    mut end: bool,
    chunk: usize,
    decide: &Decide,
    utf8: &mut Utf8,
) -> bool {
    loop {
        let valid = std::str::from_utf8(&tail).map_or_else(|e| e.valid_up_to(), str::len);
        if let Some(v) = decide(std::str::from_utf8(&tail[..valid]).unwrap_or_default(), end) {
            return v
                && (if end {
                    utf8.open.is_empty()
                } else {
                    rest_utf8(r, tail, chunk, utf8)
                });
        }
        if end {
            return false;
        }
        let held = tail.len();
        let Some(n) = more(r, &mut tail, chunk) else {
            return false;
        };
        if !utf8.feed(&tail[held..]) {
            return false;
        }
        end = n < chunk;
    }
}

// Whether the rest of `r` is UTF-8, read through `buf`.
fn rest_utf8(r: &mut dyn Read, mut buf: Vec<u8>, chunk: usize, utf8: &mut Utf8) -> bool {
    loop {
        buf.clear();
        let Some(n) = more(r, &mut buf, chunk) else {
            return false;
        };
        if !utf8.feed(&buf) {
            return false;
        }
        if n < chunk {
            return utf8.open.is_empty();
        }
    }
}

// After `"plan_holds":`, a non-empty object; the key stays, empty, once the last hold has ended.
#[must_use]
pub fn held_after(rest: &str, end: bool) -> Option<bool> {
    let r = rest.trim_start();
    if r.is_empty() {
        return end.then_some(false);
    }
    let Some(inner) = r.strip_prefix('{') else {
        return Some(false);
    };
    let inner = inner.trim_start();
    if inner.is_empty() {
        return end.then_some(true);
    }
    Some(!inner.starts_with('}'))
}

// What the snapshot prefilter asks of the text after its key: nothing, the key alone answers.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a `Decide`, whose answer is an Option"
)]
fn found(_: &str, _: bool) -> Option<bool> {
    Some(true)
}

// Whether a plan review holds text in the holds' file at `path`: its first `"plan_holds":` a non-empty object.
#[must_use]
pub fn holds(path: &Path) -> bool {
    std::fs::File::open(path)
        .is_ok_and(|mut f| after_first(&mut f, b"\"plan_holds\":", CHUNK, &held_after))
}

// Whether the holds' file at `path` keeps a plan snapshot: `"plan_snaps"` anywhere in it.
#[must_use]
pub fn snaps(path: &Path) -> bool {
    std::fs::File::open(path)
        .is_ok_and(|mut f| after_first(&mut f, b"\"plan_snaps\"", CHUNK, &found))
}

#[cfg(test)]
mod tests;
