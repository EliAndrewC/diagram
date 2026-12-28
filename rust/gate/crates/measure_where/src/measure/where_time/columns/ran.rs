// THE RUNS BEHIND A TASK'S COUNTS, and the tie of every `Phase` line to the Bash run that holds it ([`tie`]).
//
// WHAT IS COUNTED. [`kind`] counts every compiler invocation as a compile - `build`, `cover-build` and each `lint` pass
// - so that a reader sees how often the compiler really ran; a unit-test binary's run (`test`) apart from a coverage run (`cover-run`);
// and no other line: a `make quick` or preflight line holds the test lines of its own cargo calls, so counting it too would count
// twice. These counts and the MINUTES differ on purpose: a lint's seconds are no compile minutes (`columns::category`
// gives them none) and stay with its run.
//
// WHICH COMPILED SOMETHING. A `build`, `cover-build` or `lint` line carries cargo's own count of the crates it built
// (`compiled`) where cargo gave one, and that word is taken first ([`Ran::worked`]; the report's cell reads `N that compiled`). A line
// without it (a failed build's, or an old log's) is told by its span alone: one under [`NOOP_BELOW_S`] is counted a compile and not one
// that did work. That bar stands between a crate's no-op floor, 0.03 to 0.15 s, and a single crate's real rebuild, past 1 s in nine of ten. A GUESS knob (`docs/process/audits/compile-noop-threshold.md`): a
// cargo call that rebuilt one tiny crate in under a second is miscounted a no-op.
//
// A LINK HEAL IS COUNTED APART: a test build whose link was healed (`rustc/stale.rs`) writes a `link-heal` line inside its `build`
// line's span, spanning the dropped incremental directories and the second build. It is no compile of its own - its build's line is
// counted already, and its seconds stay the build's minutes (`columns::category` books it to none) - so it is its own
// [`Kind::LinkHeal`], each task's count and seconds beside its compiles, so the report shows how often a heal ran and what it cost.
//
// A LINE'S SECONDS ARE WHAT IT RAN ([`Ran::secs`]): a build's line opens before its wait for a build slot ends, so the `slot-wait` lines
// its own check wrote inside its span are taken out of it ([`SlotWaits`]), as the minutes by category do.

use std::collections::HashMap;
use std::rc::Rc;

use serde_json::Value;

use super::super::super::events::{cmp_f, get, is, or_s, ts, Event, Lines, Raised, Word};
use super::super::task_at;
use super::{
    category, minus, overlap, scratch_wait, union, Parts, Run, Runs, Split, SCRATCH, SLOT_WAIT,
};

// A compile line's span under which it is counted a no-op check: a GUESS knob, its ground in the module's doc.
// PROCESS: GATE_TIME_ATTRIBUTED.noop_told
pub const NOOP_BELOW_S: f64 = 1.0;

// What a counted line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    // A compiler invocation: `build`, `cover-build`, a `lint` pass.
    Compile,
    // A unit-test binary's run: `test`.
    UnitTest,
    // A coverage run: `cover-run`.
    Coverage,
    // A test build's link heal, inside its `build` line's span: `link-heal` (the module's doc).
    LinkHeal,
}

// A test build's link heal step (`rustc/stale.rs`'s `STEP`).
pub const LINK_HEAL: &str = "link-heal";

// The kind of a `Phase` line counted beside a task's minutes, None for one not counted (the module's doc).
#[must_use]
pub fn kind(p: &Event) -> Option<Kind> {
    if !is(p, "src", "rust") {
        return None;
    }
    match or_s(p, "step").as_str() {
        "build" | "cover-build" | "check" | "lint" => Some(Kind::Compile),
        "test" => Some(Kind::UnitTest),
        "cover-run" => Some(Kind::Coverage),
        LINK_HEAL => Some(Kind::LinkHeal),
        _ => None,
    }
}

// One counted line: what the per-task listing prints.
#[derive(Debug, Clone, PartialEq)]
pub struct Ran {
    // Its kind.
    pub kind: Kind,
    // Its step (`build`, `lint`, `test` ...).
    pub step: Word,
    // Its span.
    pub t0: f64,
    // Its end.
    pub t1: f64,
    // The tree it ran in, its directory's name.
    pub tree: Word,
    // The make target its line names.
    pub make: Word,
    // Its crates, by their directories, joined with spaces.
    pub crates: Word,
    // (its log's feature, its own task).
    pub key: (Word, Word),
    // The writer's word on whether cargo compiled anything, where its line carries one (`compiled`, a count of crates built).
    pub said: Option<bool>,
    // The seconds of its span its check waited on a build slot.
    pub waited: f64,
}

