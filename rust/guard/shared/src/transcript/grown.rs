//! A TRANSCRIPT'S FACTS KEPT BY ITS GROWTH (477 T373; the GM 2026-12-10, 477 request.md: "an index that we consult ... check only
//! the still open features and new features since the last time"): a session's transcript is append-only, so a reading that folds its
//! lines in order into a few facts keeps them, with the offset folded to, and each later reading folds only the bytes appended
//! since. WHY: after 477 T371 the pool-idle Stop with a tree free still read the coordinator's transcript backward every Stop - the
//! newest launches (`launched::newest` 347M) and each asked agent's last word (`set_down_hooks::last_words` 223M) of a
//! 1.93G-instruction Stop (callgrind 2026-12-10).
//!
//! The facts are kept in the session's own directory beside its transcript (`<session>/`, where `subagents` and the
//! `engine-freeze-settled` of 477 T303 live), and only where that directory stands: a reading of a transcript with none (an
//! agent's own) keeps its facts for the process alone. Within a process they are kept in memory too, so the Stop's several asks
//! read the kept file once. A rewrite is read afresh as `lane_log::kept` reads one (another inode, shorter than the kept offset, or
//! its last kept bytes changed), as is a missing, torn or foreign file; a last line with no `\n` yet is folded into the answer and
//! never kept, so its whole line is folded once it ends.
// GUARD_EDIT_OK: 477 T373 - a slow guard: a new operation, a transcript's facts folded over its appended bytes

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::lane_log::kept::{fnv, tail_of};

/// The bytes folded a step: the whole first reading of a 788 MB transcript is never held at once.
/// PROCESS: GUESS - as `transcript::backward`'s step, it serves the GM's bar of "a fraction of a second in total" a hook (477
/// request.md), which no ident holds yet
const CHUNK: usize = 1 << 20;

/// The facts a reading folds and keeps: written as lines and read back from them.
pub trait Kept: Clone + Default + 'static {
    /// The facts as lines, each ended by `\n`, none of them `end` and none empty.
    fn save(&self, out: &mut String);
    /// The facts from the lines [`Kept::save`] wrote, or None for a line it never writes.
    fn load(lines: &[&str]) -> Option<Self>;
}

/// The transcript's identity and the offset folded to, with the hash of the bytes before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Head {
    dev: u64,
    ino: u64,
    len: u64,
    tail: u64,
}

/// What one reading keeps: the head and the facts at it.
struct Entry<F> {
    head: Head,
    facts: F,
}

thread_local! {
    /// Each kept file's facts as this process last folded them, by the kept file's path.
    /// PROCESS: NONE (a process's own memory of what it read)
    static MEMO: RefCell<HashMap<PathBuf, Box<dyn Any>>> = RefCell::new(HashMap::new());
}

/// Where `transcript`'s facts named `name` are kept: in its session's directory, or None where that stands not.
#[must_use]
pub fn kept_at(transcript: &Path, name: &str) -> Option<PathBuf> {
    let dir = transcript.with_extension("");
    dir.is_dir().then(|| dir.join(format!("l7r-kept-{name}")))
}

/// The stamp of a reading's `parts` (its version, and anything its facts depend on): a kept file of another stamp is foreign.
#[must_use]
pub fn stamp(parts: &[&str]) -> String {
    format!("{:016x}", fnv(parts.join("\n").as_bytes()))
}

/// `answer` asked of the facts `step` folds from `transcript`'s lines in order (each without its `\n`, an empty one passed), the
/// facts kept at `kept` (see [`kept_at`]) under `stamp` and folded over only the bytes appended since; and the bytes folded.
///
/// # Errors
/// The transcript cannot be opened, or a read of it fails.
pub fn folded<F: Kept, R>(
    transcript: &Path,
    kept: Option<&Path>,
    stamp: &str,
    step: &mut dyn FnMut(&mut F, &[u8]),
    answer: impl FnOnce(&F) -> R,
) -> io::Result<(R, u64)> {
    let mut file = File::open(transcript)?;
    let meta = file.metadata()?;
    let valid = |h: &Head| {
        h.dev == meta.dev()
            && h.ino == meta.ino()
            && h.len <= meta.len()
            && tail_of(&file, h.len) == h.tail
    };
    let memo_key = kept.map_or_else(
        || transcript.with_extension(format!("memo-{stamp}")),
        Path::to_path_buf,
    );
    let memo = MEMO
        .with_borrow_mut(|m| m.remove(&memo_key))
        .and_then(|b| b.downcast::<Entry<F>>().ok())
        .map(|b| *b)
        .filter(|e| valid(&e.head));
    let (mut entry, mut write) = match memo {
        Some(e) => (e, false),
        None => match kept
            .and_then(|k| read_kept::<F>(k, stamp))
            .filter(|e| valid(&e.head))
        {
            Some(e) => (e, false),
            None => (
                Entry {
                    head: Head {
                        dev: meta.dev(),
                        ino: meta.ino(),
                        ..Head::default()
                    },
                    facts: F::default(),
                },
                true,
            ),
        },
    };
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
        for raw in carry[..last].split(|b| *b == b'\n') {
            if !raw.is_empty() {
                step(&mut entry.facts, raw);
            }
        }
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
    let out = if carry.is_empty() {
        answer(&entry.facts)
    } else {
        let mut now = entry.facts.clone();
        step(&mut now, &carry);
        answer(&now)
    };
    MEMO.with_borrow_mut(|m| m.insert(memo_key, Box::new(entry)));
    Ok((out, read))
}

/// The entry kept at `at` if it is whole and of `stamp`: a first line `<stamp> <dev> <ino> <len> <tail>`, the facts' lines, and a
/// last line `end`.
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

/// `entry` kept at `at` through a scratch file and a rename, so a reader never meets a torn file; a write that fails keeps nothing,
/// and the next process folds the transcript afresh.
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
    let scratch = at.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::write(&scratch, text).and_then(|()| std::fs::rename(&scratch, at));
}

/// A search for `what`, built once a fold: a fold's test of a line before it is read as text, so a line naming nothing it reads
/// costs no UTF-8 check and no searcher built again (the first fold of a 788 MB transcript tests every line).
#[must_use]
pub fn finder(what: &[u8]) -> memchr::memmem::Finder<'_> {
    memchr::memmem::Finder::new(what)
}

/// Forget this thread's memory of every kept file: the next reading reads the kept files, as a new process does (a test's seam).
#[cfg(test)]
pub fn forget() {
    MEMO.with_borrow_mut(HashMap::clear);
}

#[cfg(test)]
mod tests;
