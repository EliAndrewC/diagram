// Lines written to a file and read back one at a time, for a report too long to hold them. A week has about 900,000 lines, a third of the
// memory of `make task-time` (2026-12-25), and nearly every reader of them goes through them once, in order.
//
// [`Lines`] is what such a reader takes: a list in memory, or a [`Stored`] file. The packed bytes are written as they stand, so a stored
// line names its texts by their numbers in this process's own table: the file is read by the program that wrote it and by no other, and
// goes with the [`Stored`] that holds it.

use std::borrow::Cow;
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::os::unix::fs::FileExt as _;

use karo_os::tempdir::TempDir;

use super::{t_of, Event, Raised};

// How much of a file is read at once: one such block for each stretch that is merged. GUESS, a knob.
// PROCESS: NONE
const BLOCK: usize = 1 << 15;

// A stretch of a file: where it starts and ends.
pub type Stretch = (u64, u64);

// A file of lines being written.
pub struct Writing {
    dir: TempDir,
    file: BufWriter<File>,
    at: u64,
}

fn raised(e: &std::io::Error) -> Raised {
    format!("OSError: the report's own file of lines in the temporary directory: {e}")
}

impl Writing {
    // # Errors
    //
    // The temporary directory takes no file.
    pub fn new() -> Result<Self, Raised> {
        let dir = TempDir::new("lines");
        let file = File::options()
            .create_new(true)
            .read(true)
            .write(true)
            .open(dir.join("lines"))
            .map_err(|e| raised(&e))?;
        Ok(Self {
            dir,
            file: BufWriter::with_capacity(BLOCK, file),
            at: 0,
        })
    }

    // Writes `lines` after those there are, and gives their stretch.
    //
    // # Errors
    //
    // The file cannot be written.
    pub fn put(&mut self, lines: &[Event]) -> Result<Stretch, Raised> {
        let from = self.at;
        for e in lines {
            let bytes = e.bytes();
            let size = u32::try_from(bytes.len()).map_err(|e| format!("OverflowError: {e}"))?;
            self.file
                .write_all(&size.to_le_bytes())
                .and_then(|()| self.file.write_all(bytes))
                .map_err(|e| raised(&e))?;
            self.at += (SIZE + bytes.len()) as u64;
        }
        Ok((from, self.at))
    }

    // # Errors
    //
    // The file cannot be written.
    pub fn done(self) -> Result<Stored, Raised> {
        let file = self.file.into_inner().map_err(|e| raised(e.error()))?;
        Ok(Stored {
            _dir: self.dir,
            file,
            end: self.at,
            failed: RefCell::new(None),
        })
    }
}

// The bytes before a line that say how long it is.
// PROCESS: NONE
const SIZE: usize = 4;

// A file of lines, gone when this is.
pub struct Stored {
    _dir: TempDir,
    file: File,
    end: u64,
    // Why a line could not be read back ([`Stored::whole`]).
    failed: RefCell<Option<Raised>>,
}

impl Stored {
    // Whether every line asked for was read. A reader that goes through the lines only sees them end, so whoever hands them out asks this
    // once the readers are done, before anything is made of what they found.
    //
    // # Errors
    //
    // A line could not be read back.
    pub fn whole(&self) -> Result<(), Raised> {
        self.failed.borrow().clone().map_or(Ok(()), Err)
    }

    // The lines of a stretch, in their order.
    #[must_use]
    pub fn stretch(&self, (at, end): Stretch) -> Reading<'_> {
        Reading {
            of: self,
            at,
            end,
            block: Vec::new(),
            next: 0,
        }
    }

    // The lines of `stretches`, each in time order, all in time order: of equal times the earlier stretch's first, as a stable sort of
    // the stretches one after another gives them.
    #[must_use]
    pub fn merged(&self, stretches: &[Stretch]) -> Merged<'_> {
        let mut heads: Vec<_> = stretches.iter().map(|s| (None, self.stretch(*s))).collect();
        for (head, rest) in &mut heads {
            *head = timed(rest);
        }
        heads.retain(|(head, _)| head.is_some());
        Merged(heads)
    }
}

