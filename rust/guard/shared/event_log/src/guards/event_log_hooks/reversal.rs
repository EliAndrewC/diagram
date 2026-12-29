// The reversal tripwire's read of a feature's log: whether an Edit puts back text that an earlier Edit of the same file replaced (A
// -> B -> A). It is asked before every Edit, and the log runs to tens of megabytes, so the ways it is read are about time; none of
// them may miss a reversal.
//
// A line is searched as text before it is parsed, since parsing every line took a third of a second of each Edit's hook. The search
// must pass every line that the parse would keep. JSON can spell one string in several ways (a quote as `\"` or as an escape by
// number), which the parse reads as equal and a search does not. So the tripwire searches only for words that every writer spells
// in one way, the Edit tool's name and then the event's ([`index`]). The full read, which is built for the tests, searches for the
// path too, but only for one with a single spelling: printable ASCII with no quote and no backslash ([`needle`]).
//
// The log is read as bytes, [`CHUNK`] at a time, and only its whole lines are searched: one large buffer for the whole file is what
// costs, several times the same bytes read in chunks. A line that is not UTF-8 is passed over alone.
//
// Even so the read grows with the log, so [`index`] keeps the log's Edit lines beside it. The reader makes that index and no writer
// does, because a line that a writer failed to add would be a missed reversal. An index that is not true of its log is built again
// by the same scan, so a stale one costs time and never a line.

use std::io::{ErrorKind, Read};
use std::path::Path;

use memchr::memmem::Finder;
use serde_json::Value;

use super::truthy;

// The Edit tool's name as a line's JSON holds it, whatever the writer puts around the colon.
pub(super) const EDIT: &str = "\"Edit\"";

// GUESS knob: the bytes read from the log at a time. Sizes from 64 KiB to 1 MiB read a 44 MB log in the same time, 10.7 to 17.2 ms,
// against 33 to 59 ms for the whole file at once; any size reads the same lines.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
const CHUNK: usize = 256 * 1024;

// The full read, which screens each line of the whole log and parses what is left, is what the tests hold the index's answer to. It
// is built for them alone.

// The text every log line naming `path` holds, where the path has one JSON spelling; None where it may have several.
#[cfg(test)]
fn needle(path: &Value) -> Option<String> {
    let plain = |b: u8| (0x20..0x7f).contains(&b) && b != b'"' && b != b'\\';
    path.as_str()
        .filter(|p| p.bytes().all(plain))
        .map(|p| format!("\"{p}\""))
}

// Whether a log line could be an Edit of the path whose [`needle`] this is: the screen, before any parse.
#[cfg(test)]
fn candidate(line: &str, needle: Option<&str>) -> bool {
    line.contains(EDIT) && needle.is_none_or(|n| line.contains(n))
}

// What a read of the log keeps: the `old` digest of each earlier Edit of the path, and how many lines were parsed to find them.
#[cfg(test)]
struct Kept<'a> {
    path: &'a Value,
    needle: Option<String>,
    olds: Vec<Value>,
    parsed: usize,
}

#[cfg(test)]
impl Kept<'_> {
    // One line of the log: decoded, screened and, if it passes, parsed.
    fn line(&mut self, bytes: &[u8]) {
        let Ok(l) = std::str::from_utf8(bytes) else {
            return;
        };
        if !candidate(l, self.needle.as_deref()) {
            return;
        }
        self.parsed += 1;
        let Ok(e) = serde_json::from_str::<Value>(l.trim()) else {
            return;
        };
        if e.get("ev") == Some(&Value::from("PreToolUse"))
            && e.get("tool") == Some(&Value::from("Edit"))
            && e.get("path") == Some(self.path)
        {
            self.olds.push(e.get("old").cloned().unwrap_or(Value::Null));
        }
    }
}

// Each line of `text` that holds `key` handed to `on` once, with `whole` passed on; `text` begins at a line's start. The callback
// is a `dyn`, so that this is one function and not one for each caller's closure, each of which coverage would judge apart.
fn lines(key: &Finder, text: &[u8], whole: bool, on: &mut dyn FnMut(&[u8], bool)) {
    let mut done = 0;
    // memmem's free function, because the check for regex scans that can fail takes a method's `find_iter` for one, and this search
    // cannot fail
    for at in memchr::memmem::find_iter(text, key.needle()) {
        if at >= done {
            let start = memchr::memrchr(b'\n', &text[..at]).map_or(0, |i| i + 1);
            done = memchr::memchr(b'\n', &text[at..]).map_or(text.len(), |i| at + i);
            on(&text[start..done], whole);
        }
    }
}

