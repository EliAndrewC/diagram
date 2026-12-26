// A transcript read from its end: a session's lines, last first, until its reader has what it asks. A long session's transcript is
// hundreds of megabytes, and a pass over the whole of it takes seconds, where a hook has a fraction of a second; what a Stop guard asks
// - the last turn, an agent's last word - stands near the end.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

// The bytes read a step. Any size reads the same lines, and this one is unmeasured.
// PROCESS: STOP_HOOKS_TIME_BUDGET.other_hook_asked_why
const CHUNK: u64 = 1 << 20;

// `path`'s lines, last first and each without its newline (an empty one skipped), handed to `visit` until it answers true; the bytes
// read from the end, which the callers' tests hold under the file's size.
//
// # Errors
// The file cannot be opened, or a read of it fails.
pub fn lines(path: &Path, visit: &mut dyn FnMut(&[u8]) -> bool) -> io::Result<u64> {
    lines_of(File::open(path)?, CHUNK, u64::MAX, visit)
}

// [`lines`] of an open source read `chunk` bytes a step, no step begun once `most` bytes are read: a line whose start lies further back
// is not handed over. A long line's pieces are held apart and joined once, so its time grows with its length and not with the square
// of it: each byte is searched for a newline once and copied at most twice.
//
// # Errors
// A read or a seek of the source fails.
pub fn lines_of(
    mut from: impl Read + Seek,
    chunk: u64,
    most: u64,
    visit: &mut dyn FnMut(&[u8]) -> bool,
) -> io::Result<u64> {
    let size = from.seek(SeekFrom::End(0))?;
    let mut pos = size;
    // the line whose start is not read yet, its last piece first
    let mut held: Vec<Vec<u8>> = Vec::new();
    while pos > 0 && size - pos < most {
        let step = chunk.min(pos);
        pos -= step;
        from.seek(SeekFrom::Start(pos))?;
        let mut piece = vec![0; usize::try_from(step).unwrap_or(0)];
        from.read_exact(&mut piece)?;
        let mut end = piece.len();
        while let Some(i) = memchr::memrchr(b'\n', &piece[..end]) {
            if given(&mut held, &piece[i + 1..end], visit) {
                return Ok(size - pos);
            }
            end = i;
        }
        piece.truncate(end);
        held.push(piece);
    }
    if pos == 0 {
        given(&mut held, &[], visit);
    }
    Ok(size - pos)
}

// The line that opens with `first` and goes on in `held`'s pieces, joined, taken out of it and handed to `visit`: whether the reader has
// what it asks. An empty line is not handed over. One that lies whole in `first`, as nearly every line does, is handed over uncopied.
fn given(held: &mut Vec<Vec<u8>>, first: &[u8], visit: &mut dyn FnMut(&[u8]) -> bool) -> bool {
    if held.is_empty() {
        return !first.is_empty() && visit(first);
    }
    held.push(first.to_vec());
    held.reverse();
    let line = held.concat();
    held.clear();
    !line.is_empty() && visit(&line)
}

// Whether `line` is an assistant's record stamped before `since` (`YYYY-MM-DDTHH:MM:SS`, a trailing `Z` or fraction past it ignored):
// where a backward reader stops. Only an assistant's record counts, since it is written when it is said; a queued notice can be written
// after a later record, stamped with the time it was queued.
#[must_use]
pub fn said_before(line: &str, since: &str) -> bool {
    const STAMP: &str = r#""timestamp":""#;
    let since = since.get(..19).unwrap_or(since);
    line.contains(r#""type":"assistant""#)
        && line
            .find(STAMP)
            .and_then(|at| line.get(at + STAMP.len()..at + STAMP.len() + 19))
            .is_some_and(|stamp| stamp < since)
}

#[cfg(test)]
mod tests;
