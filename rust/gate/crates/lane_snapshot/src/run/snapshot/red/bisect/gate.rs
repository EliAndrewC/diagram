// A prefix gated alone: one that ends inside a span, or that holds no change not yet landed ([`super`]). Its calls are decided by
// [`next`]. Each span's revert is applied uncommitted: its revert commit is picked, else its change is reverted, and where neither
// can be done the prefix is red with nothing run. Then `make done` runs once, pushing nothing, and its `run` line is written. A run
// refused before it judged anything, by the tree's gate lock or the disk floor, is answered, and the prefix is gated again from its
// spans.
//
// THE BASE ALONE (prefix 0, `origin/main`) is asked whether it has the batch's red, not whether its gate is green: a whole `make
// done` may answer by kept greens and the already-verified stamp, and neither says anything of the machine, so a red of the host
// would read green there and be blamed on a change. The batch's red crates and suites are therefore run on it afresh
// (`attribute::afresh`), every one, since a base red in another test of one crate may hold the batch's red in the next. `make done`
// follows them only where they are green and leave a unit of the red unanswered (a lint, a coverage gap, a crate the base lacks).
//
// A change's own prefix, asked whether a red placed on it stands there ([`super::ahead`]), is run the same way.
//
// The decider keeps no state of its own: it is replayed over the outcomes at each call.

use std::fs::File;
use std::path::Path;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_land_carry::eject_revert::alone::{self, picked};
use karo_text::layout::log_path_in;
use serde_json::json;

use super::step::{self, Judged, Span};
use super::{another, clean, judged_as};
use crate::log;
use crate::place::Place;
use crate::run::attempt::{stopped_by, Stop};
use crate::run::seam::{drive, Action};
use crate::run::snapshot::red::spec_named;
use crate::run::{attempt_file, git, in_tree, HandIn, Lane, Redden};

// What a run of `make done` came to, as [`Judged`] reads it, owned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Ran {
    Green(bool),
    Lock(String),
    Floor(String),
    Drive(String),
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // a span's revert commit picked, uncommitted (the tree cleaned where it stops)
    Pick(String),
    // a span's change reverted, uncommitted (the tree cleaned where it stops)
    Revert(String),
    // the prefix's targets ([`targets`]) run over the tree as it stands, these reverts applied
    Run(Vec<String>),
    // a refused run answered: its holder waited out, or space freed (else the runner stops, an error)
    Stop { ran: Ran, attempt: String },
}

// What a call returned: whether it ended clean, or what a run came to and its attempt file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Done(bool),
    Ran { ran: Ran, attempt: String },
}

// THE DECIDER: the next call after `outs` over the prefix's spans `inside`, or whether the prefix was green.
pub(in crate::run) fn next(inside: &[Span], outs: &[Outcome]) -> Action<Do, bool> {
    let mut at = outs.iter().cloned();
    let mut ask = |a: Do| at.next().ok_or(a);
    match gated(inside, &mut ask) {
        Ok(end) => Action::End(end),
        Err(a) => Action::Do(a),
    }
}

// The module's doc as calls asked in order: `ask` answers each made, and stops at the first not made yet.
fn gated(inside: &[Span], ask: &mut impl FnMut(Do) -> Result<Outcome, Do>) -> Result<bool, Do> {
    let done = |o: Outcome| o == Outcome::Done(true);
    loop {
        let mut applied = Vec::new();
        for (_, e, _, r) in inside {
            if !done(ask(Do::Pick(r.clone()))?) && !done(ask(Do::Revert(e.clone()))?) {
                return Ok(false);
            }
            applied.push(r.clone());
        }
        let (ran, attempt) = match ask(Do::Run(applied))? {
            Outcome::Ran { ran, attempt } => (ran, attempt),
            Outcome::Done(_) => (Ran::Green(false), String::new()),
        };
        if let Ran::Green(green) = ran {
            return Ok(green);
        }
        ask(Do::Stop { ran, attempt })?;
    }
}

// What a prefix's gate reads: the batch, its tree, its set, the prefix, its place and attempt's count, the fix-up's units and the
// batch's red.
#[expect(
    clippy::struct_field_names,
    reason = "the prefix's own rev is what its readers call it"
)]
pub(super) struct Prefix<'a> {
    pub id: &'a str,
    pub tree: &'a Path,
    pub todo: &'a [&'a HandIn],
    pub prefix: &'a str,
    pub k: usize,
    pub n: usize,
    pub fixed: &'a [String],
    pub red: &'a Redden,
    // whether the red's own crates and suites are run afresh, ahead of `make done` or in its place ([`targets`])
    pub afresh: bool,
}

// A prefix gated alone (the module's doc), each span of `inside` applied: whether it was green. A prefix red only in what the
// fix-up `fixed` (`fixup::fixed`), or only in other tests than the batch's `red` ([`another`]), counts as green.
//
// # Errors
//
// A set whose feature has no spec directory, an attempt file or a line that could not be written, or a refusal that stops the runner.
#[expect(
    clippy::too_many_arguments,
    reason = "a prefix's gate reads the batch, its tree, its set, the spans inside it, its length and the attempt's count, and the fix-up's units with the batch's red, each its caller's own (464 T12, 468 T119)"
)]
pub(in crate::run) fn gate(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    inside: &[Span],
    prefix: &str,
    (k, n): (usize, usize),
    (fixed, red): (&[String], &Redden),
) -> Result<bool, String> {
    let p = Prefix {
        id,
        tree,
        todo,
        prefix,
        k,
        n,
        fixed,
        red,
        afresh: k == 0,
    };
    alone(l, &p, inside)
}