// What a [`scan`] read: the bytes of its whole lines (each ended by a newline), and whether it read to the end without failing.
pub(super) struct Scanned {
    pub(super) whole: u64,
    pub(super) to_end: bool,
}

// The log read `chunk` bytes at a time: each line that holds `key` handed to `on` once, with whether a newline ends it. A last line
// with none, to which a writer may still be adding, is handed over with `false`. A read that fails ends the scan with the whole
// lines read so far.
pub(super) fn scan(
    mut log: impl Read,
    key: &Finder,
    chunk: usize,
    mut on: impl FnMut(&[u8], bool),
) -> Scanned {
    let mut buf: Vec<u8> = Vec::new();
    let mut whole = 0;
    loop {
        let held = buf.len();
        buf.resize(held + chunk, 0);
        let read = log.read(&mut buf[held..]);
        buf.truncate(held + *read.as_ref().unwrap_or(&0));
        match read {
            Ok(0) => {
                lines(key, &buf, false, &mut on);
                return Scanned {
                    whole,
                    to_end: true,
                };
            }
            Ok(_) => {
                // the new bytes' last newline ends the whole lines held; what follows it waits for the next chunk
                if let Some(end) = memchr::memrchr(b'\n', &buf[held..]) {
                    lines(key, &buf[..held + end], true, &mut on);
                    buf.drain(..=held + end);
                    whole += (held + end + 1) as u64;
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => {
                return Scanned {
                    whole,
                    to_end: false,
                }
            }
        }
    }
}

// The `old` digest of each earlier Edit of `path`, from a log read `chunk` bytes at a time, and how many lines were parsed to find
// them: the full read. A read that fails ends it with what its whole lines held.
#[cfg(test)]
fn replaced(log: impl Read, path: &Value, chunk: usize) -> (Vec<Value>, usize) {
    let mut kept = Kept {
        path,
        needle: needle(path),
        olds: Vec::new(),
        parsed: 0,
    };
    // the rarer text of the two a candidate holds: the path's where it has one spelling, else the tool's
    let key = Finder::new(kept.needle.as_deref().unwrap_or(EDIT).as_bytes()).into_owned();
    scan(log, &key, chunk, |l, _| kept.line(l));
    (kept.olds, kept.parsed)
}

// Whether an Edit of `path` puts back text that an earlier Edit of that file replaced, by the log's index ([`index`]).
pub(super) fn reversal(log: &Path, path: &Value, old: &Value, new: &Value) -> bool {
    truthy(new)
        && new != old
        && std::fs::File::open(log).is_ok_and(|f| index::olds(&f, log, path, CHUNK).contains(new))
}

// Whether some check has dispatched rounds on `path`'s subject (a page's `q:NNNN`, a pop-up's `modal:<kind>/<name>`) in the clone's
// check state. Those rounds are what `make arbiter-bundle` puts before the arbiter who rules on a reversal. A file with none, such
// as a builder's own code, owes the arbiter nothing: its bundle would be refused as empty, and the reversal would hold its author's
// dispatches with nothing that could rule on it.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
pub(super) fn has_rounds(root: &Path, path: &str) -> bool {
    let subject = karo_check_rounds::checks::rounds::subject_of_path(path);
    let state = karo_check_rounds::checks::state_path(&root.to_string_lossy())
        .map_or(Value::Null, |p| {
            karo_check_rounds::checks::store::load_all(&p)
        });
    let on = |d: &Value| {
        d.get("subjects")
            .and_then(Value::as_array)
            .is_some_and(|s| s.iter().any(|x| x.as_str() == Some(&subject)))
    };
    !subject.is_empty()
        && state
            .get("dispatches")
            .and_then(Value::as_object)
            .is_some_and(|m| m.values().any(on))
}

mod index;

#[cfg(test)]
mod tests;
