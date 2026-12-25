// The builder count adjusts itself, so that other work on the host, or a limit that is lowered, does not wait for someone to step
// the count by hand. After each sample the sampler asks [`decide_rule`] over the samples of the last [`HOST_UP_S`]. A step is
// written to the stepped count that the queue reads (`l7r_lane::builder_auto`), to the lane's log as a `knob` line of
// `builders-auto` with its reason and figures, and to `sampler.log`.
//
// Down one, while any of these holds:
//
// - Another container is busy: its CPU is over [`OTHER_CPU_CORES`]. Its io wait is only reported, in the step's words, because an
//   idle container's io wait is the host's, and that is mostly this container's own work.
// - The host's io full avg300 has stayed over [`HOST_DOWN_PCT`] for [`HOST_DOWN_S`]. With the tiers' knob `host-io-report-only` on,
//   this reading is only reported: measured, it predicted no slower builder, and a step down did not lower it.
// - The pool trees' build-slot waits a tree-hour have stayed over [`SLOT_LINE`] for [`SLOT_DOWN_S`]: a builder more than the build
//   slots can serve adds waiting and no throughput. The reading is the waits of the last [`SLOT_RATE_S`] (`slots.rs`) over the
//   trees held in its samples, put on the sample's row as `slot_wait`. With the tiers' knob `slot-wait-report-only` on it is only
//   reported, for a count that is judged on task throughput alone.
// - The container's process slots (the sample's `pids`) are past `l7r_base::pids::DOWN_FRAC` of `pids.max`: at the limit nothing
//   can fork, and the checks fail or hang. Taken at once. Unread or unlimited is never short.
// - The memory limit is lowered (`limit.rs`), under the `mem_limit::FULL` that every count was measured at. The first step waits
//   for no gap since the last; a further one is taken after each gap while the memory in use is over the lowered limit's margin.
//
// At the whole limit no step is taken on memory. A held builder adds about 0.1 GiB on the mean, and the compiles that fill the
// memory are bounded by the build slots, never by the count.
//
// Up, once all is calm: no other container busy for [`QUIET_S`], the host's io full avg300 under [`HOST_UP_PCT`] for
// [`HOST_UP_S`], the slot waits not over [`SLOT_LINE`] for [`SLOT_UP_S`] (no tree held is no reading, never over), the process
// slots under their line for [`PIDS_UP_S`] and the memory limit whole for [`MEM_UP_S`].
//
// Up, too, where a step down is owed back. All is calm at once so seldom that a step might otherwise never be given back, so
// each step down owes one to its reason (the record's `owed`), and it is cleared once that reason's own part of the calm above
// has held and no step-down reading holds now. A step with several reasons is owed to the first in [`Reason::ALL`]'s order, the
// readings whose excess kills a process first, so that a step memory took is never given back on another reading's calm. While
// the memory limit is lowered its first step stands, and the further ones clear once use has stayed within the margin for
// [`MEM_UP_S`]. A step owed to a reading that is only reported is cleared at once.
//
// A step up goes the whole way: to the ceiling less the steps whose reason has not cleared. One builder a gap left places empty
// for most of an hour after a cause had gone. The tiers' knob `step-up-builders`, where it is not 0, is the most one step up adds.
//
// The count never goes past the tiers' builders setting (`make builders-set`, the ceiling, read each sample) nor under
// `builder_auto::FLOOR`. No step comes within [`STEP_GAP_S`] of the last, so that a pressure average shows one step before the
// next, but for two: that first memory step, and a step down after a step up, since the climb may have been too large.
//
// Where the others cannot be read (`others_unknown`) no other container is seen; the host's own pressure, which includes theirs,
// still counts. A reading held for a window needs samples back to the window's start. A sampler re-runs itself on every rebuild,
// which can come every few minutes, so a history held in its memory alone would never fill the longest window; it takes its history
// back from its own samples file ([`Adjuster::seeded`]).
//
// Every threshold is a GUESS knob (`docs/process/audits/builder-count-auto.md`).

