// THE TIP ASKED BESIDE A SEARCH: whether `staging`'s tip still fails the snapshot's red, by its failed tests alone ([`made`]) and in the
// tier's second tree (`asked.rs`), while the search runs its prefixes in the first ([`Asker`]).
//
// - The question starts before the first prefix, and again between two where `staging` has moved in the red's crates since (`tip.rs`'s
//   `wanted`). One is asked at a time, and its answer is read between prefixes, so a green ends the search once the prefix under way has.
// - Nothing is charged while one goes on: [`Asker::settled`] waits for it, and asks a tip that came meanwhile, before a change is
//   taken out.
// - With no second tree, or where it cannot be brought, the first is asked and the search waits, as before.
// - A crate is asked by the names of its tests that failed twice, one at a time. It is run whole where no such test is named (a build, a
//   crashed program), where the tip lacks one of them, or where the run by name judged nothing.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::thread::{Scope, ScopedJoinHandle};
use std::time::Instant;

use serde_json::{json, Value};

use super::{mends, noted, wanted, Asked, Fixed, For, Runs};
use crate::attribute::afresh::probe;
use crate::place::Place;
use crate::snapshot::red::{events, read, unnamed, Snap, Tier};
use crate::snapshot::{asked, untested};

// The failed tests of each crate, by its directory.
pub(super) type Tests = Vec<(String, Vec<String>)>;

// What runs came to on the tip.
pub(super) struct Made {
    pub code: i32,
    // whether some tests were left to validation, so that a green is no pass
    pub left: bool,
    // each run's entry on the `recheck` line
    pub ran: Vec<Value>,
}

// The tests of `runs`' crates that failed twice in the red snapshot `snap`; a crate with none so named is left out.
pub(super) fn tests(t: &Tier, snap: &Snap, runs: &Runs) -> Tests {
    if runs.crates().is_empty() {
        return Tests::new();
    }
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let events = events(t.common, snap.span);
    let place = Place::read(snap.tree, &events);
    let reds = read(&events, snap.span, &place, &output);
    let of = |c: &String| (c.clone(), asked::twice(&output, &reds, c));
    let all = runs.crates().iter().map(of);
    all.filter(|(_, names)| !names.is_empty()).collect()
}

// `runs` made in `tree` up to the first red one, each target given to `run`, a crate's named `tests` in place of the crate. Red in
// `develop`'s part alone, which has its repair, is no red of `part`.
pub(super) fn made(
    tree: &Path,
    (runs, tests, part): (&Runs, &Tests, Option<&Snap>),
    attempt: &Path,
    run: &dyn Fn(&str) -> i32,
) -> Made {
    let mut made = Made {
        code: 0,
        left: false,
        ran: Vec::new(),
    };
    let ours = |code: i32, said: &str| match part {
        Some(p) if !p.shown(said) => 0,
        _ => code,
    };
    for target in runs.targets() {
        let named = tests.iter().find(|(dir, _)| probe(dir) == target);
        if let Some((dir, names)) = named {
            let a = asked::ask(tree, (dir, names), attempt, run);
            made.left |= untested::command(&a.said).is_some();
            made.ran.push(json!({"target": target, "tests": names, "lacking": a.lacking, "code": a.code, "minutes": a.minutes}));
            if a.judged() && a.lacking.is_empty() {
                made.code = ours(a.code, &a.said);
                if made.code != 0 {
                    break;
                }
                continue;
            }
        }
        let (code, said, output) = crate::snapshot::timed_by(&target, attempt, &|| {
            let began = Instant::now();
            let code = run(&target);
            (code, asked::minutes(began))
        });
        // tests left in promotion are no pass: the repair stays open
        made.left |= !said[untested::UNTESTED].is_null();
        made.ran.push(said);
        made.code = ours(code, &output);
        if made.code != 0 {
            break;
        }
    }
    made
}

// A question under way: the tip asked, what is run there, and the thread that runs it.
struct Going<'s> {
    tip: String,
    runs: Runs,
    tests: Tests,
    attempt: PathBuf,
    began: f64,
    thread: ScopedJoinHandle<'s, Result<Made, String>>,
}

