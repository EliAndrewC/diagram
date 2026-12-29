// A log followed as it grows: a reader's [`Mark`] in it, past which the next reading reads. The rows a runner keeps ([`super::tail`]) and the
// wait's own lines (the lane_watch crate's `wake/seen.rs`) follow their logs by it, so a poll costs what the log grew by.
//
// A rewritten file is read afresh. A file of another device or inode, one shorter than the mark, or one whose first 64 bytes, or the 64
// before the mark, hash otherwise is read again from its start. A last line with no `\n` yet (a writer mid-line) is given apart and never
// passed, so its whole line is read once it ends. A rewrite that keeps the inode, grows the file and leaves both runs of 64 bytes alike is
// read as an append, as the index of `karo_base::kept_file` reads one.

use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use karo_base::kept_file::tail_of;

// The bytes at a file's start whose hash, with that of the bytes before the mark (`TAIL` of `karo_base::kept_file`), tells an append from a
// rewrite. GUESS: a knob, as `TAIL` is.
// PROCESS: GUESS
const HEAD: u64 = 64;

// The bytes read a step, so that the first reading of a log of tens of megabytes never holds its whole text. GUESS: a knob, as
// `transcript::grown`'s step is.
// PROCESS: GUESS
const CHUNK: u64 = 1 << 20;

// How far a file was read: its identity, the offset, and the hashes of the bytes before it and of the first [`HEAD`] bytes. The default is
// a file never read.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mark {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
    head: u64,
}

impl Mark {
    // `file`'s complete lines past the mark, each handed to `each` in order, the mark moved past them; the text of its unended last line,
    // "" where it has none. `each` is given None first where the file is read from its start: what was made of it before is void. None for a
    // missing file, and for one with bytes that are not UTF-8, whatever `each` was given: such a log has no line, as a whole-file read of
    // it has none, and the next reading is from its start.
    pub fn follow(&mut self, file: &Path, each: &mut dyn FnMut(Option<&str>)) -> Option<String> {
        let mut now = *self;
        *self = Self::default();
        let mut f = File::open(file).ok()?;
        let meta = f.metadata().ok()?;
        let same = now.dev == meta.dev()
            && now.ino == meta.ino()
            && now.len <= meta.len()
            && tail_of(&f, now.len) == now.tail
            && tail_of(&f, now.len.min(HEAD)) == now.head;
        if !same {
            now = Self {
                dev: meta.dev(),
                ino: meta.ino(),
                ..Self::default()
            };
            each(None);
        }
        let from = now.len;
        f.seek(SeekFrom::Start(from)).ok()?;
        let mut held = Vec::new();
        while f.by_ref().take(CHUNK).read_to_end(&mut held).ok()? > 0 {
            let ended = memchr::memrchr(b'\n', &held).map_or(0, |i| i + 1);
            for line in std::str::from_utf8(&held[..ended]).ok()?.lines() {
                each(Some(line));
            }
            held.drain(..ended);
            now.len += ended as u64;
        }
        let unended = String::from_utf8(held).ok()?;
        if !same || now.len != from {
            now.tail = tail_of(&f, now.len);
            now.head = tail_of(&f, now.len.min(HEAD));
        }
        *self = now;
        Some(unended)
    }
}

#[cfg(test)]
mod tests;