use std::path::Path;

use serde_json::{json, Value};

use l7r_base::pids::{self, Slots};
use l7r_gate_memory::mem_limit;
use l7r_gate_memory::memuse::gib;
use l7r_lane::builder_auto;

// Another container's CPU, cores, past which it is busy. GUESS: a build uses many cores, a session at rest a fraction of one.
pub const OTHER_CPU_CORES: f64 = 2.0;
// The host's io full avg300, percent, over which the count steps down once it has stayed so [`HOST_DOWN_S`]. GUESS.
pub const HOST_DOWN_PCT: f64 = 5.0;
// The seconds the host's io must stay over [`HOST_DOWN_PCT`]. GUESS.
pub const HOST_DOWN_S: u64 = 600;
// The host's io full avg300, percent, under which the count may step back up. GUESS.
pub const HOST_UP_PCT: f64 = 3.0;
// The seconds the host's io must stay under [`HOST_UP_PCT`]. GUESS.
pub const HOST_UP_S: u64 = 1200;
// The seconds no other container may be busy before a step up. GUESS.
pub const QUIET_S: u64 = 600;
// The fewest seconds between two steps. GUESS: an avg300 needs about five minutes to show a step, so ten lets it settle.
pub const STEP_GAP_S: u64 = 600;
// The pool trees' build-slot wait minutes a tree-hour over which the count steps down, and under which it may step up. GUESS: a
// builder waiting 10% of its time. Half of that was too low: with only the floor's two trees held the reading's median was 3.9, and
// over a third of a builder's waiting was on slots held by the correctness tier, the lane and the clone, which no step of the count
// frees.
pub const SLOT_LINE: f64 = 6.0;
// The seconds of waits and samples one reading spans. GUESS: as long as the hold, so one wait of a few minutes cannot hold it.
pub const SLOT_RATE_S: u64 = 600;
// The seconds the reading must stay over [`SLOT_LINE`]. GUESS.
pub const SLOT_DOWN_S: u64 = 600;
// The seconds the reading must stay under [`SLOT_LINE`] before a step up. GUESS: as the down's.
pub const SLOT_UP_S: u64 = 600;

// The seconds the process slots must stay at or under `l7r_base::pids::DOWN_FRAC` of `pids.max` before a step up. GUESS: a check
// run's fan-out lasts minutes, so a lull between two is not read as room.
pub const PIDS_UP_S: u64 = 600;
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
// The seconds the memory in use must stay within the lowered limit's margin before a further memory step is given back, and the
// limit must have been whole before the first is. GUESS: as the process slots'.
pub const MEM_UP_S: u64 = 600;
// The bytes at the samples file's end that a re-run reads its history from. A row is a few kB at most, so the 121 rows of the
// longest window at ten seconds are well inside it.
const SEED_BYTES: u64 = 1 << 20;

// One sample as the adjuster reads it: when, the host's io full avg300, and the busy others (none where unknown).
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub at: u64,
    pub host300: Option<f64>,
    // Each busy other container (its CPU over [`OTHER_CPU_CORES`]): its id, io full avg60 (reported only) and cores.
    pub busy: Vec<(String, f64, f64)>,
    // The pool trees held.
    pub held: usize,
    // The build-slot wait minutes a tree-hour of the last [`SLOT_RATE_S`]; none where no tree was held.
    pub slot: Option<f64>,
    // The container's process slots: `(pids.current, pids.max)`; none where unread or unlimited.
    pub pids: Option<(u64, u64)>,
    // The memory in use and the limit it is held to: `(used, limit)`; none where either is unread.
    pub mem: Option<(u64, u64)>,
}

impl Seen {
    // The process slots as read, where they are.
    fn slots(&self) -> Option<Slots> {
        self.pids.map(|(current, max)| Slots {
            current,
            max: Some(max),
        })
    }

