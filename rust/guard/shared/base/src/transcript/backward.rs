// A transcript read from its end: a session's lines, last first, until its reader has what it asks. A long session's transcript is
// hundreds of megabytes, and a pass over the whole of it takes seconds, where a hook has a fraction of a second; what a Stop guard asks
// - the last turn, an agent's last word - stands near the end.

use std::fs::File;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::path::Path;

// The bytes read a step. Any size reads the same lines, and this one is unmeasured.
// PROCESS: GUESS - it serves the bar of a fraction of a second in total for a hook, which no ident holds yet
const CHUNK: u64 = 1 << 20;

// `path`'s lines, last first and each without its newline (an empty one skipped), handed to `visit` until it answers true; the bytes
// read from the end, which the callers' tests hold under the file's size.
//
// # Errors
// The file cannot be opened, or a read of it fails.
pub fn lines(path: &Path, visit: &mut dyn FnMut(&[u8]) -> bool) -> io::Result<u64> {
    let mut file = File::open(path)?;
    let size = file.seek(SeekFrom::End(0))?;
    let mut pos = size;
    let mut tail: Vec<u8> = Vec::new();
    while pos > 0 {
        let step = CHUNK.min(pos);
        pos -= step;
        file.seek(SeekFrom::Start(pos))?;
        let mut piece = vec![0; usize::try_from(step).unwrap_or(0)];
        file.read_exact(&mut piece)?;
        piece.append(&mut tail);
        // the piece's first part may be a line's end, its start in the step before: kept for it, unless the file starts here
        let first = (pos > 0).then(|| {
            piece
                .iter()
                .position(|b| *b == b'\n')
                .unwrap_or(piece.len())
        });
        let start = first.map_or(0, |i| (i + 1).min(piece.len()));
        for raw in piece[start..].split(|b| *b == b'\n').rev() {
            if !raw.is_empty() && visit(raw) {
                return Ok(size - pos);
            }
        }
        piece.truncate(first.unwrap_or(0));
        tail = piece;
    }
    Ok(size)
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
