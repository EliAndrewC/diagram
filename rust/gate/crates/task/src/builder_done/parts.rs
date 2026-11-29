//! ONE PART OF A HAND-IN'S STEP, TIMED (feature 462 T604): the land crate's hand-in writes each part as its step's `<step>:<part>`
//! Phase line (`land/hand_in.rs`'s `stepped`, `land/phase.rs`'s `HAND_IN` doc). WHY: on 2026-11-29 the hand-ins' `apply` ran 0.6 s
//! at its median and 12.6, 10.6 and 10.3 s at its most, `keep` 0.7 s and 15.6 s, over 134 and 136 lines, with nothing in the record
//! saying which of a step's several git calls and reads ran long.

use std::time::SystemTime;

use super::Found;

/// A part's name, written after its step's, and its span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// The part's name.
    pub name: &'static str,
    /// When it began.
    pub began: SystemTime,
    /// When it ended.
    pub ended: SystemTime,
}

impl Found {
    /// `name`, a part of the step in hand, timed from `began` to now.
    pub fn part(&self, name: &'static str, began: SystemTime) {
        let ended = SystemTime::now();
        self.spans.borrow_mut().push(Part { name, began, ended });
    }

    /// `go` run and timed as the part `name`.
    pub(super) fn timed<T>(&self, name: &'static str, go: impl FnOnce() -> T) -> T {
        let began = SystemTime::now();
        let done = go();
        self.part(name, began);
        done
    }

    /// The parts timed since the last call, in the order timed, taken out.
    #[must_use]
    pub fn parts(&self) -> Vec<Part> {
        self.spans.take()
    }
}
