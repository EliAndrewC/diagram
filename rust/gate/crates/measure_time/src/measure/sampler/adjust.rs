// THE BUILDER COUNT ADJUSTS ITSELF (feature 461 T231; the GM 2026-11-30, on contention between containers; on 2026-11-30 the
// session stepped from four builders to three by hand when the GM's other container ran). After each sample the sampler asks
// [`decide`] over the samples of the last [`HOST_UP_S`], and a step is written to the stepped count the queue's count reads
// (`l7r_shared::builder_auto`), a `knob` line of the lane's log (`knob` `builders-auto`, `from`, `to`, `why`, `who` the sampler,
// and its `figures`, as `make builders-set`'s line is written) and a line of `sampler.log`.
//
// - DOWN ONE while another container is busy - any `others` entry's CPU over [`OTHER_CPU_CORES`]; its io full avg60 is only
//   reported, in the step's words (470 T144: on 2026-12-05 at 22:04:36Z and 22:36:06Z the count stepped down on two containers
//   at 0.11 and 0.02 cores, io full avg60 7.0% and 3.4%, while the GM says none was active - an idle container's io wait is the
//   host's, which 470 T118 found is this container's own) - or while the host's io full avg300 has stayed over
//   [`HOST_DOWN_PCT`] for [`HOST_DOWN_S`] (461 T159's stop).
//   With the tiers' knob `host-io-report-only` on (470 T119) the host's io is only reported - on the row and in the up's words -
//   stepping nothing down and holding no up, so a host step owed is given back at once ([`decide_rule`]): 470 T118 measured
//   that the line predicts no slower builder (check spans 0.98 of their group's median over it, task minutes Spearman 0.02
//   over 170 tasks) and that a step-down does not lower it - the io is this container's own lane gate and tier
//   (`docs/records/measurements/2026-12-04/470-t118-host-io-line/`).
// - DOWN ONE, too, while the pool trees' build-slot waits a tree-hour have stayed over [`SLOT_LINE`] for [`SLOT_DOWN_S`] (461
//   T244): under the three tiers the host runs at its build-slot ceiling - 672 min of slot waits in the 14.8 h after the switch
//   against 16.5 min in the night's 10 h (461 T242) - so a builder past it adds waiting, not throughput. The reading is the
//   waits of the last [`SLOT_RATE_S`] (`slots.rs`) over the trees held in its samples, put on the sample's row as `slot_wait`.
//   With the tiers' knob `slot-wait-report-only` on (470 T106; the GM's 5-builder trial, judged on task throughput alone, "slot
//   waits and step-downs are reported, not deciding") the reading is only reported - on the row and in `make sampler-report` -
//   stepping nothing down and holding no up, so a slot step owed is given back at once ([`decide_rule`]).
// - NO STEP ON MEMORY (477 T631): the count stepped down while the shared cap left less room than a compile's peak plus a margin
//   (461 T257) and while the handout's memory reading stayed past its line (470 T38), and back up on their mirror (470 T61). Both
//   retired with the handout's line: a builder held adds 0.10 GiB on the mean, the rustc-0 floor does not rise from 0 to 5 trees,
//   and the compiles that fill the cap are bounded by the build slots' fixed -j (477 T628), never by the count
//   (`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`). A memory step a record still owes is given back
//   at once, as a reading reported only gives its own back.
// - DOWN ONE AT ONCE ON A LOWERED LIMIT (489 T76, `limit.rs`; the GM 2026-12-18, who lowers the containers' 10 GiB to 8 for a screen
//   share): while the limit is under the 10 GiB every count was measured at, one step is owed to memory, taken with no gap waited;
//   a further one each gap while the memory in use is over the limit less 3 GiB. The first is given back once the limit is whole
//   again, a further one once use has stayed under that margin for [`MEM_UP_S`]. At the whole limit T631's rule above stands.
// - DOWN ONE, too, at once, while the container's process slots (463 T108; the sample's `pids`) are past
//   `l7r_shared::pids::DOWN_FRAC` of `pids.max`: at 2026-12-01 17:24Z they reached the 2,048 limit, five hook suites failed to
//   fork and the correctness tier deadlocked for 77 minutes. Unread or unlimited is no reading, never short.
// - UP ONE once no other container has been busy for [`QUIET_S`], the host's io full avg300 has stayed under [`HOST_UP_PCT`] for
//   [`HOST_UP_S`], the slot waits under [`SLOT_LINE`] for [`SLOT_UP_S`] (no tree held is no reading, never over) and the process
//   slots under their line for [`PIDS_UP_S`].
// - UP ONE, too, where a step down on any other reading is owed back (470 T62): each step down owes one to the first of its
//   reasons in [`Reason::ALL`]'s order - memory, the process slots, the host's io, another container busy, the build-slot waits:
//   the readings whose excess kills a process first, so a step memory took with another is never given back on the other's
//   calm - kept in the record's `owed`; while one is owed to a reason, the count steps back up once that reason's own
//   up reading - the mirror of its down - has held for its window and no step-down reading holds now: no other container busy for
//   [`QUIET_S`], the host's io full avg300 under [`HOST_UP_PCT`] for [`HOST_UP_S`], the slot waits not over [`SLOT_LINE`] for
//   [`SLOT_UP_S`], the process slots under their line for [`PIDS_UP_S`]. WHY: replayed over 2026-12-02's 4,571 samples, the
//   all-calm up held in 201, so the slot step of 03:44:43Z was never given back; on its own reading it comes back at 10:11:51Z,
//   the process-slot step of 03:06:52Z at 03:19:07Z (all-calm: 03:26:35Z). A step owed to a reason is given back by the all-calm
//   up too, the first reason owed in [`Reason::ALL`]'s order.
// - BETWEEN: never past the tiers' builders setting (`make builders-set`, the ceiling, read each sample) nor under
//   `builder_auto::FLOOR` (two), and no step within [`STEP_GAP_S`] of the last, so a pressure average sees a step before the next.
// - AN UNKNOWN READING of the others (`others_unknown`) is no other container seen: the host's own pressure, which includes
//   theirs, still steps the count down. A window held needs samples back to its start: a sampler started or rebuilt (its history
//   is in its memory) takes its history back from the rows of its own samples file ([`Adjuster::seeded`], 470 T61): since 470
//   T32 a sampler re-runs itself on every rebuild - 111 times in five hours on 2026-12-02, a median 7.6 min apart - so a history
//   held only in memory never filled the all-calm up's 20-minute window, while the at-once downs need none.
//
// Every threshold is a GUESS knob (`docs/process/audits/builder-count-auto.md`).

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use l7r_shared::builder_auto;
use l7r_shared::mem_limit;
use l7r_shared::memuse::gib;
use l7r_shared::pids::{self, Slots};