    // Whether the process slots are past `l7r_base::pids::DOWN_FRAC` of their limit (unread: never).
    fn pids_short(&self) -> bool {
        self.slots().is_some_and(|s| s.over(pids::DOWN_FRAC))
    }

    // Whether the memory limit is lowered (unread: never).
    fn lowered(&self) -> bool {
        self.mem.is_some_and(|(_, limit)| limit < mem_limit::FULL)
    }

    // Whether the memory in use is over a lowered limit's margin.
    fn mem_over(&self) -> bool {
        self.lowered()
            && self
                .mem
                .is_some_and(|(used, limit)| used > mem_limit::margin(limit))
    }
}

// A sample's row read as [`Seen`] at `at`.
#[must_use]
pub fn seen(row: &Value, at: u64) -> Seen {
    let host300 = row["host"]["io_full"][2].as_f64();
    let busy = row["others"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|o| {
            let io = o["io_full"][1].as_f64().unwrap_or(0.0);
            let cores = o["cpu_cores"].as_f64().unwrap_or(0.0);
            (cores > OTHER_CPU_CORES)
                .then(|| (o["id"].as_str().unwrap_or("?").to_owned(), io, cores))
        })
        .collect();
    let held = row["held"].as_array().map_or(0, Vec::len);
    let slot = row["slot_wait"]["per_tree_hour"].as_f64();
    let pids = row["pids"]["current"]
        .as_u64()
        .zip(row["pids"]["max"].as_u64());
    let mem = row["mem_use"]["used"]
        .as_u64()
        .zip(row.as_object().and_then(mem_limit::of_row));
    Seen {
        at,
        host300,
        busy,
        held,
        slot,
        pids,
        mem,
    }
}

// A reading that steps the count down, to which the step is owed back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    // Another container busy.
    Busy,
    // The host's io full avg300.
    Host,
    // The pool trees' build-slot waits.
    Slot,
    // A lowered memory limit. At the whole one no reading steps on memory, and a step owed to it is given back at once.
    Mem,
    // The container's process slots.
    Pids,
}

impl Reason {
    // Every reason, in the order a step is owed to and given back by (the opening comment).
    pub const ALL: [Self; 5] = [Self::Mem, Self::Pids, Self::Host, Self::Busy, Self::Slot];

    // Its key in the record's `owed`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::Host => "host",
            Self::Slot => "slot",
            Self::Mem => "mem",
            Self::Pids => "pids",
        }
    }

    // Its name in a step up's words.
    const fn name(self) -> &'static str {
        match self {
            Self::Busy => "busy-container",
            Self::Host => "host-io",
            Self::Slot => "build-slot",
            Self::Mem => "memory",
            Self::Pids => "process-slot",
        }
    }

    // The words of a record's `why` that name it, for a record that holds no `owed`: that one owes a step to the first of
    // [`Self::ALL`] named.
    const fn words(self) -> &'static [&'static str] {
        match self {
            Self::Busy => &["another container ("],
            Self::Host => &["host io full avg300 over"],
            Self::Slot => &["build-slot waits over"],
            Self::Mem => &[
                "shared memory cap",
                "handout's memory reading",
                "memory limit lowered",
            ],
            Self::Pids => &["the container's process slots"],
        }
    }

    const fn at(self) -> usize {
        match self {
            Self::Mem => 0,
            Self::Pids => 1,
            Self::Host => 2,
            Self::Busy => 3,
            Self::Slot => 4,
        }
    }
}

// The steps down owed back, by [`Reason`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Owed(pub [usize; 5]);

impl Owed {
    // `n` owed to `reason` alone.
    #[must_use]
    pub fn of(reason: Reason, n: usize) -> Self {
        let mut o = Self::default();
        o.0[reason.at()] = n;
        o
    }

    // The steps owed to `reason`.
    #[must_use]
    pub const fn get(&self, reason: Reason) -> usize {
        self.0[reason.at()]
    }