impl Ran {
    // The line read, of kind `kind` over `(t0, t1)`.
    #[must_use]
    pub fn of(p: &Event, kind: Kind, (t0, t1): (f64, f64)) -> Self {
        let crates = match get(p, "crates") {
            Value::Array(a) => a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        };
        let tree = or_s(p, "clone");
        let task = or_s(p, "task");
        Self {
            kind,
            step: or_s(p, "step").into(),
            t0,
            t1,
            tree: tree.rsplit('/').next().unwrap_or_default().into(),
            make: or_s(p, "make").into(),
            crates: crates.into(),
            key: (
                or_s(p, "feature").into(),
                if task.is_empty() { "-" } else { &task }.into(),
            ),
            said: get(p, "compiled").as_u64().map(|n| n > 0),
            waited: 0.0,
        }
    }

    // The seconds it ran: its span less its waits on a build slot.
    #[must_use]
    pub fn secs(&self) -> f64 {
        self.t1 - self.t0 - self.waited
    }

    // PROCESS: GATE_TIME_ATTRIBUTED.noop_told
    // Whether it did work: a test or coverage run always; a compile where the writer says so, else where it ran
    // [`NOOP_BELOW_S`] or more.
    #[must_use]
    pub fn worked(&self) -> bool {
        self.kind != Kind::Compile || self.said.unwrap_or(self.secs() >= NOOP_BELOW_S)
    }
}

// A task's counts: each kind's lines and their seconds, and the compiles that did work.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Counts {
    // Unit-test binary runs and their seconds.
    pub unit: (usize, f64),
    // Coverage runs and their seconds.
    pub cover: (usize, f64),
    // Compiles and their seconds.
    pub compile: (usize, f64),
    // Link heals and their seconds, inside their builds' spans.
    pub heal: (usize, f64),
    // Of the compiles, those that did work ([`Ran::worked`]).
    pub worked: usize,
}

// The counts of `rans`.
#[must_use]
pub fn counts<'a>(rans: impl IntoIterator<Item = &'a Ran>) -> Counts {
    let mut c = Counts::default();
    for r in rans {
        let slot = match r.kind {
            Kind::Compile => &mut c.compile,
            Kind::UnitTest => &mut c.unit,
            Kind::Coverage => &mut c.cover,
            Kind::LinkHeal => &mut c.heal,
        };
        slot.0 += 1;
        slot.1 += r.secs();
        c.worked += usize::from(r.kind == Kind::Compile && r.worked());
    }
    c
}

// The span of a slot wait's line, wherever it is booked: the footnote's total. None for another line, and where it is unreadable.
fn slot_wait(p: &Event) -> Option<(f64, f64)> {
    if !(is(p, "ev", "Phase") && is(p, "step", "slot-wait")) {
        return None;
    }
    let at = |k: &str| get(p, k).as_str().and_then(|t| ts(t).ok());
    Some((at("t0")?, at("t1")?))
}

// The spans of every slot wait by the check that wrote it, its tree and its process (`run`): a builder's trees share a session, and two
// checks of one tree can overlap, so neither alone says whose build a wait lies in. A measurement's scratch wait is left out, as its
// seconds stay its run's own.
struct SlotWaits(HashMap<(String, String), Vec<(f64, f64)>>);

impl SlotWaits {
    fn of(aside: Lines) -> Self {
        let mut by: HashMap<_, Vec<_>> = HashMap::new();
        for p in aside.each() {
            if let Some(span) = slot_wait(&p).filter(|_| !scratch_wait(&p)) {
                by.entry(Self::check(&p)).or_default().push(span);
            }
        }
        Self(by.into_iter().map(|(k, s)| (k, union(s))).collect())
    }

    fn check(p: &Event) -> (String, String) {
        (or_s(p, "clone"), get(p, "run").to_string())
    }

    // The seconds of `span` that the check of the line `p` waited.
    fn inside(&self, p: &Event, (a, b): (f64, f64)) -> f64 {
        self.0
            .get(&Self::check(p))
            .map_or(0.0, |s| overlap(s, a, b))
    }
}

// THE SPELLS A TIE LOOKS IN: [`tie`] files each run under every spell of this many seconds its span meets, and weighs a line against its
// own spell's runs alone. WHY: every pool builder shares its session's id, so one session can hold most of a window's runs, and weighing
// each line against all of them took most of the time of a week's report. Which run a line ties to does not depend on the width: a run
// that holds a line holds its start. The width moves only the work: a run 15 minutes or shorter, as nearly all are, is filed under one
// or two spells.
// PROCESS: GUESS - a work knob unmeasured at other widths; any width ties the same runs
const SPELL_S: f64 = 900.0;

