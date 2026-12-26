// A transcript's facts kept by its growth: a session's transcript is append-only, so a reading that folds its lines in order into a few
// facts keeps them, with the offset folded to, and each later reading folds only the bytes appended since. Without this, a guard that
// runs at every Stop would read hundreds of megabytes each time, even from the end.
//
// The facts are kept in the session's own directory beside its transcript (`<session>/`, where its `subagents` are), and only where that
// directory stands: a reading of a transcript with none (an agent's own) keeps its facts for the process alone. Within a process they
// are kept in memory too, so that several readings in one Stop read the kept file once.
//
// A transcript that was rewritten (another inode, shorter than the kept offset, or its last kept bytes changed) is read afresh, as it is
// where the kept file is missing, torn or foreign. A last line with no `\n` yet is folded into the answer and never kept, so its whole
// line is folded once it ends.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::kept_file::fnv;
use crate::kept_file::tail_of;

// The bytes folded a step, so that the whole first reading of a transcript of hundreds of megabytes is never held at once.
// As `transcript::backward`'s step, its size is unmeasured.
// PROCESS: STOP_HOOKS_TIME_BUDGET.other_hook_asked_why
const CHUNK: usize = 1 << 20;

// The facts a reading folds and keeps: written as lines and read back from them.
pub trait Kept: Clone + Default + 'static {
    // The facts as lines, each ended by `\n`, none of them `end` and none empty.
    fn save(&self, out: &mut String);
    // The facts from the lines [`Kept::save`] wrote, or None for a line it never writes.
    fn load(lines: &[&str]) -> Option<Self>;
}

// The transcript's identity and the offset folded to, with the hash of the bytes before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Head {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
}

// What one reading keeps: the head and the facts at it.
struct Entry<F> {
    head: Head,
    facts: F,
}

thread_local! {
    // Each kept file's facts as this process last folded them, by the kept file's path, or by one made from the transcript's where none
    // is kept.
    // PROCESS: NONE (a process's own memory of what it read)
    static MEMO: RefCell<HashMap<PathBuf, Box<dyn Any>>> = RefCell::new(HashMap::new());
}

// Where `transcript`'s facts named `name` are kept: in its session's directory, or None where there is no such directory.
#[must_use]
pub fn kept_at(transcript: &Path, name: &str) -> Option<PathBuf> {
    let dir = transcript.with_extension("");
    dir.is_dir().then(|| dir.join(format!("l7r-kept-{name}")))
}

// The stamp of a reading's `parts` (its version, and anything its facts depend on): a kept file of another stamp is foreign.
#[must_use]
pub fn stamp(parts: &[&str]) -> String {
    format!("{:016x}", fnv(parts.join("\n").as_bytes()))
}

// `answer` asked of the facts `step` folds from `transcript`'s lines in order (each without its `\n`, an empty one passed), the
// facts kept at `kept` (see [`kept_at`]) under `stamp` and folded over only the bytes appended since; and the bytes folded.
//
// # Errors
// The transcript cannot be opened, or a read of it fails.
pub fn folded<F: Kept, R>(
    transcript: &Path,
    kept: Option<&Path>,
    stamp: &str,
    step: &mut dyn FnMut(&mut F, &[u8]),
    answer: impl FnOnce(&F) -> R,
) -> io::Result<(R, u64)> {
    let memo_key = kept.map_or_else(
        || transcript.with_extension(format!("memo-{stamp}")),
        Path::to_path_buf,
    );
    let memo = MEMO
        .with_borrow_mut(|m| m.remove(&memo_key))
        .and_then(|b| b.downcast::<Entry<F>>().ok())
        .map(|b| *b);
    let mut lines = |f: &mut F, block: &[u8]| {
        for raw in block.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            step(f, raw);
        }
    };
    let (entry, carry, read) = grown(transcript, (kept, stamp), memo, &mut lines)?;
    let out = if carry.is_empty() {
        answer(&entry.facts)
    } else {
        let mut now = entry.facts.clone();
        lines(&mut now, &carry);
        answer(&now)
    };
    MEMO.with_borrow_mut(|m| m.insert(memo_key, Box::new(entry)));
    Ok((out, read))
}