// One stretch being read, a block of the file at a time.
pub struct Reading<'a> {
    of: &'a Stored,
    // Where the next block starts, and where the stretch ends.
    at: u64,
    end: u64,
    block: Vec<u8>,
    // The next byte of `block`.
    next: usize,
}

impl Reading<'_> {
    // The next `n` bytes; none at the stretch's end, or where the file cannot be read, which the file remembers.
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.block.len() - self.next < n {
            self.block.drain(..self.next);
            self.next = 0;
            let held = self.block.len();
            let left = usize::try_from(self.end - self.at).unwrap_or(usize::MAX);
            let more = left.min(BLOCK.max(n - held));
            if held + more < n {
                return None;
            }
            self.block.resize(held + more, 0);
            if let Err(e) = self.of.file.read_exact_at(&mut self.block[held..], self.at) {
                *self.of.failed.borrow_mut() = Some(raised(&e));
                self.block.clear();
                self.at = self.end;
                return None;
            }
            self.at += more as u64;
        }
        self.next += n;
        Some(&self.block[self.next - n..self.next])
    }
}

impl Iterator for Reading<'_> {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        let size = u32::from_le_bytes(self.take(SIZE)?.try_into().ok()?);
        self.take(size as usize).map(Event::of_bytes)
    }
}

// The next line of a stretch and its time.
fn timed(of: &mut Reading) -> Option<(f64, Event)> {
    let e = of.next()?;
    Some((t_of(&e).unwrap_or_default(), e))
}

// Several stretches read as one ([`Stored::merged`]): each one's next line and what follows it.
pub struct Merged<'a>(Vec<(Option<(f64, Event)>, Reading<'a>)>);

impl Iterator for Merged<'_> {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        let at = |i: usize| self.0[i].0.as_ref().map_or(f64::INFINITY, |h| h.0);
        // the first of the least
        let first = (0..self.0.len()).min_by(|a, b| at(*a).total_cmp(&at(*b)))?;
        let (head, rest) = &mut self.0[first];
        let line = std::mem::replace(head, timed(rest));
        if head.is_none() {
            self.0.remove(first);
        }
        line.map(|(_, e)| e)
    }
}

// Lines a reader goes through: a list, or a file of them.
#[derive(Clone, Copy)]
pub enum Lines<'a> {
    Held(&'a [Event]),
    Stored(&'a Stored),
}

impl<'a> Lines<'a> {
    // Each line, in order.
    #[must_use]
    pub fn each(self) -> Each<'a> {
        match self {
            Lines::Held(list) => Each::Held(list.iter()),
            Lines::Stored(file) => Each::Stored(file.stretch((0, file.end))),
        }
    }
}

// [`Lines::each`]'s lines.
pub enum Each<'a> {
    Held(std::slice::Iter<'a, Event>),
    Stored(Reading<'a>),
}

impl<'a> Iterator for Each<'a> {
    type Item = Cow<'a, Event>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Each::Held(list) => list.next().map(Cow::Borrowed),
            Each::Stored(file) => file.next().map(Cow::Owned),
        }
    }
}

impl<'a> From<&'a [Event]> for Lines<'a> {
    fn from(list: &'a [Event]) -> Self {
        Lines::Held(list)
    }
}

impl<'a, const N: usize> From<&'a [Event; N]> for Lines<'a> {
    fn from(list: &'a [Event; N]) -> Self {
        Lines::Held(list)
    }
}

impl<'a> From<&'a Vec<Event>> for Lines<'a> {
    fn from(list: &'a Vec<Event>) -> Self {
        Lines::Held(list)
    }
}

impl<'a> From<&'a Stored> for Lines<'a> {
    fn from(file: &'a Stored) -> Self {
        Lines::Stored(file)
    }
}

#[cfg(test)]
mod tests;
