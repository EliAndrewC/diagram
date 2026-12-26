// THE DECIDER of the snapshot batch's run ([`super::run`]). A batch runs in rounds: each one makes its candidate anew and asks it in
// turn, until a round lands the changes left or something ends the batch. [`Rounds`] holds what is carried from round to round.
// [`Rounds::took`] is given what a call returned and says the next call or the end. It reads no repository, so a test drives it on
// values. A round, in order:
//
// 1. The lane's tree is brought anew. A change that `origin/main` holds by now, main having moved by another route while the batch
//    was open, is landed with no gate. A batch whose every change is so ends at once and is never gated, so that it ejects nothing.
// 2. The candidate is formed over the rest. One that cannot be ends the batch with its line.
// 3. A change asked ejected by hand goes before the gate.
// 4. A change whose tick waits for a fix pending elsewhere, or that still owes a claims check, is held out before an attempt is
//    spent on it.
// 5. Where the last attempt was refused, its rows are asked again until they name no change, so that an attempt is not spent on
//    each change they name.
// 6. The review is asked, then the attempt runs, and what it came to is read.
//
// Changes that leave, ejected or held out, end the round: the next forms the candidate without them.
//
// It keeps its state and is not replayed over a list of outcomes as [`crate::run::seam::drive`] does, because a batch's rounds have
// no bound and what an attempt returns is moved into the next call, never copied.

use std::collections::BTreeSet;

use super::super::{Attempt, HandIn, Redden};
use super::red::{step::Fin as Red, Out};
use super::review::{step::Found, Ask};
use super::rows_again::Again;
use super::{left_out, Held};
use crate::run::seam::Action;

// The calls the run makes.
pub(super) enum Do {
    // the lane's tree brought anew, and which changes main holds read
    Bring,
    Form,
    // the changes asked ejected by hand
    Asked,
    // the changes held out before the gate
    Waits,
    // these commits held out of the candidate, with those built on them
    HoldOut(Vec<String>),
    RowsAgain,
    Review,
    // `make land`, on the green gate the review names
    Land(Option<u64>),
    // the changes a refusal's rows name ejected
    Refused(Redden, Vec<(usize, Vec<String>)>),
    Red(Redden),
    // the one repair of a push that failed again: its line and attempt
    PushFailed(String, String),
}

// What each call returned.
pub(super) enum Got {
    OnMain(BTreeSet<String>),
    // the batch's end line, where the candidate could not be formed
    Formed(Option<String>),
    Asked(Option<Out>),
    Waits(Option<(Vec<usize>, Held)>),
    // the changes built on the held ones
    HeldOut(Vec<String>),
    RowsAgain(Again),
    Review(Ask),
    Attempt(Attempt),
    Refused(Out),
    Red(Red),
    // the batch's end line
    PushFiled(String),
}

// The next call, or the rounds' end: none where the batch stays open, for its review or its fix-up.
pub(super) type Next = Action<Do, Option<Fin>>;

// How a batch ends.
#[derive(Debug, PartialEq)]
pub(super) enum Fin {
    // With this line where one was given.
    Said(Option<String>),
    // On the findings a spent fix-up left that no ejection takes out (`spent`), which its end files.
    Stuck(Found),
    // On files no change holds, to form again on `develop`'s next snapshot; no line where an earlier end said it.
    Unowned(Option<String>),
}

// What a batch that ended writes.
#[derive(Debug, PartialEq)]
pub(super) enum End {
    // A hold ended it, nothing landed.
    Hold(Held),
    // The same files refused again: the `landed` line alone, since the first refusal was said.
    Quiet,
    // The batch's end, with its line where one was given, and the changes a hold-out left, said once.
    Batch(Option<String>, Option<Held>),
}

pub(super) struct Rounds {
    // the changes still to land, in chain order
    pub todo: Vec<HandIn>,
    pub landed: Vec<String>,
    // the attempts made, a bisection's among them
    pub runs: usize,
    pushes_failed: usize,
    // the changes held out so far, with the last hold's rows
    hold: Option<Held>,
    // the hold whose changes are being held out, and their commits
    holding: Option<(Vec<String>, Held)>,
    // the last attempt was refused, its changes ejected or held out
    refused: bool,
}

impl Rounds {
    pub fn new(changes: &[HandIn], runs: usize, pushes_failed: usize) -> Self {
        Self {
            todo: changes.to_vec(),
            landed: Vec::new(),
            runs,
            pushes_failed,
            hold: None,
            holding: None,
            refused: false,
        }
    }

    // The next round's first call, or the end where no change is left.
    pub fn round(&self) -> Next {
        if self.todo.is_empty() {
            return Action::End(Some(Fin::Said(None)));
        }
        Action::Do(Do::Bring)
    }