    // Every step owed.
    #[must_use]
    pub fn total(&self) -> usize {
        self.0.iter().sum()
    }

    // Kept to `most` in all, the last reasons in [`Reason::ALL`]'s order given up first.
    #[must_use]
    pub fn capped(mut self, most: usize) -> Self {
        for r in Reason::ALL.iter().rev() {
            let over = self.total().saturating_sub(most);
            let cut = over.min(self.0[r.at()]);
            self.0[r.at()] -= cut;
        }
        self
    }

    // One more owed to `reason`.
    #[must_use]
    fn plus(mut self, reason: Reason) -> Self {
        self.0[reason.at()] += 1;
        self
    }

    // `n` fewer owed, taken in [`Reason::ALL`]'s order and from no reason past what `stand` leaves it.
    #[must_use]
    fn less(mut self, n: usize, stand: &Self) -> Self {
        let mut left = n;
        for (owed, keep) in self.0.iter_mut().zip(stand.0) {
            let cut = left.min(owed.saturating_sub(keep));
            *owed -= cut;
            left -= cut;
        }
        self
    }

    // The record's `owed` object.
    #[must_use]
    pub fn json(&self) -> Value {
        Value::Object(
            Reason::ALL
                .iter()
                .map(|r| (r.key().to_owned(), json!(self.get(*r))))
                .collect(),
        )
    }
}

// A step: the count to, why, and the steps owed back after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub to: usize,
    pub why: String,
    pub owed: Owed,
}

// Whether every sample of `hist` in the `window` seconds before `now` holds `ok`, and the history reaches back that far (its
// first sample within `every` of the window's start).
fn held(hist: &[Seen], now: u64, window: u64, every: u64, ok: impl Fn(&Seen) -> bool) -> bool {
    let from = now.saturating_sub(window);
    let reaches = hist.first().is_some_and(|f| f.at <= from + every);
    reaches && hist.iter().filter(|s| s.at >= from).all(ok)
}

// [`decide_owed`] with no step owed.
#[must_use]
pub fn decide(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last_step: Option<u64>,
    every: u64,
) -> Option<Step> {
    decide_owed(hist, count, ceiling, last_step, every, Owed::default())
}

// The rule with every reading deciding: `hist` the samples in time order, the last one now; `count` the count now, `ceiling` the
// tiers' setting, `last_step` when the last step, a step down, was (none: never), `every` the interval, `owed` the steps down not yet given back,
// by reason.
#[must_use]
pub fn decide_owed(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last_step: Option<u64>,
    every: u64,
    owed: Owed,
) -> Option<Step> {
    let last = last_step.map(|at| Last { at, up: false });
    decide_rule(hist, count, ceiling, last, every, owed, Deciding::ALL)
}

// What the tiers' knobs set of the rule ([`decide_rule`]). A reading that does not decide is only reported, stepping nothing down
// and holding nothing up, so a step owed to it is given back at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deciding {
    // The build-slot waits: false where the tiers' knob `slot-wait-report-only` is on.
    pub slot: bool,
    // The host's io full avg300: false where the tiers' knob `host-io-report-only` is on.
    pub host: bool,
    // The most builders one step up adds, 0 for all the way: the tiers' knob `step-up-builders`.
    pub climb: usize,
}

impl Deciding {
    // Every reading deciding and a step up the whole way, as with every knob at its default.
    // PROCESS: NONE
    pub const ALL: Self = Self {
        slot: true,
        host: true,
        climb: 0,
    };

    // The knobs' setting in the clone whose git common directory is `common`.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        Self {
            slot: !l7r_lane::tiers::slot_wait_report_only(common),
            host: !l7r_lane::tiers::host_io_report_only(common),
            climb: l7r_lane::tiers::step_up_builders(common),
        }
    }
}

// The last step: when, and whether it was up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    pub at: u64,
    pub up: bool,
}

