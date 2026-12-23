// One part of a hand-in's step, timed: the hand-in writes each part as its step's `<step>:<part>` Phase line (`stepped` in
// `rust/gate/crates/land_hand_in/src/hand_in.rs`). A step makes several git calls and reads, and a step's own time does not say which
// of them ran long.

use std::time::SystemTime;

use super::Found;

// A part's name, written after its step's, and its span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    // The part's name.
    pub name: &'static str,
    // When it began.
    pub began: SystemTime,
    // When it ended.
    pub ended: SystemTime,
}

impl Found {
    // `name`, a part of the step in hand, timed from `began` to now.
    pub fn part(&self, name: &'static str, began: SystemTime) {
        let ended = SystemTime::now();
        self.spans.borrow_mut().push(Part { name, began, ended });
    }

    // `go` run and timed as the part `name`.
    pub(super) fn timed<T>(&self, name: &'static str, go: impl FnOnce() -> T) -> T {
        let began = SystemTime::now();
        let done = go();
        self.part(name, began);
        done
    }

    // The parts timed since the last call, in the order timed, taken out.
    #[must_use]
    pub fn parts(&self) -> Vec<Part> {
        self.spans.take()
    }
}