// [`folded`] for a reader of many transcripts, each once: nothing is held in memory after the call, the facts are given whole, and
// `step` takes a block of whole lines at a time, the `\n` between them left in, so that a search passes over a block and not a line.
//
// # Errors
// The transcript cannot be opened, or a read of it fails.
pub fn folded_once<F: Kept>(
    transcript: &Path,
    kept: Option<&Path>,
    stamp: &str,
    step: &mut dyn FnMut(&mut F, &[u8]),
) -> io::Result<(F, u64)> {
    let (mut entry, carry, read) = grown(transcript, (kept, stamp), None, step)?;
    if !carry.is_empty() {
        step(&mut entry.facts, &carry);
    }
    Ok((entry.facts, read))
}

// The facts of `transcript` folded to its last whole line, from `memo`, else from those kept, else afresh, and kept again where they
// grew; the bytes after that line; and the bytes read.
fn grown<F: Kept>(
    transcript: &Path,
    (kept, stamp): (Option<&Path>, &str),
    memo: Option<Entry<F>>,
    step: &mut dyn FnMut(&mut F, &[u8]),
) -> io::Result<(Entry<F>, Vec<u8>, u64)> {
    let mut file = File::open(transcript)?;
    let meta = file.metadata()?;
    let valid = |e: &Entry<F>| {
        let h = &e.head;
        h.dev == meta.dev()
            && h.ino == meta.ino()
            && h.len <= meta.len()
            && tail_of(&file, h.len) == h.tail
    };
    let held = memo
        .filter(valid)
        .or_else(|| kept.and_then(|k| read_kept::<F>(k, stamp)).filter(valid));
    let mut write = held.is_none();
    let mut entry = held.unwrap_or_else(|| Entry {
        head: Head {
            dev: meta.dev(),
            ino: meta.ino(),
            ..Head::default()
        },
        facts: F::default(),
    });
    file.seek(SeekFrom::Start(entry.head.len))?;
    let (mut carry, mut chunk, mut read) = (Vec::new(), vec![0; CHUNK], 0u64);
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        read += n as u64;
        carry.extend_from_slice(&chunk[..n]);
        let Some(last) = memchr::memrchr(b'\n', &carry) else {
            continue;
        };
        step(&mut entry.facts, &carry[..last]);
        entry.head.len += last as u64 + 1;
        carry.drain(..=last);
        write = true;
    }
    if write {
        entry.head.tail = tail_of(&file, entry.head.len);
        if let Some(k) = kept {
            write_kept(k, stamp, &entry);
        }
    }
    Ok((entry, carry, read))
}

// The entry kept at `at` if it is whole and of `stamp`: a first line `<stamp> <dev> <ino> <len> <tail>`, the facts' lines, and a
// last line `end`.
fn read_kept<F: Kept>(at: &Path, stamp: &str) -> Option<Entry<F>> {
    let text = std::fs::read_to_string(at).ok()?;
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.pop()? != "end" {
        return None;
    }
    let mut head = lines.first()?.split(' ');
    if head.next()? != stamp {
        return None;
    }
    let mut num = || head.next()?.parse::<u64>().ok();
    let (dev, ino, len, tail) = (num()?, num()?, num()?, num()?);
    Some(Entry {
        head: Head {
            dev,
            ino,
            len,
            tail,
        },
        facts: F::load(&lines[1..])?,
    })
}

// `entry` kept at `at` in one step, so a reader never meets a torn file; a write that fails keeps nothing,
// and the next process folds the transcript afresh.
fn write_kept<F: Kept>(at: &Path, stamp: &str, entry: &Entry<F>) {
    let Head {
        dev,
        ino,
        len,
        tail,
    } = entry.head;
    let mut text = format!("{stamp} {dev} {ino} {len} {tail}\n");
    entry.facts.save(&mut text);
    text.push_str("end\n");
    let _ = l7r_os::file_swap::put(at, text.as_bytes());
}

// A search for `what`, built once a fold: a fold tests a line with it before reading the line as text, so a line naming nothing the fold
// reads costs no UTF-8 check and no searcher built again. The first fold of a long transcript tests every line.
#[must_use]
pub fn finder(what: &[u8]) -> memchr::memmem::Finder<'_> {
    memchr::memmem::Finder::new(what)
}

// Forget this thread's memory of every kept file: the next reading reads the kept files, as a new process does (a test's seam).
#[cfg(any(test, feature = "test-env"))]
pub fn forget() {
    MEMO.with_borrow_mut(HashMap::clear);
}

#[cfg(test)]
mod tests;