impl Last {
    // The step a record was written at; none where it names no time.
    fn of(record: &Value) -> Option<Self> {
        let steps = record["from"].as_u64().zip(record["count"].as_u64());
        Some(Self {
            at: record["at"].as_u64()?,
            up: steps.is_some_and(|(from, to)| to > from),
        })
    }
}

// The rule of the opening comment, under the knobs `deciding` holds.
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
#[must_use]
pub fn decide_rule(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last: Option<Last>,
    every: u64,
    owed: Owed,
    deciding: Deciding,
) -> Option<Step> {
    let now = hist.last()?;
    let floor = builder_auto::FLOOR.min(ceiling);
    let gap = last.filter(|l| now.at < l.at + STEP_GAP_S);
    // the lowered limit's first step waits for no gap
    let mem_first = now.lowered() && owed.get(Reason::Mem) == 0 && count > floor;
    let over = over(hist, now, every, deciding, mem_first);
    if let Some(first) = Reason::ALL.into_iter().find(|r| over[r.at()]) {
        let waits = !mem_first && gap.is_some_and(|l| !l.up);
        return (count > floor && !waits).then(|| Step {
            to: count - 1,
            why: down_said(now, over),
            owed: owed.plus(first),
        });
    }
    if gap.is_some() || count >= ceiling {
        return None;
    }
    up(hist, now, (count, ceiling), every, owed, deciding)
}

// Which reasons step the count down now, in [`Reason::ALL`]'s order.
fn over(hist: &[Seen], now: &Seen, every: u64, deciding: Deciding, mem_first: bool) -> [bool; 5] {
    let host = deciding.host
        && held(hist, now.at, HOST_DOWN_S, every, |s| {
            s.host300.is_some_and(|h| h > HOST_DOWN_PCT)
        });
    let slot = deciding.slot
        && held(hist, now.at, SLOT_DOWN_S, every, |s| {
            s.slot.is_some_and(|r| r > SLOT_LINE)
        });
    let mem = mem_first || now.mem_over();
    [mem, now.pids_short(), host, !now.busy.is_empty(), slot]
}

// The words of a step down on the reasons `over` holds.
fn down_said(now: &Seen, over: [bool; 5]) -> String {
    let [mem, pids, host, _, slot] = over;
    let mut said = Vec::new();
    if let (true, Some((used, limit))) = (mem, now.mem) {
        said.push(format!(
            "memory limit lowered to {} GiB: {} in use against its margin of {}",
            gib(limit),
            gib(used),
            gib(mem_limit::margin(limit))
        ));
    }
    for (id, io, cores) in &now.busy {
        said.push(format!("another container ({id}) busy: {cores:.2} cores (over {OTHER_CPU_CORES}), io full avg60 {io:.1}% (reported only)"));
    }
    if host {
        let (min, pct) = (HOST_DOWN_S / 60, now.host300.unwrap_or(0.0));
        said.push(format!(
            "host io full avg300 over {HOST_DOWN_PCT}% for {min} min ({pct:.1}% now)"
        ));
    }
    if slot {
        let (min, rate) = (SLOT_DOWN_S / 60, now.slot.unwrap_or(0.0));
        said.push(format!(
            "build-slot waits over {SLOT_LINE} min a tree-hour for {min} min ({rate:.1} now)"
        ));
    }
    if let (true, Some(s)) = (pids, now.slots()) {
        said.push(format!(
            "the container's process slots: {} of {} tasks in use (pids.current), over {} of pids.max ({})",
            s.current,
            s.max.unwrap_or(0),
            pids::DOWN_FRAC,
            s.line(pids::DOWN_FRAC).unwrap_or(0)
        ));
    }
    said.join("; ")
}