// Another container's CPU, cores, past which it is busy. GUESS (461 T231's line): a build uses many cores, a session at rest a
// fraction of one.
pub const OTHER_CPU_CORES: f64 = 2.0;
// The host's io full avg300, percent, over which the count steps down once it has stayed so [`HOST_DOWN_S`]. GUESS: 461 T159's
// stop.
pub const HOST_DOWN_PCT: f64 = 5.0;
// The seconds the host's io must stay over [`HOST_DOWN_PCT`]. GUESS (461 T231's line: "for 10 min").
pub const HOST_DOWN_S: u64 = 600;
// The host's io full avg300, percent, under which the count may step back up. GUESS (461 T231's line).
pub const HOST_UP_PCT: f64 = 3.0;
// The seconds the host's io must stay under [`HOST_UP_PCT`]. GUESS (461 T231's line: "under 3% for 20 min").
pub const HOST_UP_S: u64 = 1200;
// The seconds no other container may be busy before a step up. GUESS (461 T231's line: "when none has been for 10 min").
pub const QUIET_S: u64 = 600;
// The fewest seconds between two steps. GUESS: an avg300 needs about five minutes to show a step, so ten lets it settle.
pub const STEP_GAP_S: u64 = 600;
// The pool trees' build-slot wait minutes a tree-hour over which the count steps down, under which it may step up. GUESS: a
// builder waiting 10% of its time (470 T65; 461 T244 first set 3.0, 5%). At 3.0 the floor's own reading was over the line: on
// 2026-12-02 00:00-13:38Z the reading's median was 3.9 with 2 pool trees held (over 3.0 in 54% of 615 samples) and 5.2 with 3,
// and 37% of a builder's waiting was on slots the correctness tier, the lane and the clone held (20%, 13%, 5%), which no step
// removes; replayed under 470 T62's ups, 6.0 takes the day's mean count from 2.34 to 2.94 (2.80 with the readings scaled to
// the count), and the memory downs, first in [`Reason::ALL`], still step it (`docs/process/process-decisions.md`, 470 T65).
pub const SLOT_LINE: f64 = 6.0;
// The seconds of waits and samples one reading spans. GUESS: as long as the hold, so one wait of a few minutes cannot hold it.
pub const SLOT_RATE_S: u64 = 600;
// The seconds the reading must stay over [`SLOT_LINE`]. GUESS (461 T244's line: "for 10 min").
pub const SLOT_DOWN_S: u64 = 600;
// The seconds the reading must stay under [`SLOT_LINE`] before a step up. GUESS (461 T244's line, as the down's).
pub const SLOT_UP_S: u64 = 600;

