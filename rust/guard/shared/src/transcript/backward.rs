//! A TRANSCRIPT READ FROM ITS END (477 T288): a session's lines, last first, until its reader has what it asks. WHY: the coordinator's
//! transcript was 765 MB on 2026-12-09, and a plain pass over it took 0.7 to 3.5 s (`grep -c`, load 40) - three Stop guards each read
//! it whole for what its last turn, or an agent's last word, holds (pair-hooks 1.6-6.6 s, finished-run-hooks 1.5-22 s, wakeup-hooks
//! 0.7-2.6 s a Stop), against the GM's bar of "a fraction of a second in total" a hook (477 request.md, 2026-12-09).
// GUARD_EDIT_OK: 477 T288 - a reader for the Stop guards' transcript reads, no decision changed

use std::fs::File;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::path::Path;

/// The bytes read a step, as `escalation_hooks::backward` reads them; a knob unmeasured at its own size, any size reading the same lines.
/// PROCESS: GUESS - it serves the GM's bar of "a fraction of a second in total" a hook (477 request.md), which no ident holds yet
const CHUNK: u64 = 1 << 20;

/// `path`'s lines, last first and each without its newline (an empty one skipped), handed to `visit` until it answers true; the bytes
/// read from the end, which the callers' tests hold under the file's size.
///
/// # Errors
/// The file cannot be opened, or a read of it fails.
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

// GUARD_EDIT_OK: 477 T323 - the backward readers' floor, shared by the pool-idle lane-wait reading and the owed dispatch's
/// Whether `line` is an assistant's record stamped before `since` (`YYYY-MM-DDTHH:MM:SS`, a trailing `Z` or fraction past it
/// ignored): where a backward reader stops. An assistant's record alone, which is written when it is said - a queued notice can be
/// written after a later record, stamped with its enqueue (477 T299).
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