// The spell of [`SPELL_S`] seconds holding `t`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a spell count of seconds since the epoch, far below i64's range"
)]
fn spell(t: f64) -> i64 {
    (t / SPELL_S).floor() as i64
}

#[cfg(test)]
thread_local! {
    // The runs [`tie`] weighed for a line on this thread: a test's count of the work a tie does.
    // PROCESS: NONE (a test build's counter)
    pub(super) static WEIGHED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The runs of session `sid` filed under the spells from `from` to `to`, each once, in the runs' order.
fn mine_of(
    by_sid: &HashMap<(&str, i64), Vec<usize>>,
    sid: &str,
    (from, to): (f64, f64),
) -> Vec<usize> {
    let mut mine: Vec<usize> = (spell(from)..=spell(to))
        .filter_map(|k| by_sid.get(&(sid, k)))
        .flatten()
        .copied()
        .collect();
    mine.sort_unstable();
    mine.dedup();
    mine
}

// One run weighed by [`tie`], counted in a test build ([`WEIGHED`]); nothing otherwise.
fn weighed_one() {
    #[cfg(test)]
    WEIGHED.set(WEIGHED.get() + 1);
}

// A LINE NO ONE RUN HOLDS, CUT OVER ITS CHECK'S CALLS. A check runs on past the call that asked it (`timeout 170 make
// builder-checks`, asked again while it goes on), so a line of it can start in one call and end in a later one, and [`tie`],
// which wants one run around the whole line, would leave it loose: four fifths of the builders' build minutes of 2026-12-25 were.
// `span` is cut here over the runs `of` (those its session made of its own make target, of its tree's holder where it has one),
// earliest first, each second to one run; the pieces go to `held` as `col`, a build's less its slot waits there as any run's
// ([`Split::of`]), and what no run covers is returned. Of a slot wait, that is the caller's to book under the tree's task; of another
// line, it is the time between two calls, the builder's own turn, booked there already. A line naming no target says nothing of which
// call it ran in, so it is given none.
fn spread(
    col: &'static str,
    span: (f64, f64),
    of: impl Iterator<Item = (usize, (f64, f64))>,
    held: &mut [Parts],
) -> Vec<(f64, f64)> {
    let mut left = vec![span];
    for (i, run) in of {
        let rest = minus(&left, &[run]);
        let mine = minus(&left, &rest);
        if !mine.is_empty() {
            held[i].push((col, mine));
        }
        left = rest;
    }
    left
}

// Each phase of `aside` with a [`category`] or a [`kind`] tied to its run (the module's doc of `columns.rs`), the loose counted; a
// page session's booked by its task.
//
// A POOL TREE'S LINE IS ITS HOLDER'S: every builder shares its session's id, so a line written in one pool tree can fall inside another
// builder's run of the same make target, and the target alone would tie it there. So a line
// [`super::super::super::task_time::held::retask`] found held (its `held_for`, the holder's tasks) ties only to a run of one of them.
//
// # Errors
//
// A `Phase` line's `t0`/`t1` the reader cannot read.
#[expect(
    clippy::too_many_lines,
    reason = "one tie's passes over a line, read in order"
)]
pub(super) fn tie(
    out: &mut Runs,
    aside: Lines,
    starts: &[(f64, String)],
    end: f64,
) -> Result<(), Raised> {
    let mut held: Vec<Parts> = vec![Vec::new(); out.runs.len()];
    let mut rans: Vec<Vec<Rc<Ran>>> = vec![Vec::new(); out.runs.len()];
    // each session's runs by spell, in the runs' order, so a line weighs only its own session's runs that meet its time ([`SPELL_S`]):
    // weighed against every run, the ties were a fifth of a short window's whole work
    let mut by_sid: HashMap<(&str, i64), Vec<usize>> = HashMap::new();
    for (i, r) in out.runs.iter().enumerate() {
        for k in spell(r.t0.min(r.t1))..=spell(r.t0.max(r.t1)) {
            by_sid.entry((r.sid.as_str(), k)).or_default().push(i);
        }
    }
    out.waits.extend(aside.each().filter_map(|p| slot_wait(&p)));
    let slot_waits = SlotWaits::of(aside);
    // the correctness tier's lines are its runner's, no session's run (`task_time::book::tier::check_tier` books them); the lane's
    // runs' lines, tagged `lane_run`, the lane runner's (`task_time::book::lane::book`)
    for p in aside.each().filter(|p| {
        is(p, "ev", "Phase") && !is(p, "make", "check-tier") && get(p, "lane_run").is_null()
    }) {
        let p = &*p;
        let scratch = scratch_wait(p);
        let col = if scratch { Some(SCRATCH) } else { category(p) };
        let counted = kind(p);
        if col.is_none() && counted.is_none() {
            continue;
        }
        let span = |k: &str| match get(p, k) {
            Value::String(t) => ts(&t),
            _ => Err(format!("TypeError: a Phase line's {k} is no text")),
        };
        let (a, b) = (span("t0")?, span("t1")?);
        if a >= end {
            // after the window: the logs are read to their end, its runs cut at the window's
            continue;
        }
        if scratch {
            out.scratch.push((a, b));
        }
        let (make, task) = (or_s(p, "make"), or_s(p, "task"));
        if let (Some(col), true) = (col, is(p, "src", "page-session")) {
            let task = if task.is_empty() {
                task_at(starts, a)
            } else {
                task
            };
            out.detached.push((task, col, b.min(end) - a));
            continue;
        }
        let ran = counted.map(|k| {
            Rc::new(Ran {
                waited: slot_waits.inside(p, (a, b)),
                ..Ran::of(p, k, (a, b))
            })
        });
        let holders: Option<Vec<String>> = match get(p, "held_for") {
            Value::Array(t) => Some(
                t.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            ),
            _ => None,
        };
        let (same_make, same_task) = (
            |r: &Run| make.is_empty() || r.makes.contains(&make),
            |r: &Run| !task.is_empty() && r.task == task,
        );
        let holder = |r: &Run| {
            holders
                .as_ref()
                .is_none_or(|h| h.iter().any(|t| *t == r.task))
        };
        let fits = |r: &Run| (same_make(r) || same_task(r)) && holder(r) && r.t0 <= a && b <= r.t1;
        // a run that holds the line holds its `t0` (or, a line whose `t1` is before its `t0`, meets its span): those spells' runs,
        // in the runs' order, so that of equals the last is chosen
        let sid = or_s(p, "sid");
        let best = mine_of(&by_sid, &sid, (a.min(b), a))
            .iter()
            .inspect(|_| weighed_one())
            .map(|&i| (i, &out.runs[i]))
            .filter(|(_, r)| fits(r))
            .max_by(|(_, x), (_, y)| {
                (same_make(x), same_task(x))
                    .cmp(&(same_make(y), same_task(y)))
                    .then(cmp_f(x.t0, y.t0))
            })
            .map(|(i, _)| i);
        match (best, col) {
            (Some(i), _) => {
                if let Some(col) = col {
                    held[i].push((col, vec![(a, b)]));
                }
                rans[i].extend(ran);
            }
            // a nested line (a tool build under a holder's slot mark) tied to no run: its holder's line, loose too, holds its seconds, so
            // counting it as well would count them twice
            (None, Some(col)) if !scratch && !matches!(get(p, "nested"), Value::Bool(true)) => {
                if !task.is_empty() && b > a {
                    let calls: Vec<(usize, (f64, f64))> = mine_of(&by_sid, &sid, (a, b))
                        .into_iter()
                        .map(|i| (i, &out.runs[i]))
                        .filter(|(_, r)| !make.is_empty() && same_make(r) && holder(r))
                        .map(|(i, r)| (i, (r.t0, r.t1)))
                        .filter(|(_, (x, y))| *x < b && *y > a)
                        .collect();
                    let first = calls.first().map(|(i, _)| *i);
                    if col == SLOT_WAIT || first.is_some() {
                        let left = spread(col, (a, b.min(end)), calls.into_iter(), &mut held);
                        if col == SLOT_WAIT {
                            let key = (or_s(p, "feature"), task.clone());
                            out.placed
                                .extend(left.into_iter().map(|s| (key.clone(), s)));
                        }
                        // counted once, under the call it began in
                        if let Some(i) = first {
                            rans[i].extend(ran);
                        }
                        continue;
                    }
                }
                out.loose.0 += 1;
                out.loose.1 += b - a;
                if is(p, "step", "slot-wait") {
                    out.loose_waits.push((a, b));
                }
            }
            _ => {}
        }
    }
    for ((r, spans), mut ran) in out.runs.iter_mut().zip(held).zip(rans) {
        ran.shrink_to_fit();
        r.split = Split {
            ran,
            ..Split::of(&spans)
        };
    }
    Ok(())
}

#[cfg(test)]
#[path = "ran_tests.rs"]
mod tests;
