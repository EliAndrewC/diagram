// One part of a hand-in's step, timed: the hand-in writes each part as its step's `<step>:<part>` Phase line (`stepped` in
// `rust/gate/crates/land_hand_in/src/hand_in.rs`). A step makes several git calls and reads, and a step's own time does not say which
// of them ran long.

use std::time::SystemTime;

use super::Found;

// A part's name, written after its step's, its span and what it spent.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    // The part's name.
    pub name: &'static str,
    // When it began.
    pub began: SystemTime,
    // When it ended.
    pub ended: SystemTime,
    // The processor seconds it took, read at its end, since its line is written with its step's; none where its start read none.
    pub cpu: Option<f64>,
}

impl Found {
    // `name`, a part of the step in hand, timed from `began` to now.
    pub fn part(&self, name: &'static str, began: SystemTime) {
        let ended = SystemTime::now();
        let cpu = karo_os::cpu::since(began);
        self.spans.borrow_mut().push(Part {
            name,
            began,
            ended,
            cpu,
        });
    }

    // `go` run and timed as the part `name`.
    pub fn timed<T>(&self, name: &'static str, go: impl FnOnce() -> T) -> T {
        let began = karo_os::cpu::began();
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