    // The next call after one that returned `got`, or the end.
    pub fn took(&mut self, got: Got) -> Next {
        match got {
            Got::OnMain(held) => self.on_main(&held),
            Got::Formed(Some(line)) | Got::PushFiled(line) => said(line),
            Got::Formed(None) => Action::Do(Do::Asked),
            Got::Asked(None) => Action::Do(Do::Waits),
            Got::Waits(Some((waiting, new))) => self.hold_out(&waiting, new),
            Got::Waits(None) if self.refused => Action::Do(Do::RowsAgain),
            Got::Waits(None) => Action::Do(Do::Review),
            Got::HeldOut(built_on) => self.held_out(&built_on),
            Got::RowsAgain(Again::Clear) => {
                self.refused = false;
                Action::Do(Do::Review)
            }
            Got::RowsAgain(Again::Waits(waiting, new)) => self.hold_out(&waiting, new),
            Got::Asked(Some(out))
            | Got::RowsAgain(Again::Ejected(out))
            | Got::Refused(out)
            | Got::Red(Red::Out(out)) => self.out(out),
            Got::Review(ask) => self.reviewed(ask),
            Got::Attempt(attempt) => self.attempted(attempt),
            Got::Red(Red::Again) => self.round(),
            Got::Red(Red::Wait) => Action::End(None),
            Got::Red(Red::Said(line)) => said(line),
        }
    }

    fn on_main(&mut self, held: &BTreeSet<String>) -> Next {
        let (on, rest): (Vec<HandIn>, Vec<HandIn>) =
            self.todo.drain(..).partition(|h| held.contains(&h.commit));
        self.todo = rest;
        self.landed.extend(on.into_iter().map(|h| h.commit));
        if self.todo.is_empty() {
            return Action::End(Some(Fin::Said(None)));
        }
        Action::Do(Do::Form)
    }

    // An owed review holds the batch open before its gate; a red one is read as a red of the gate.
    fn reviewed(&mut self, ask: Ask) -> Next {
        match ask {
            Ask::Owed => Action::End(None),
            Ask::Spent(found) => Action::End(Some(Fin::Stuck(found))),
            Ask::Land(took) => {
                self.runs += 1;
                Action::Do(Do::Land(took))
            }
            Ask::Red(attempt) => {
                self.runs += 1;
                self.attempted(*attempt)
            }
        }
    }

    fn attempted(&mut self, attempt: Attempt) -> Next {
        match attempt {
            // `Again`: the ledger's row refused before the push. `Waited`: the tree's lock refused the gate, and its holder has been
            // waited out. Either way the candidate is formed again, on main taken anew.
            Attempt::Again | Attempt::Waited => self.round(),
            Attempt::Pushed => {
                self.landed.extend(self.todo.drain(..).map(|h| h.commit));
                self.round()
            }
            Attempt::PushFailed { line, attempt } => {
                self.pushes_failed += 1;
                if self.pushes_failed < 2 {
                    return self.round();
                }
                Action::Do(Do::PushFailed(line, attempt))
            }
            // only the changes the hold names and those built on them go out; the rest run again in this batch
            Attempt::Held {
                waiting,
                rows,
                commands,
                attempt,
            } => {
                self.refused = true;
                let new = Held {
                    rows,
                    commands,
                    changes: Vec::new(),
                    attempt,
                };
                self.hold_out(&waiting, new)
            }
            Attempt::Refused(r, named) => {
                self.refused = true;
                Action::Do(Do::Refused(r, named))
            }
            Attempt::Unowned(line) => Action::End(Some(Fin::Unowned(line))),
            Attempt::Red(r) => Action::Do(Do::Red(r)),
        }
    }

    // The changes at `waiting` to be held out under `new`.
    fn hold_out(&mut self, waiting: &[usize], new: Held) -> Next {
        let stopped: Vec<String> = waiting
            .iter()
            .map(|&i| self.todo[i].commit.clone())
            .collect();
        self.holding = Some((stopped.clone(), new));
        Action::Do(Do::HoldOut(stopped))
    }

    fn held_out(&mut self, built_on: &[String]) -> Next {
        if let Some((stopped, new)) = self.holding.take() {
            left_out(&mut self.todo, &mut self.hold, &stopped, built_on, new);
        }
        self.round()
    }

    // The changes `out` landed or ejected leave; its line ends the batch.
    fn out(&mut self, out: Out) -> Next {
        self.todo
            .retain(|h| !out.landed.contains(&h.commit) && !out.gone.contains(&h.commit));
        self.landed.extend(out.landed);
        out.end.map_or_else(|| self.round(), said)
    }

    // What the batch writes at its end `fin`, the line of a spent fix-up's findings given by `stuck`, which files them.
    //
    // # Errors
    //
    // `stuck`'s own.
    pub fn end(
        &mut self,
        fin: Fin,
        stuck: impl FnOnce(&Found) -> Result<String, String>,
    ) -> Result<End, String> {
        let hold = self.hold.take();
        let nothing = self.landed.is_empty();
        Ok(match (fin, hold) {
            (Fin::Said(None), Some(h)) if nothing => End::Hold(h),
            (Fin::Unowned(None), _) if nothing => End::Quiet,
            (Fin::Said(line) | Fin::Unowned(line), hold) => End::Batch(line, hold),
            (Fin::Stuck(found), hold) => End::Batch(Some(stuck(&found)?), hold),
        })
    }
}

fn said(line: String) -> Next {
    Action::End(Some(Fin::Said(Some(line))))
}

#[cfg(test)]
mod tests;
