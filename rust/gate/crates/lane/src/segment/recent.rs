// The end of the lane's log, as much of it as the line reads. The log holds every line since the lane began, and all the line asks of its
// text is near the end: the newest snapshot, batch and take of main, and what was written since. Read whole, the text and the correctness
// tier's lines parsed out of it held over 50 MB at every refresh (2026-12-24).

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

// The least of the log's end read, in bytes. A GUESS, a knob: about eight days of the lane's lines, so that a change's first entry into a
// snapshot or a batch, which the line's `since` gives, stands in it; one that entered before reads as entered later.
// PROCESS: GUESS
pub(super) const LOG_END: u64 = 4 * 1024 * 1024;

// Whether `text` holds the newest line of each kind that the line asks for however old it is: the validation batch, which may stand open
// for as long as validation is off, the take of main, and promotion's snapshot.
fn enough(text: &str) -> bool {
    let batch = |l: &str| l.contains("\"event\":\"batch\"") && !l.contains("\"tier\":");
    text.contains("\"event\":\"take-main\"")
        && text.contains("\"event\":\"snapshot\"")
        && text.lines().any(batch)
}

// The whole lines of the last `least` bytes of `log`, or of twice as many and so on until they are [`enough`] or the whole file; nothing
// for a missing file.
pub(super) fn text(log: &Path, least: u64) -> String {
    let mut most = least;
    loop {
        let (text, whole) = end(log, most).unwrap_or((String::new(), true));
        if whole || enough(&text) {
            return text;
        }
        most *= 2;
    }
}

// The whole lines of the last `most` bytes of `log`, and whether they are the whole file.
fn end(log: &Path, most: u64) -> std::io::Result<(String, bool)> {
    let mut f = std::fs::File::open(log)?;
    let from = f.metadata()?.len().saturating_sub(most);
    f.seek(SeekFrom::Start(from))?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes)?;
    // a part begins inside a line, which is left out
    let start = if from == 0 {
        0
    } else {
        bytes
            .iter()
            .position(|b| *b == b'\n')
            .map_or(bytes.len(), |i| i + 1)
    };
    let text = String::from_utf8_lossy(&bytes[start..]).into_owned();
    Ok((text, from == 0))
}

#[cfg(test)]
mod tests;