// Which reasons' own up reading holds, the mirror of its down, in [`Reason::ALL`]'s order.
fn calm(hist: &[Seen], now: &Seen, every: u64, deciding: Deciding) -> [bool; 5] {
    let mem = held(hist, now.at, MEM_UP_S, every, |s| {
        if now.lowered() {
            !s.mem_over()
        } else {
            !s.lowered()
        }
    });
    let pids = held(hist, now.at, PIDS_UP_S, every, |s| !s.pids_short());
    let host = !deciding.host
        || held(hist, now.at, HOST_UP_S, every, |s| {
            s.host300.is_some_and(|h| h < HOST_UP_PCT)
        });
    let busy = held(hist, now.at, QUIET_S, every, |s| s.busy.is_empty());
    let slot = !deciding.slot
        || held(hist, now.at, SLOT_UP_S, every, |s| {
            !s.slot.is_some_and(|r| r > SLOT_LINE)
        });
    [mem, pids, host, busy, slot]
}

// The step up of `(count, ceiling)`, no step-down reading holding: to the ceiling less the steps that stand, at most
// `deciding.climb` more where that is not 0. None where not all is calm and no reason owed has cleared.
fn up(
    hist: &[Seen],
    now: &Seen,
    (count, ceiling): (usize, usize),
    every: u64,
    mut owed: Owed,
    deciding: Deciding,
) -> Option<Step> {
    let calm = calm(hist, now, every, deciding);
    let all = calm.iter().all(|c| *c);
    // under a lowered limit its first step stands, owed even where the count was at the floor and took none
    let first = usize::from(now.lowered());
    let mem = Reason::Mem.at();
    owed.0[mem] = owed.0[mem].max(first);
    let mut stand = owed;
    for (n, calm) in stand.0.iter_mut().zip(calm) {
        *n = if calm { 0 } else { *n };
    }
    stand.0[mem] = stand.0[mem].max(first);
    if !all && stand == owed {
        return None;
    }
    let room = ceiling.saturating_sub(count + stand.total());
    let by = match deciding.climb {
        0 => room,
        most => room.min(most),
    };
    let left = owed.less(by, &stand);
    (by > 0).then(|| Step {
        to: count + by,
        why: up_said(now, deciding, all, &owed, &left),
        owed: left,
    })
}

// The words of a step up that takes the steps `owed` to `left`: every reading's where `all` is calm at the whole limit, else those
// of the reasons given back.
fn up_said(now: &Seen, deciding: Deciding, all: bool, owed: &Owed, left: &Owed) -> String {
    let said = calm_said(now, deciding);
    let [mem, pids, host, busy, slot] = &said;
    if all && !now.lowered() {
        return format!("{busy}, {host}, {slot} and {pids}");
    }
    let mut back: Vec<String> = Reason::ALL
        .into_iter()
        .filter(|r| left.get(*r) < owed.get(*r))
        .map(|r| format!("a {} step given back: {}", r.name(), said[r.at()]))
        .collect();
    if back.is_empty() {
        back.push(format!("room under the recorded count: {mem}"));
    }
    let n = owed.total();
    format!("{}, no step-down reading held ({n} owed)", back.join("; "))
}

// The words of each reason's own up reading, in [`Reason::ALL`]'s order; a reading that is only reported says so.
fn calm_said(now: &Seen, deciding: Deciding) -> [String; 5] {
    let min = MEM_UP_S / 60;
    let mem = if now.lowered() {
        format!("memory in use within the lowered limit's margin for {min} min")
    } else {
        format!("the memory limit whole for {min} min")
    };
    let pids_now = now.slots().map_or_else(
        || "unread".to_owned(),
        |s| format!("{} of {}", s.current, s.max.unwrap_or(0)),
    );
    let pids = format!(
        "process slots under {} of pids.max for {} min ({pids_now} now)",
        pids::DOWN_FRAC,
        PIDS_UP_S / 60
    );
    let host_now = now.host300.unwrap_or(0.0);
    let host = if deciding.host {
        let min = HOST_UP_S / 60;
        format!("host io full avg300 under {HOST_UP_PCT}% for {min} min ({host_now:.1}% now)")
    } else {
        format!("host io full avg300 only reported, host-io-report-only on ({host_now:.1}% now)")
    };
    let busy = format!("no other container busy for {} min", QUIET_S / 60);
    let slot_now = now
        .slot
        .map_or_else(|| "none".to_owned(), |r| format!("{r:.1}"));
    let slot = if deciding.slot {
        let min = SLOT_UP_S / 60;
        format!("build-slot waits under {SLOT_LINE} min a tree-hour for {min} min ({slot_now} now)")
    } else {
        format!("build-slot waits only reported, slot-wait-report-only on ({slot_now} now)")
    };
    [mem, pids, host, busy, slot]
}