// The seconds the process slots must stay at or under `l7r_shared::pids::DOWN_FRAC` of `pids.max` before a step up. GUESS (463
// T108, as the shared cap's room's was, 461 T257): a check run's fan-out lasts minutes, so a lull between two is not read as room.
pub const PIDS_UP_S: u64 = 600;
// PROCESS: GUESS
// The seconds the memory in use must stay within the lowered limit's margin before a further memory step is given back. GUESS
// (489 T76): as the process slots'.
pub const MEM_UP_S: u64 = 600;
// The bytes of the samples file's end a re-run reads its history from (470 T61): a row is about 1.6 KB, so the longest window's
// 121 rows at ten seconds are about 200 KB.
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
    // The container's process slots: `(pids.current, pids.max)`; none where unread or unlimited (463 T108).
    pub pids: Option<(u64, u64)>,
    // The memory in use and the limit it is held to: `(used, limit)`; none where either is unread (489 T76).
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

    // Whether the process slots are past `l7r_shared::pids::DOWN_FRAC` of their limit (unread: never).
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

// A reading that steps the count down, to which the step is owed back (470 T62).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    // Another container busy.
    Busy,
    // The host's io full avg300.
    Host,
    // The pool trees' build-slot waits.
    Slot,
    // A lowered memory limit (489 T76); at the whole one no reading steps on memory (477 T631), a step owed it given back at once.
    Mem,
    // The container's process slots.
    Pids,
}

impl Reason {
    // Every reason, in the order a step is owed to and given back by (the module's note).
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

    // The words of an older record's `why` that name it (a record before 470 T62 owes one to the first of [`Self::ALL`] named).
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

// The steps down owed back, by [`Reason`] (470 T61 for memory, 470 T62 for the rest).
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