// [`gate`] of the prefix `p`.
pub(super) fn alone(l: &Lane, p: &Prefix, inside: &[Span]) -> Result<bool, String> {
    let mut began = (l.now)();
    let call = |a: Do| act(l, p, &mut began, a);
    drive(&inside, |inside, outs| next(inside, outs), call)
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state but whether its own call failed. `began` is the clock when
// the prefix's gating began, set again once a refusal is answered.
fn act(l: &Lane, p: &Prefix, began: &mut f64, a: Do) -> Result<Outcome, String> {
    Ok(match a {
        // a pick that stops leaves what an earlier span applied, for the revert asked next
        Do::Pick(r) => Outcome::Done(picked(p.tree, &r) == Ok(true)),
        Do::Revert(e) => {
            let ok = alone::alone(p.tree, &e, false) == Ok(true);
            if !ok {
                clean(p.tree);
            }
            Outcome::Done(ok)
        }
        Do::Run(applied) => run(l, p, *began, &applied)?,
        Do::Stop { ran, attempt } => {
            judged_as(&judged(&ran), |stop: &Stop| {
                stopped_by(l, (p.id, p.tree), p.n, stop, &attempt).map(drop)
            })?;
            *began = (l.now)();
            Outcome::Done(true)
        }
    })
}

// `ran` as the bisection's [`Judged`] reads it.
fn judged(ran: &Ran) -> Judged<'_> {
    match ran {
        Ran::Green(green) => Judged::Green(*green),
        Ran::Lock(line) => Judged::Lock(line),
        Ran::Floor(line) => Judged::Floor(line),
        Ran::Drive(line) => Judged::Drive(line),
    }
}

// The gate's own target.
const DONE: &str = "done";

// The `make` targets that gate a prefix: `make done`, and where it is asked `afresh`, as the base alone is, the module's doc.
fn targets(afresh: bool, tree: &Path, red: &Redden) -> Vec<String> {
    let mut out = Vec::new();
    if afresh {
        let afresh = red.afresh(tree).held_by(tree);
        out = afresh.targets();
        if afresh.whole {
            return out;
        }
    }
    out.push(DONE.to_owned());
    out
}

// Each of `targets` run by `one`, the caller's ([`make`]): the first exit that is not 0, else 0. `make done` is not run after a red.
fn made(
    targets: &[String],
    mut one: impl FnMut(&str) -> Result<i32, String>,
) -> Result<i32, String> {
    let mut code = 0;
    for target in targets {
        if code != 0 && target == DONE {
            break;
        }
        let came = one(target)?;
        if code == 0 {
            code = came;
        }
    }
    Ok(code)
}

// `make <target>` run in `tree` under `env`, its output on `file` and `err`: its exit.
fn make(
    tree: &Path,
    target: &str,
    env: &[(&str, &str)],
    (file, err): (&File, &File),
) -> Result<i32, String> {
    let words: Vec<&str> = std::iter::once("--no-print-directory")
        .chain(target.split(' '))
        .collect();
    let (file, err) = file
        .try_clone()
        .and_then(|f| Ok((f, err.try_clone()?)))
        .map_err(|e| format!("lane: the attempt's file for {target}: {e}"))?;
    Ok(crate::ask::ended(in_tree(tree, &words, env), (file, err)))
}

// The prefix's [`targets`] run once in its tree, `applied` the reverts it holds uncommitted: the tree cleaned after, its red units
// read from the gate's record and output, its `run` line written, and what it came to.
fn run(l: &Lane, p: &Prefix, began: f64, applied: &[String]) -> Result<Outcome, String> {
    let (id, tree) = (p.id, p.tree);
    let feature = p.todo.first().map_or("", |h| h.feature.as_str());
    let spec = spec_named(tree, id, feature)?;
    let spec_dir = karo_gate_core::spec_dir::rel(tree, &spec);
    let (attempt, file, err) = attempt_file(l, id, p.n)?;
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("KARO_LANE_BATCH", id),
    ];
    let t0 = now_stamp(std::time::SystemTime::now());
    let targets = targets(p.afresh, tree, p.red);
    let code = made(&targets, |target| make(tree, target, &env, (&file, &err)))?;
    let t1 = now_stamp(std::time::SystemTime::now());
    clean(tree);
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(tree, &spec, l.env));
    let red: Vec<String> =
        crate::attribute::reds(&events, (&t0, &t1), &Place::read(tree, &events), &output)
            .into_iter()
            .map(|r| r.unit)
            .collect();
    let attempt = attempt.to_string_lossy().into_owned();
    l.append(
        "run",
        &json!({"batch": id, "n": p.n, "prefix": p.prefix, "k": p.k, "code": code, "minutes": minutes,
                "attempt": attempt, "reverted": applied, "gate": "done", "targets": targets, "red": red}),
    )?;
    let ran = match as_ran(&step::judged(code, &output, &red, p.fixed)) {
        Ran::Green(green) => Ran::Green(green || another(p.red, &output, &red)),
        stopped => stopped,
    };
    Ok(Outcome::Ran { ran, attempt })
}

// A gate's reading kept past its output: what the decider reads.
fn as_ran(judged: &Judged) -> Ran {
    match judged {
        Judged::Green(green) => Ran::Green(*green),
        Judged::Lock(line) => Ran::Lock((*line).to_owned()),
        Judged::Floor(line) => Ran::Floor((*line).to_owned()),
        Judged::Drive(line) => Ran::Drive((*line).to_owned()),
    }
}

#[cfg(test)]
mod tests;