// The adjuster's state across samples: the history and the build-slot waits read so far.
#[derive(Default)]
pub struct Adjuster {
    pub hist: Vec<Seen>,
    pub slots: slots::Waits,
    // The memory limit as last read.
    pub limit: limit::Limit,
}

impl Adjuster {
    // An adjuster with no history: its first sample takes the event logs' ends.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // An adjuster whose history is the rows of the samples file `samples` in the longest window before `at`, for a sampler that was
    // just started or re-run. A row that does not read, or names no time, is skipped; the history is empty where the file cannot be
    // read.
    #[must_use]
    pub fn seeded(samples: &Path, at: u64, every: u64) -> Self {
        use std::io::{Read as _, Seek as _, SeekFrom};
        let mut a = Self::new();
        let Ok(mut file) = std::fs::File::open(samples) else {
            return a;
        };
        let len = file.metadata().map_or(0, |m| m.len());
        let _ = file.seek(SeekFrom::Start(len.saturating_sub(SEED_BYTES)));
        let mut bytes = Vec::new();
        let _ = file.read_to_end(&mut bytes);
        let from = at.saturating_sub(HOST_UP_S + every);
        for line in String::from_utf8_lossy(&bytes).lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "epoch seconds of a sample's own time"
            )]
            let when = row["utc"]
                .as_str()
                .and_then(l7r_base::iso::parse)
                .map(|t| t as u64);
            if when.is_some_and(|t| t < at) {
                // whatever its age: a limit changed while no sampler ran is said by the next
                a.limit.read(&row);
            }
            if let Some(t) = when.filter(|t| *t >= from && *t < at) {
                a.hist.push(seen(&row, t));
            }
        }
        a
    }

    // The sample `row` at `at` given its `slot_wait` reading: the pool trees' wait minutes in the last [`SLOT_RATE_S`], over the
    // tree-hours its samples held, this one's included.
    fn slot_reading(&mut self, common: &Path, row: &mut Value, at: u64, every: u64) {
        self.slots.scan(common);
        #[expect(
            clippy::cast_precision_loss,
            reason = "epoch seconds and sample counts are far under 2^52"
        )]
        let (now, from) = (at as f64, at.saturating_sub(SLOT_RATE_S) as f64);
        self.slots.prune(from);
        let wait_min = self.slots.within(from, now) / 60.0;
        let held_now = row["held"].as_array().map_or(0, Vec::len);
        let tree_s: usize = self
            .hist
            .iter()
            .filter(|s| s.at > at.saturating_sub(SLOT_RATE_S) && s.at < at)
            .map(|s| s.held)
            .sum::<usize>()
            + held_now;
        #[expect(
            clippy::cast_precision_loss,
            reason = "epoch seconds and sample counts are far under 2^52"
        )]
        let tree_h = (tree_s as f64) * (every as f64) / 3600.0;
        let per = (tree_h > 0.0).then(|| wait_min / tree_h);
        if let Some(fields) = row.as_object_mut() {
            fields.insert(
                "slot_wait".to_owned(),
                json!({"per_tree_hour": per, "wait_min": wait_min, "tree_h": tree_h, "window_s": SLOT_RATE_S, "line": SLOT_LINE}),
            );
        }
    }

    // After the sample `row` at `at`: its build-slot reading added to it, the history kept to [`HOST_UP_S`], the rule asked against
    // the stepped count under `common` (none: the ceiling), and a step recorded. What it said, for `sampler.log`; none where there
    // was no step and the memory limit did not change.
    pub fn after(
        &mut self,
        common: &Path,
        row: &mut Value,
        at: u64,
        ceiling: usize,
        every: u64,
    ) -> Option<String> {
        self.slot_reading(common, row, at, every);
        let was = self.limit.now();
        self.limit.read(row);
        self.limit.put(row);
        self.hist.push(seen(row, at));
        let keep_from = at.saturating_sub(HOST_UP_S + every);
        self.hist.retain(|s| s.at >= keep_from);
        let record = builder_auto::record(common);
        let stepped = record
            .as_ref()
            .and_then(|r| r["count"].as_u64())
            .and_then(|n| usize::try_from(n).ok());
        let count = stepped.unwrap_or(ceiling).min(ceiling);
        let last = record.as_ref().and_then(Last::of);
        let owed = record
            .as_ref()
            .map_or_else(Owed::default, owed_of)
            .capped(ceiling - count);
        let deciding = Deciding::of(common);
        let step = decide_rule(&self.hist, count, ceiling, last, every, owed, deciding);
        let to = step.as_ref().map_or(count, |s| s.to);
        let told = limit::tell(
            common,
            at,
            (was, self.limit.now()),
            (count, to, ceiling),
            deciding.climb,
        );
        let stepped = step.map(|s| write(common, row, at, count, ceiling, &s));
        let said: Vec<String> = told.into_iter().chain(stepped).collect();
        (!said.is_empty()).then(|| said.join("\n"))
    }
}