    // One less owed to `reason` (none owed: as it was).
    #[must_use]
    fn less(mut self, reason: Reason) -> Self {
        self.0[reason.at()] = self.0[reason.at()].saturating_sub(1);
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

// A step: the count to, why, and the steps owed back after it (470 T61, T62).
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

// THE RULE (the module's note): `hist` the samples in time order, the last one now; `count` the count now, `ceiling` the tiers'
// setting, `last_step` when the last step was (none: never), `every` the interval, `owed` the steps down not yet given back, by
// reason.
#[must_use]
pub fn decide_owed(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last_step: Option<u64>,
    every: u64,
    owed: Owed,
) -> Option<Step> {
    decide_rule(hist, count, ceiling, last_step, every, owed, Deciding::ALL)
}

// Which readings decide a step ([`decide_rule`]); a reading that does not is only reported, stepping nothing down and holding
// nothing up, so a step owed to it is given back at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deciding {
    // The build-slot waits: false where the tiers' knob `slot-wait-report-only` is on (470 T106).
    pub slot: bool,
    // The host's io full avg300: false where the tiers' knob `host-io-report-only` is on (470 T119).
    pub host: bool,
}

impl Deciding {
    // Every reading deciding, the rule before the knobs.
    pub const ALL: Self = Self {
        slot: true,
        host: true,
    };

    // The knobs' setting in the clone whose git common directory is `common`.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        Self {
            slot: !l7r_shared::tiers::slot_wait_report_only(common),
            host: !l7r_shared::tiers::host_io_report_only(common),
        }
    }
}