// Who asks the tip while the red `snap` is searched for.
pub(in crate::snapshot::red) struct Asker<'s, 'e> {
    scope: &'s Scope<'s, 'e>,
    t: &'e Tier<'e>,
    snap: &'e Snap<'e>,
    going: RefCell<Option<Going<'s>>>,
    // whether the session is still to be told that a red which names no change is searched for (`unnamed.rs`)
    untold: Cell<bool>,
}

// `search` given one that asks the tip for `snap`. `untold` says that the session is owed the search's line.
pub(in crate::snapshot::red) fn asking<'e, R>(
    t: &'e Tier<'e>,
    snap: &'e Snap<'e>,
    untold: bool,
    search: impl for<'s> FnOnce(&Asker<'s, 'e>) -> R,
) -> R {
    std::thread::scope(|scope| {
        search(&Asker {
            scope,
            t,
            snap,
            going: RefCell::new(None),
            untold: Cell::new(untold),
        })
    })
}

impl Asker<'_, '_> {
    // The question started in the second tree, where there is one, none goes on and the tip is to be asked.
    pub(in crate::snapshot::red) fn start(&self) {
        let (t, snap) = (self.t, self.snap);
        let Some(second) = t.second.as_ref().filter(|_| self.going.borrow().is_none()) else {
            return;
        };
        let Some((tip, runs)) = wanted(t, snap) else {
            return;
        };
        let tests = tests(t, snap, &runs);
        let attempt = Asked::of(snap).attempt(None, &tip);
        let (common, part) = (t.common, snap.part.map(|_| snap));
        let theirs = (tip.clone(), runs.clone(), tests.clone(), attempt.clone());
        let thread = self.scope.spawn(move || {
            let (tip, runs, tests, attempt) = theirs;
            asked::in_second(common, second, (&tip, &attempt), &|tree, run| {
                made(tree, (&runs, &tests, part), &attempt, run)
            })
        });
        let began = (t.now)();
        *self.going.borrow_mut() = Some(Going {
            tip,
            runs,
            tests,
            attempt,
            began,
            thread,
        });
    }

    // The tip that mends the red, where that is known now; else the question is started, or goes on. With no second tree it is asked here.
    //
    // # Errors
    //
    // A line that could not be written.
    pub(in crate::snapshot::red) fn look(&self) -> Result<Option<Fixed>, String> {
        if self.t.second.is_none() {
            return mends(self.t, self.snap);
        }
        let going = self.going.borrow();
        if going.as_ref().is_some_and(|g| !g.thread.is_finished()) {
            return Ok(None);
        }
        drop(going);
        let green = self.waited()?;
        if green.is_none() {
            self.start();
        }
        Ok(green)
    }

    // The answer of the question under way, waited for; none where there is none, or the tip is red. One the second tree could not
    // give is asked of the first.
    //
    // # Errors
    //
    // A line that could not be written.
    pub(in crate::snapshot::red) fn waited(&self) -> Result<Option<Fixed>, String> {
        let Some(g) = self.going.take() else {
            return Ok(None);
        };
        let Ok(Ok(made)) = g.thread.join() else {
            return mends(self.t, self.snap);
        };
        let asked = Asked::of(self.snap);
        let what = (&g.runs, &g.tests, g.tip.as_str());
        let took = (g.attempt.as_path(), g.began, true);
        let green = noted(self.t, &asked, what, For::Search, (&made, took))?;
        Ok(green.map(Fixed::on_tip))
    }

    // The tip that mends the red, asked before a change is charged: the question under way waited for, and a tip that came since asked.
    //
    // # Errors
    //
    // A line that could not be written.
    // PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
    pub(in crate::snapshot::red) fn settled(&self) -> Result<Option<Fixed>, String> {
        match self.waited()? {
            Some(f) => Ok(Some(f)),
            None => mends(self.t, self.snap),
        }
    }

    // The session told of the search, once: as soon as no question goes on, whose green would end it, and by the end of its first prefix,
    // `ran`, at the latest.
    //
    // # Errors
    //
    // A line that could not be written.
    pub(in crate::snapshot::red) fn told(&self, ran: bool) -> Result<(), String> {
        if (ran || self.going.borrow().is_none()) && self.untold.replace(false) {
            unnamed::said(self.t, self.snap)?;
        }
        Ok(())
    }
}