// The steps a record owes back, by reason: its `owed`, else its `mem_owed` as memory's. A record with neither owes one, where it
// was a step down, to the first reason its `why` names.
fn owed_of(record: &Value) -> Owed {
    let n = |v: &Value| v.as_u64().map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    if record["owed"].is_object() {
        return Owed(Reason::ALL.map(|r| n(&record["owed"][r.key()]).unwrap_or(0)));
    }
    if let Some(mem) = n(&record["mem_owed"]) {
        return Owed::of(Reason::Mem, mem);
    }
    let why = record["why"].as_str().unwrap_or("");
    let down = record["from"].as_u64() > record["count"].as_u64();
    Reason::ALL
        .into_iter()
        .filter(|_| down)
        .find(|r| r.words().iter().any(|w| why.contains(w)))
        .map_or_else(Owed::default, |r| Owed::of(r, 1))
}

// A step recorded where the opening comment says; the line it says for `sampler.log`.
fn write(common: &Path, row: &Value, at: u64, from: usize, ceiling: usize, step: &Step) -> String {
    let utc = super::utc(at);
    let figures = json!({"host": row.get("host"), "own": row.get("own"), "others": row.get("others"),
        "others_unknown": row.get("others_unknown"), "slot_wait": row.get("slot_wait"), "shared": row.get("shared"), "limit": row.get("limit"), "pids": row.get("pids")});
    let rec = json!({"count": step.to, "ceiling": ceiling, "at": at, "utc": utc, "from": from, "why": step.why, "owed": step.owed.json(), "mem_owed": step.owed.get(Reason::Mem), "figures": figures});
    let _ = std::fs::write(builder_auto::path(common), format!("{rec}\n"));
    let line = json!({"knob": "builders-auto", "from": from.to_string(), "to": step.to.to_string(), "why": step.why,
        "who": "the sampler (461 T231)", "ceiling": ceiling, "figures": figures});
    let logged = l7r_lane::lane_log::write::append(common, &utc, "knob", &line)
        .err()
        .map_or_else(String::new, |e| format!(" (the lane's log: {e})"));
    format!(
        "{utc} builders {from} -> {} (ceiling {ceiling}): {}{logged}",
        step.to, step.why
    )
}

pub mod limit;
pub mod slots;

#[cfg(test)]
mod tests;