// [`decide_owed`] with the readings `deciding` names: a build-slot or host-io reading the tiers' knobs report only (470 T106,
// T119) steps nothing down and holds nothing up - a step owed to it is given back at once.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one rule read top to bottom: the down's readings and words, then the up's (470 T61)"
)]
pub fn decide_rule(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last_step: Option<u64>,
    every: u64,
    owed: Owed,
    deciding: Deciding,
) -> Option<Step> {
    let now = hist.last()?;
    let floor = builder_auto::FLOOR.min(ceiling);
    let lowered = now.lowered();
    // 489 T76: the lowered limit's first step waits on no gap
    let mem_first = lowered && owed.get(Reason::Mem) == 0 && count > floor;
    if !mem_first && last_step.is_some_and(|t| now.at < t + STEP_GAP_S) {
        return None;
    }
    let mem_short = mem_first || now.mem_over();
    let host_hot = deciding.host
        && held(hist, now.at, HOST_DOWN_S, every, |s| {
            s.host300.is_some_and(|h| h > HOST_DOWN_PCT)
        });
    let slot_hot = deciding.slot
        && held(hist, now.at, SLOT_DOWN_S, every, |s| {
            s.slot.is_some_and(|r| r > SLOT_LINE)
        });
    let pids_short = now.pids_short();
    let down_now = !now.busy.is_empty() || host_hot || slot_hot || pids_short || mem_short;
    if count > floor && down_now {
        let mut why = String::new();
        if let (true, Some((used, limit))) = (mem_short, now.mem) {
            let _ = write!(
                why,
                "memory limit lowered to {} GiB: {} in use against its margin of {}",
                gib(limit),
                gib(used),
                gib(mem_limit::margin(limit))
            );
        }
        for (id, io, cores) in &now.busy {
            let _ = write!(why, "{}another container ({id}) busy: {cores:.2} cores (over {OTHER_CPU_CORES}), io full avg60 {io:.1}% (reported only)", if why.is_empty() { "" } else { "; " });
        }
        if host_hot {
            let _ = write!(
                why,
                "{}host io full avg300 over {HOST_DOWN_PCT}% for {} min ({:.1}% now)",
                if why.is_empty() { "" } else { "; " },
                HOST_DOWN_S / 60,
                now.host300.unwrap_or(0.0)
            );
        }
        if slot_hot {
            let _ = write!(
                why,
                "{}build-slot waits over {SLOT_LINE} min a tree-hour for {} min ({:.1} now)",
                if why.is_empty() { "" } else { "; " },
                SLOT_DOWN_S / 60,
                now.slot.unwrap_or(0.0)
            );
        }
        if let (true, Some(s)) = (pids_short, now.slots()) {
            let _ = write!(
                why,
                "{}the container's process slots: {} of {} tasks in use (pids.current), over {} of pids.max ({})",
                if why.is_empty() { "" } else { "; " },
                s.current,
                s.max.unwrap_or(0),
                pids::DOWN_FRAC,
                s.line(pids::DOWN_FRAC).unwrap_or(0)
            );
        }
        // in Reason::ALL's order
        let first = [
            mem_short,
            pids_short,
            host_hot,
            !now.busy.is_empty(),
            slot_hot,
        ]
        .iter()
        .position(|held| *held)
        .map_or(Reason::Mem, |i| Reason::ALL[i]);
        let owed = owed.plus(first);
        return Some(Step {
            to: count - 1,
            why,
            owed,
        });
    }
    let quiet = held(hist, now.at, QUIET_S, every, |s| s.busy.is_empty());
    let host_calm = !deciding.host
        || held(hist, now.at, HOST_UP_S, every, |s| {
            s.host300.is_some_and(|h| h < HOST_UP_PCT)
        });
    let slot_calm = !deciding.slot
        || held(hist, now.at, SLOT_UP_S, every, |s| {
            !s.slot.is_some_and(|r| r > SLOT_LINE)
        });
    let pids_roomy = held(hist, now.at, PIDS_UP_S, every, |s| !s.pids_short());
    let pids_now = now.slots().map_or_else(
        || "unread".to_owned(),
        |s| format!("{} of {}", s.current, s.max.unwrap_or(0)),
    );
    let slot_now = now
        .slot
        .map_or_else(|| "none".to_owned(), |r| format!("{r:.1}"));
    // 470 T106: the slot waits' words where they decide nothing
    let slot_said = if deciding.slot {
        format!(
            "build-slot waits under {SLOT_LINE} min a tree-hour for {} min ({slot_now} now)",
            SLOT_UP_S / 60
        )
    } else {
        format!("build-slot waits only reported, slot-wait-report-only on ({slot_now} now)")
    };
    // 470 T119: the host's io words where it decides nothing
    let host_now = now.host300.unwrap_or(0.0);
    let host_said = if deciding.host {
        format!(
            "host io full avg300 under {HOST_UP_PCT}% for {} min ({host_now:.1}% now)",
            HOST_UP_S / 60
        )
    } else {
        format!("host io full avg300 only reported, host-io-report-only on ({host_now:.1}% now)")
    };
    if count >= ceiling {
        return None;
    }
    // 489 T76: under a lowered limit its first step stays owed, so each step comes back on its own reading alone
    let mem_roomy = !lowered
        || (owed.get(Reason::Mem) > 1 && held(hist, now.at, MEM_UP_S, every, |s| !s.mem_over()));
    let mem_said = if lowered {
        format!("a memory step given back (489 T76): memory in use within the lowered limit's margin for {} min", MEM_UP_S / 60)
    } else {
        "a memory step given back (477 T631, 489 T76: the memory limit is not lowered)".to_owned()
    };
    if lowered || !(quiet && host_calm && slot_calm && pids_roomy) {
        if down_now {
            return None;
        }
        // 470 T62: each reason's own up reading, the mirror of its down, in Reason::ALL's order (memory's 470 T61's)
        let own = [
            (Reason::Mem, mem_roomy, mem_said),
            (Reason::Pids, pids_roomy, format!("a process-slot step given back (470 T62): process slots under {} of pids.max for {} min ({pids_now} now)", pids::DOWN_FRAC, PIDS_UP_S / 60)),
            (Reason::Host, host_calm, format!("a host-io step given back (470 T62): {host_said}")),
            (Reason::Busy, quiet, format!("a busy-container step given back (470 T62): no other container busy for {} min", QUIET_S / 60)),
            (Reason::Slot, slot_calm, format!("a build-slot step given back (470 T62): {slot_said}")),
        ];
        return own
            .into_iter()
            .find(|(r, calm, _)| *calm && owed.get(*r) > 0)
            .map(|(r, _, said)| Step {
                to: count + 1,
                why: format!("{said}, no step-down reading held ({} owed)", owed.get(r)),
                owed: owed.less(r),
            });
    }
    let first = Reason::ALL
        .into_iter()
        .find(|r| owed.get(*r) > 0)
        .unwrap_or(Reason::Mem);
    Some(Step {
        to: count + 1,
        why: format!("no other container busy for {} min, {host_said}, {slot_said} and process slots under {} of pids.max for {} min ({pids_now} now)", QUIET_S / 60, pids::DOWN_FRAC, PIDS_UP_S / 60),
        owed: owed.less(first),
    })
}

