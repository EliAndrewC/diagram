// The marks on the process reviewer's notes: where each note of `docs/process/coverage.jsonl` stands, kept in one store that is not
// checked in, `<git common dir>/karo-note-marks/marks.jsonl`, shared by every tree of the checkout.
//
// - `make note-mark NOTE= STATE= ...` sets one, `UNDO=<note> WHY=` writes the mark before the last again, and `TAKE="<files>"` takes in
//   files of marks written while the command did not stand (`set.rs`). A mark's form and what each state needs are in `form.rs`, what
//   counts as evidence in `evidence.rs`.
// - `make note-marks` prints the counts, the lists, and each mark and pointer that lacks its other half (`show.rs`); `NOTE=` one note's
//   history.
//
// Nothing in the store is ever changed or taken out: a line is added at its end under the lock beside it, and a note's last mark counts.
// The rulings of `make coverage-checked` stand there too, as lines of `kind: ruling`, which are no marks.

pub mod evidence;
pub mod form;
pub mod set;
pub mod show;

#[cfg(test)]
mod tests;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

// The store's directory under the git common directory.
pub const DIR: &str = "karo-note-marks";
// How long a writer waits for the lock before it refuses. GUESS knob: a writer holds it for one read and one append.
// PROCESS: NONE (how long one command waits, no decision of ours)
const LOCK_WAIT_S: f64 = 30.0;

// The store's file, `common` the git common directory.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(DIR).join("marks.jsonl")
}

// The store as read: its marks and its rulings, each in the order written, and how many lines are neither.
#[derive(Debug, Default)]
pub struct Store {
    pub marks: Vec<Value>,
    pub rulings: Vec<Value>,
    pub unread: usize,
}

// The store's text at `at`, "" where there is none yet. A letter cut in two by a write cut short costs its own line, not the whole store.
fn stands(at: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(at).unwrap_or_default()).into_owned()
}

// A line's text by its key, "" where it has none.
#[must_use]
pub fn text<'v>(line: &'v Value, key: &str) -> &'v str {
    line.get(key).and_then(Value::as_str).unwrap_or_default()
}

// A line's list by its key, empty where it has none.
#[must_use]
pub fn list<'v>(line: &'v Value, key: &str) -> Vec<&'v str> {
    let all = line.get(key).and_then(Value::as_array);
    all.into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

impl Store {
    // The store's text read. A line that is no JSON object of a note is counted and passed over: a write cut short must not stop every
    // later one, since nothing here is ever rewritten.
    #[must_use]
    pub fn of(text_: &str) -> Self {
        let mut out = Self::default();
        for line in text_.lines().filter(|l| !l.trim().is_empty()) {
            match serde_json::from_str::<Value>(line) {
                Ok(v) if text(&v, "note").is_empty() => out.unread += 1,
                Ok(v) if text(&v, "kind") == "ruling" => out.rulings.push(v),
                Ok(v) => out.marks.push(v),
                Err(_) => out.unread += 1,
            }
        }
        out
    }

    // The store under `common`; an absent one is empty.
    #[must_use]
    pub fn read(common: &Path) -> Self {
        Self::of(&stands(&path(common)))
    }

    // One note's marks, oldest first.
    #[must_use]
    pub fn history(&self, note: &str) -> Vec<&Value> {
        self.marks
            .iter()
            .filter(|m| text(m, "note") == note)
            .collect()
    }

    // The mark of a note that counts, its last.
    #[must_use]
    pub fn last(&self, note: &str) -> Option<&Value> {
        self.marks.iter().rev().find(|m| text(m, "note") == note)
    }

    // The last ruling on a note's mark as it stands: one of an earlier mark says nothing of this one.
    #[must_use]
    pub fn ruling(&self, mark: &Value) -> Option<&Value> {
        self.rulings
            .iter()
            .rev()
            .find(|r| text(r, "note") == text(mark, "note") && text(r, "mark") == text(mark, "utc"))
    }
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
// The lines `make` gives for the store as it stands, added at its end, both under its lock, so that of two writers at once the second
// sees the first's line. Gives back what `make` says beside them; its refusal writes nothing.
//
// # Errors
// `make`'s own refusal, the lock not had in time, or the store not written.
pub fn add<T>(
    common: &Path,
    make: impl FnOnce(&Store) -> Result<(Vec<Value>, T), String>,
) -> Result<T, String> {
    let at = path(common);
    let failed = |e: String| format!("{} cannot be written: {e}", at.display());
    let lock = at.with_extension("lock");
    let held = karo_os::tool::flock_within(&lock, LOCK_WAIT_S)
        .map_err(|e| failed(e.to_string()))?
        .ok_or_else(|| {
            failed(format!(
                "another writer held {} for {LOCK_WAIT_S} s - run it again",
                lock.display()
            ))
        })?;
    let _held = karo_os::tool::Held(held);
    let before = stands(&at);
    let (lines, said) = make(&Store::of(&before))?;
    let mut new = String::new();
    // a write cut short left a line with no end: the next one starts on its own
    if !before.is_empty() && !before.ends_with('\n') {
        new.push('\n');
    }
    for line in &lines {
        new.push_str(&karo_text::pyjson::dumps(line, None, false));
        new.push('\n');
    }
    if !lines.is_empty() {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&at)
            .and_then(|mut f| f.write_all(new.as_bytes()))
            .map_err(|e| failed(e.to_string()))?;
    }
    Ok(said)
}