// The adjuster's state across samples: the history and the build-slot waits read so far.
#[derive(Default)]
pub struct Adjuster {
    pub hist: Vec<Seen>,
    pub slots: slots::Waits,
    // The memory limit as last read (489 T76).
    pub limit: limit::Limit,
}

impl Adjuster {
    // An adjuster with no history: its first sample takes the event logs' ends.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // An adjuster whose history is the rows of the samples file `samples` in the longest window before `at` (the module's note,
    // 470 T61): a row that does not read, or names no time, is skipped; none where the file is unread.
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
                .and_then(l7r_shared::iso::parse)
                .map(|t| t as u64);
            if when.is_some_and(|t| t < at) {
                // whatever its age: a limit changed while no sampler ran is said by the next (489 T76)
                a.limit.read(&row);
            }
            if let Some(t) = when.filter(|t| *t >= from && *t < at) {
                a.hist.push(seen(&row, t));
            }
        }
        a
    }

    // The sample `row` at `at` given its `slot_wait` reading (461 T244): the pool trees' wait minutes in the last
    // [`SLOT_RATE_S`], over the tree-hours its samples held, this one's included.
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

    // After the sample `row` at `at`: its build-slot reading added to it, the history kept to [`HOST_UP_S`], the rule asked
    // against the stepped count under `common` (none: the ceiling), and a step recorded. What it said, for `sampler.log`; none
    // where no step.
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
        let last_step = record.as_ref().and_then(|r| r["at"].as_u64());
        let owed = record
            .as_ref()
            .map_or_else(Owed::default, owed_of)
            .capped(ceiling - count);
        let step = decide_rule(
            &self.hist,
            count,
            ceiling,
            last_step,
            every,
            owed,
            Deciding::of(common),
        );
        let to = step.as_ref().map_or(count, |s| s.to);
        let told = limit::tell(common, at, (was, self.limit.now()), (count, to, ceiling));
        let stepped = step.map(|s| write(common, row, at, count, ceiling, &s));
        let said: Vec<String> = told.into_iter().chain(stepped).collect();
        (!said.is_empty()).then(|| said.join("\n"))
    }
}

// The steps a record owes back, by reason: its `owed` (470 T62); else its `mem_owed` (470 T61) as memory's; else (an older record)
// one, where it was a step down, to the first reason its `why` names.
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

// A step recorded (the module's note); the line it says.
fn write(common: &Path, row: &Value, at: u64, from: usize, ceiling: usize, step: &Step) -> String {
    let utc = super::utc(at);
    let figures = json!({"host": row.get("host"), "own": row.get("own"), "others": row.get("others"),
        "others_unknown": row.get("others_unknown"), "slot_wait": row.get("slot_wait"), "shared": row.get("shared"), "limit": row.get("limit"), "pids": row.get("pids")});
    let rec = json!({"count": step.to, "ceiling": ceiling, "at": at, "utc": utc, "from": from, "why": step.why, "owed": step.owed.json(), "mem_owed": step.owed.get(Reason::Mem), "figures": figures});
    let _ = std::fs::write(builder_auto::path(common), format!("{rec}\n"));
    let line = json!({"knob": "builders-auto", "from": from.to_string(), "to": step.to.to_string(), "why": step.why,
        "who": "the sampler (461 T231)", "ceiling": ceiling, "figures": figures});
    let logged = l7r_shared::lane_log::write::append(common, &utc, "knob", &line)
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
