// THE BUILD SLOT (feature 451 T284; the GM 2026-11-26: "wouldn't it be better to address that with some synchronization rather than
// pre-emptively limiting builders just in case?"): nothing kept two trees' compiles apart, so the number of builders at once was capped
// by the chance that their compiles coincide. Measured 2026-11-26 over the three-builder run's samples and the checks' `Phase` lines
// (`docs/records/measurements/2026-11-26/builder-count/slot-coincide.py`): every one of the twelve highest memory samples (5.9-6.4 GiB
// anonymous of the container's 10) and seven of the eight highest counts of rustc (39-46) fell where all three trees were in a
// coverage build at once, 1,396 of the window's 2,602 s; one tree's own checks never ran two compiling cargo calls at once.
//
// So each cargo call that compiles - a coverage build, a test build, a `cargo test`, clippy, a stage's `cargo run`; never `cargo fmt`,
// which compiles nothing - holds one of `L7R_BUILD_SLOTS` slots for its length, machine-wide: the `flock` of a file `slot-<i>` under
// `~/.cache/l7r-build-slots/` (`L7R_BUILD_SLOT_DIR`), outside every tree, so a builder's checks and a landing's gate take the same
// ones. The lock is the open file's: a holder that dies, killed or not, frees its slot with no daemon and nothing to clear by hand.
// (A slot just let go may read held for a moment more: a child another thread is starting holds a copy of the open file until its
// exec. A waiter's next look finds it free; seen 2026-11-26 in the slot's own tests under three builders' load.)
//
// NEVER A DEADLOCK, NEVER A REFUSAL: a call holds one slot and waits for no second (but a workspace coverage build, which takes
// every slot in one order, so no two callers each hold one the other waits for: `take_every`, 470 T48); the cargo it starts carries `L7R_BUILD_SLOT_HELD`,
// so a gate run inside it (a crate's tests that run the checks) takes none; and the slot is throughput, not correctness, so a
// directory that cannot be made, a `flock` that cannot start and a wait past the ceiling - once no holder is a live compile of
// another process, `slot/hung.rs` (477 T628) - each let the call run without one, said on stderr. `L7R_BUILD_SLOTS=0` is no slot at all.
//
// THE WAIT IS BOOKED: a call that waited writes one `Phase` line, `slot-wait`, which `make task-time` books as `waiting on a build
// slot` ahead of the compile it precedes, and says so on stderr each minute it lasts. A wait on a SCRATCH directory - `L7R_BUILD_SLOT_DIR`
// set away from `~/.cache/l7r-build-slots`, as a measurement script sets it to hold slots on purpose - is marked `"scratch": true`, on
// its `slot-small` line too, and booked to no category (feature 451 T426: 221.9 of 283.5 s booked as waiting from 2026-11-27 00:20Z
// to 03:30Z were T355's scripted holds, `docs/records/measurements/2026-11-27/slot-waits/results.md`).
//
// THE SMALL LANE (feature 451 T347). A builder's test build of one crate after a body edit waited its turn behind coverage builds:
// four runs of `rust/gate/crates/reviews` waited 57.3, 18.2, 2.5 and 34.9 s for a slot for compiles of 2.3 to 4.0 s. Measured
// 2026-11-26 (`docs/records/measurements/2026-11-26/small-build-memory/results.md`): a test build that compiles ONE crate alone, its
// dependencies fresh, is 0.19-0.64 GiB anonymous after a body edit and 1.42 GiB at the most (every source of the largest crate),
// two rustc at once, where a slot's own kind of build is 2.0 GiB a tree and 12 rustc. So a build the
// tool can tell is of that class before it starts (`kept/alone.rs`) takes a lane of its own, `L7R_BUILD_SLOTS_SMALL` wide
// (files `small-<i>` beside the `slot-<i>`), and never a place in the wide queue: it waits only behind others of its kind (and,
// since T425, below, takes a wide slot only where one is free). A lane, not a skip:
// it bounds wrong tellings at one more large build a place, which no slot at all would not. A build the telling cannot vouch for takes a
// wide slot as before, and so does every build where the lane is `0`; with no wide slots (`L7R_BUILD_SLOTS=0`, a run under a
// holder) there is no lane either. A wait in the lane is a `slot-wait` line like any other; each build that took the lane writes a
// `slot-small` line, its span the wait for it, which the readers book to no category, so it is there to count.
//
// THE LANE IS TWO WIDE (489 T57, the GM's go-ahead of 2026-12-18; one wide until then). Measured 2026-12-17T21:00Z to 12-18T15:05Z
// (`docs/records/measurements/2026-12-18/489-t57-lane-width/results.md`): 162 of 905 lane takers (18%) arrived with the
// lane held, and a replay of their arrivals saves about 1.4k s of the 1.57k s they waited at two places and about 170 s more at
// three (13 takers found two held). ITS MEMORY PRICE: the container's anonymous memory peaked at 5.91 GiB with two lane-class
// builds in service at once, in whatever slots, both counted wide slots held among those samples, and at 6.03 in the whole window,
// against memguard's kill at about 9.3 GiB. The price before it, a sum of ceilings over 470 T45's base (4.5 + 2 x 2.0 + 2 x 1.42 =
// 11.3 GiB), refused the second place, and was never approached: holders do not peak together, and since the token pool (below) a
// second place adds a cargo call and no rustc past the pool's count.
//
// THE LINT IN THE LANE (feature 451 T355, `lint.rs`). A clippy pass that compiles one crate alone is under that class - 0.08-0.37
// GiB anonymous after a body edit, 0.66 GiB at the most, one to three `clippy-driver` at once, no link, measured 2026-11-27
// (`docs/records/measurements/2026-11-27/lint-memory/results.md`) - so each pass told so by its own key takes the same lane, in a test
// build's place: a pass adds no place of its own. Since 461 T258 every pass takes it, told
// alone or not: a pass told wide ran 1.2 threads mean (3 at most, 0.30 GiB) and lint held 125.7 of 789.0 wide-held minutes in 7 h
// (461 T249, corrected by 461 T259, 979c462f30; `docs/records/measurements/2026-11-30/build-slots/`). No other slot taker measured there runs under 2 threads mean (a test
// build 7.4, a coverage build 7.3, a test run 4.1; a coverage run, 2.8, takes no slot, 461 T259; the tool build unmeasured), so the lint alone moved.
// VALIDATION'S LINT (468 T225, `lint/wide.rs`): `make static`'s `rust lint --wide` takes ONE wide slot for every owed crate's passes, run
// side by side, each in a target directory of its own, once `L7R_LINT_WIDE` asks a width (none by default since 468 T256, so the
// lane); the lane stays the builders'.
//
// THE LANE'S OVERFLOW (feature 451 T425). Of the 13 real lane waits from 2026-11-27 00:20Z to 03:56Z, 87.4 s, a wide slot stood
// free for 85.7 s (`docs/records/measurements/2026-11-27/slot-waits/results.md`). A build of the lane's class (1.42 GiB at the most) fits a
// wide slot's 2.0 GiB of the budget above, so a build or lint pass told alone that finds the lane held takes a wide slot FREE at
// that instant, and never a place in the wide queue: with the lane and every wide slot held it waits on both at once - one loop,
// the lane first and then the wide slots at each look (`take_or`), the lane's ceiling, notice and poll, no thread and no blocking
// lock - and takes whichever frees first. Its `slot-small` line says which: code 0 the lane, 2 a wide slot (`OVERFLOW`), 1 none;
// the readers book the line to no category, as before, and its wait is a `slot-wait` line like any other.
//
// THE WORKSPACE COVERAGE BUILD (feature 470 T48, T76, `cover.rs`): the one holder past a wide slot's 2.0 GiB, 4.85-5.23 GiB at
// cargo's -j 22 (470 T45), runs at a -j of its own (10) and under T48 took every wide slot in order (`take_every`, `around_every`),
// priced at 4.5 + 2.9 + 1.42 = 8.8 GiB with the small lane beside it. At -j 10 it measured as a wide build like the others (470
// T76: 1.63 GiB added at the median with no other wide holder; a cold build beside a tool build peaked at 7.70 GiB shared), so it
// takes ONE wide slot; `L7R_COVER_EVERY_SLOT=1` gives back the hold of every one.
//
// THE HOLD'S START MARK (feature 470 T49, `slot/mark.rs`): each slot taken writes one line to `holds.jsonl` beside the slot files
// at its take, since a holder the memguard kills writes no `Phase` line; the line names the step and crates its `Phase` line will.
//
// THE TARGET LOCK FIRST (feature 461 T253, `target_lock.rs`). A call whose tree's build directory another cargo of the tree holds -
// its pre-warm finishing a crate - held a wide slot with no thread running while its cargo waited (24 s of 63 in 461 T249's run A),
// so `around` and `around_small` wait out that lock first, holding nothing, by these knobs, and only then take a slot.
//
// THE ROOM SLOTS (feature 472 T11, a trial, `slot/room.rs`): past the count, `L7R_BUILD_SLOTS_ROOM` wide slots - two since 489 T74's
// trial of a fourth wide build at once - taken only where every counted slot is held, by the shell's tool builds too, their start
// marks `room` and `room-2`. No memory reading gates them since 477 T631: the token pool bounds the rustc.
//
// THE COORDINATOR'S BUILD WAITS AHEAD (feature 477 T358, `slot/ahead.rs`): while a build waiting for a wide slot holds the `ahead`
// file beside the slots - the coordinating session's own tool build, the GM's message waiting on its call - no other taker takes a
// counted wide slot, so the next one freed is that build's; the lane and the room slots are not touched.
//
// THE TOKEN POOL (477 T700, `slot/pool.rs`; 477 T628's fixed -j a slot retired): every cargo a slot's take starts joins the
// machine's one pool of compiler tokens through a jobserver fifo of its own, so a lone build takes every token and the rustc at
// once are the pool's count however many slots are held; the slots bound the cargo calls alone.
//
// THE EXPRESS LANE (489 T47, `kept/alone.rs`, `slot/pool.rs`): a build whose changed dependencies another crate's build compiled is told
// alone and takes the lane, a dependent's `cargo check` is told the same way, one with nothing to compile takes no slot and no token,
// and a lane build's first token may be one no long build takes.
//
// A LOWERED MEMORY LIMIT (489 T76, `l7r_base::mem_limit`): a run's wide slots are counted at each look against the live limit, so
// where the GM lowers it under what two wide builds need (8.91 GiB) the next take finds one, and no room slot; a build in flight keeps
// its place. The token pool is cut the same way (`slot/pool.rs`). `L7R_BUILD_SLOTS` set by hand stands whatever the limit.
//
// NO PLACES (494 T22, `slot/policy.rs`): by default the wide places stand past every first token the pool gives, so a build waits for its
// token alone, and the idle tokens of the lane and the critical path are lent. One word, `places`, brings the four places back.
//
// THE CRITICAL SLOT (feature 477 T676, `slot/critical.rs`): past the counted wide slots, `L7R_BUILD_SLOTS_CRITICAL` (one) that only
// a build the correctness tier's runner marks `L7R_BUILD_CRITICAL` takes - its checks, the promotion - waiting on it
// and a free counted slot at once (`take_or`), ahead of the small lane; its start mark `critical`.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use super::runlock::{Clock, Wall};
use super::World;

pub(super) mod ahead;
pub(super) mod critical;
pub(super) mod hung;
pub(super) mod jobs;
pub(super) mod mark;
pub(super) mod orphan;
pub(super) mod policy;
pub(super) mod pool;
pub(super) mod room;

// How many compiling cargo calls run at once on the machine; `0` is no slot.
pub(super) const COUNT: &str = "L7R_BUILD_SLOTS";
// Where the slot files are, when not `~/.cache/l7r-build-slots`.
pub(super) const DIR: &str = "L7R_BUILD_SLOT_DIR";
// Set on the cargo a slot's holder starts: a gate run under it takes no slot.
pub(super) const MARK: &str = "L7R_BUILD_SLOT_HELD";
// The seconds a call waits before it runs without a slot.
pub(super) const CEILING: &str = "L7R_BUILD_SLOT_CEILING";
// The wait's `Phase` step.
pub(super) const STEP: &str = "slot-wait";
// How many builds of one crate alone run at once on the machine, beside the wide slots; `0` is no lane (a wide slot instead).
pub(super) const SMALL: &str = "L7R_BUILD_SLOTS_SMALL";
// The `Phase` step of a build that took the small lane: its span is its wait for the lane, its code 1 where it ran without.
pub(super) const USE: &str = "slot-small";

// THE COUNT (GUESS, a knob: `L7R_BUILD_SLOTS`): two. Three compiles at once is the measured peak the slot is there to stop (6.4 GiB,
// load median 42 on 22 cores, so the third added no throughput), and one cargo call then asked for a job a core (`-j` 22; a slot's
// own -j since 477 T628, `slot/jobs.rs`): at the peaks each of three ran about 15 rustc, so two fill the cores. Two at once was the measured state at two builders
// (peak 6.3 GiB only where a landing's gate made a third). One would also hold memory, and queue every tree behind every other;
// unmeasured. Retuned from `make task-time`'s `waiting on a build slot` minutes against the compile minutes beside them. A third
// and a fourth are the room slots (`slot/room.rs`, the trials of 472 T11 and 489 T74), never this count's.
pub(super) const DEFAULT: usize = l7r_base::mem_limit::WIDE;
// PROCESS: GUESS
// THE LANE'S WIDTH (a knob for RN-208's reviewer: `L7R_BUILD_SLOTS_SMALL`; `build-slot.sh` holds the same default): two, by the
// module's figures (489 T57). What would move it (GUESS thresholds) is the audit's: back to one on an OOM kill or a sample over 7 GiB anonymous with two
// `slot-small` builds running, to three where takers finding both places held reach the 18% that earned the second
// (`docs/process/audits/build-slot/part-3.md`).
pub(super) const SMALL_DEFAULT: usize = 2;
// THE CEILING (GUESS, a knob: `L7R_BUILD_SLOT_CEILING` seconds): past it the call runs without a slot - since 477 T628 only where
// no holder is a live compile of another process (`hung.rs`), so a full pool of live compiles is waited out. Fifteen minutes outlasts the
// longest coverage build measured under three-way load (589 s), and is half the run lock's 1,800 s ceiling, which a slot's waiter
// holds its target directory under: a hung holder costs a tree a quarter hour, never a refusal.
const CEILING_S: u64 = 900;
// Where a holder's process tree is read past the ceiling (`hung.rs`).
const PROC: &str = "/proc";
// A waiter says it waits once a minute (the task: "a notice when a wait passes a minute").
const NOTICE: Duration = Duration::from_secs(60);
// How often a waiter looks again (GUESS: half a second, against compiles of tens of seconds; each look starts one `flock` a slot).
const POLL: Duration = Duration::from_millis(500);

// The machine's slots as one run reads them.
pub(super) struct Slots {
    pub(super) dir: PathBuf,
    pub(super) count: usize,
    pub(super) ceiling: Duration,
    pub(super) notice: Duration,
    pub(super) poll: Duration,
    // The `flock` program (a test names one that cannot start).
    pub(super) flock: String,
    pub(super) clock: Box<dyn Clock>,
    // The slot files' name: `slot` the wide ones, `small` the lane's (feature 451 T347).
    pub(super) stem: &'static str,
    // The knob that counts them, which a waiter's line names.
    pub(super) knob: &'static str,
    // A SCRATCH directory (feature 451 T426): `L7R_BUILD_SLOT_DIR` set away from the home's default, as a measurement script sets it
    // to hold slots on purpose (451 T355's `lint-wait.sh`). Its waits are the script's, not the machine's: the `slot-wait` and
    // `slot-small` lines say `"scratch": true` (`phase.rs`), and the readers book them to no category.
    pub(super) scratch: bool,
    // The room slots past `count` (feature 472 T11, `room.rs`); none on the lane, a test's world or a run under a holder.
    pub(super) room: Option<room::Room>,
    // The machine's token pool each cargo a take of these slots starts joins (477 T700, `pool.rs`); none on a test's world, a run
    // under a holder or at `L7R_BUILD_TOKENS=0`.
    pub(super) pool: Option<pool::Pool>,
    // The cgroup whose live memory limit may lower the count (489 T76); none on the lane, a test's world or a count set by hand.
    pub(super) cgroup: Option<PathBuf>,
}

// Where this container's own cgroup is.
pub(super) const CGROUP: &str = "/sys/fs/cgroup";

impl Slots {
    // No slot: every take is a no-op (`L7R_BUILD_SLOTS=0`, a run under a holder, a test's world).
    pub(super) fn off() -> Self {
        Self::at(PathBuf::new(), 0)
    }

    // `count` slots under `dir`, the knobs at their defaults, on the wall clock.
    pub(super) fn at(dir: PathBuf, count: usize) -> Self {
        Self {
            dir,
            count,
            ceiling: Duration::from_secs(CEILING_S),
            notice: NOTICE,
            poll: POLL,
            flock: "flock".to_owned(),
            clock: Box::new(Wall(Instant::now())),
            stem: "slot",
            knob: COUNT,
            scratch: false,
            room: None,
            pool: None,
            cgroup: None,
        }
    }

    // These slots and their token pool held to the live memory limit of `cgroup` (489 T76), each only where its knob is not set.
    pub(super) fn with_limit(self, env: &dyn Fn(&str) -> Option<String>, cgroup: &Path) -> Self {
        let free = env(COUNT).is_none_or(|v| v.trim().is_empty());
        Self {
            cgroup: free.then(|| cgroup.to_path_buf()),
            ..self.with_pool_limit(env, cgroup)
        }
    }

    // `with_limit` for the token pool alone: the lane's, whose width stands whatever the limit.
    pub(super) fn with_pool_limit(
        self,
        env: &dyn Fn(&str) -> Option<String>,
        cgroup: &Path,
    ) -> Self {
        let free = env(pool::TOKENS).is_none_or(|v| v.trim().is_empty());
        let pool = self.pool.map(|p| pool::Pool {
            cgroup: free.then(|| cgroup.to_path_buf()),
            ..p
        });
        Self { pool, ..self }
    }

    // The counted slots a take may use at this look: the count, or fewer under a lowered memory limit.
    fn counted(&self) -> usize {
        self.cgroup.as_ref().map_or(self.count, |cg| {
            let limit = l7r_base::mem_limit::live(cg, &self.dir, SystemTime::now());
            l7r_base::mem_limit::wide(limit, self.count)
        })
    }

    // These slots with the room slots the environment gives (feature 472 T11); a set with no slots stays off.
    pub(super) fn with_room(self, env: &dyn Fn(&str) -> Option<String>) -> Self {
        if self.count == 0 {
            return self;
        }
        Self {
            room: room::Room::of(env, &self.dir),
            ..self
        }
    }

    // The slots open: the count and the room slots (`room.rs`; no memory reading since 477 T631) - none of these under a limit that
    // lowers the count (489 T76).
    fn open(&self) -> usize {
        let counted = self.counted();
        if counted < self.count {
            return counted;
        }
        self.count + self.room.as_ref().map_or(0, room::Room::open)
    }

    // The small lane (feature 451 T347) as the run's environment has it: `L7R_BUILD_SLOTS_SMALL` files `small-<i>` beside the
    // wide slots, with their ceiling; none where there are no wide slots (`L7R_BUILD_SLOTS=0`, a run under a holder's mark).
    pub(super) fn small(env: &dyn Fn(&str) -> Option<String>, home: &Path) -> Self {
        let wide = Self::of(env, home);
        if wide.count == 0 {
            return wide;
        }
        let count = env(SMALL)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(SMALL_DEFAULT);
        Self {
            count,
            stem: "small",
            knob: SMALL,
            room: None,
            pool: wide.pool.clone().map(pool::Pool::lane),
            ..wide
        }
    }

    // The run's slots, from its environment: none under a holder's mark, else `L7R_BUILD_SLOTS` of them (the default where it is
    // unset or no number) under `L7R_BUILD_SLOT_DIR`, or the home's cache. THE TOKENS ARE ALWAYS THE HOME'S (497 T54): under a
    // scratch directory they were a second pool of eight beside the machine's, as `build-slot.sh`'s `build_slot_cargo` says.
    pub(super) fn of(env: &dyn Fn(&str) -> Option<String>, home: &Path) -> Self {
        let set = |k: &str| env(k).filter(|v| !v.trim().is_empty());
        if set(MARK).is_some() {
            return Self::off();
        }
        let count = set(COUNT)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(DEFAULT);
        let default = home.join(".cache/l7r-build-slots");
        let dir = set(DIR).map_or_else(|| default.clone(), PathBuf::from);
        let scratch = dir != default;
        let ceiling = set(CEILING)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(CEILING_S);
        Self {
            ceiling: Duration::from_secs(ceiling),
            scratch,
            pool: pool::Pool::of(env, &default, critical::marked(env)),
            ..Self::at(dir, count)
        }
    }
}

// A slot held: its open file, whose `flock` lasts as long as it does - or every wide slot, a workspace coverage build's
// (`take_every`, feature 470 T48).
pub(super) struct Hold {
    _files: Vec<File>,
    // The start mark's name of the room slot held (`room::place`, feature 472 T11); none for any other slot.
    room: Option<&'static str>,
    // The call joined to the token pool (477 T700, `pool.rs`): its tokens and fifo, freed and removed with the hold.
    _pool: Option<pool::Joined>,
}

impl Hold {
    fn of(file: File) -> Self {
        Self {
            _files: vec![file],
            room: None,
            _pool: None,
        }
    }

    // Whether this is a room slot's hold (`room.rs`); the checks read it through `mark_as`.
    #[cfg(test)]
    pub(super) fn room(&self) -> bool {
        self.room.is_some()
    }

    // The start mark's `slot` for this hold: `room` (`room-2` past the first) for a room slot's, whichever path took it (the checks' wide take, the lane's
    // overflow, the pre-warm - lane-147's review f203), so the trial counts every room take; else `plain`, the taker's own name.
    pub(super) fn mark_as<'a>(&self, plain: &'a str) -> &'a str {
        self.room.unwrap_or(plain)
    }
}

// What a take came to: the slot, where one was taken, and how long the call waited, where it waited at all.
pub(super) struct Taken {
    pub(super) hold: Option<Hold>,
    pub(super) waited: Option<Duration>,
}

pub(super) enum Try {
    Got,
    Busy,
    Broken(String),
}

// `flock -n` on the open file, through the program as `l7r_base::tool::flock` asks it, a program that cannot start told apart from
// a slot that is held: the first is a machine with no slots, the second a wait.
pub(super) fn try_lock(flock: &str, file: &File) -> Try {
    try_lock_as(flock, file, "-x")
}

// `try_lock` in a mode: `-x` a holder's exclusive lock, `-s` a look's shared one, which another look passes and only an
// exclusive holder refuses (483 T26, `ahead.rs`'s `look`).
pub(super) fn try_lock_as(flock: &str, file: &File, mode: &str) -> Try {
    let asked = file.try_clone().and_then(|f| {
        Command::new(flock)
            .args([mode, "-n", "0"])
            .stdin(f)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    });
    match asked {
        Ok(status) if status.success() => Try::Got,
        Ok(_) => Try::Busy,
        Err(e) => Try::Broken(format!("cannot run {flock}: {e}")),
    }
}

fn slot_file(slots: &Slots, i: usize) -> PathBuf {
    slots.dir.join(format!("{}-{i}", slots.stem))
}

// The first free slot, taken and signed with `who` - a room slot past the count only where every counted one is held
// (feature 472 T11); none where every one is held; an error where there are no slots to ask. No counted wide
// slot while a build waits ahead (477 T358, `ahead.rs`).
fn first_free(slots: &Slots, who: &str) -> Result<Option<Hold>, String> {
    let counted = if ahead::waiting(slots) {
        0
    } else {
        slots.counted()
    };
    for i in 0..counted {
        if let Some(file) = lock_at(slots, i, who)? {
            return Ok(Some(Hold::of(file)));
        }
    }
    for i in slots.count..slots.open() {
        if let Some(file) = lock_at(slots, i, who)? {
            return Ok(Some(Hold {
                _files: vec![file],
                room: Some(room::place(i - slots.count)),
                _pool: None,
            }));
        }
    }
    Ok(None)
}

// Slot `i`, taken and signed with `who` where it is free; none where it is held; an error where there are no slots to ask.
pub(super) fn lock_at(slots: &Slots, i: usize, who: &str) -> Result<Option<File>, String> {
    std::fs::create_dir_all(&slots.dir)
        .map_err(|e| format!("cannot make {}: {e}", slots.dir.display()))?;
    let path = slot_file(slots, i);
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    match try_lock(&slots.flock, &file) {
        Try::Got => {
            let _ = file.set_len(0);
            let _ = (&file).write_all(who.as_bytes());
            Ok(Some(file))
        }
        Try::Busy => Ok(None),
        Try::Broken(reason) => Err(reason),
    }
}

// Who signed each slot, for a waiter's line.
// Each slot HELD at this look, its signature after its class (477 T706: check-2996's line named a pre-warm and a tool build by their
// signatures alone, and a free slot's old signer beside them).
fn holders(slots: &Slots) -> String {
    (0..slots.open())
        .map(|i| slot_file(slots, i))
        .filter(|path| File::open(path).is_ok_and(|f| ahead::look(&slots.flock, &f)))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .map(|s| format!("[{}] {s}", class(&s)))
        .collect::<Vec<_>>()
        .join("; ")
}

// A holder's class by its signature, as `build-slot.sh`'s `_build_slot_class` reads it (477 T706): `pre-warm` (`prewarm.rs` signs
// `, pre-warm)`), `tool build` (the launchers' `cargo build --profile tool`), else `check` - a run of the checks, a builder's, the
// tier's or the gate's, its tree the signature's first word.
fn class(signature: &str) -> &'static str {
    if signature.contains(", pre-warm)") {
        "pre-warm"
    } else if signature.contains("cargo build --profile tool") {
        "tool build"
    } else {
        "check"
    }
}

// Is a slot free at this instant (feature 451 T316)? Looked at, never held and never signed: what the pre-warm asks before it
// starts a crate, and while it holds a slot itself (`prewarm.rs`) - with none spare it starts no further crate, the one in flight
// finished first (feature 451 T336: a build is never cut). Every tree's holders are seen, whatever slot code they run: the lock
// is the file's. The look holds the slot for the length of one `flock` start, so a call looking at that instant may wait a poll
// more. No counted wide slot is spare while a build waits ahead (477 T358, `ahead.rs`).
pub(super) fn spare(slots: &Slots) -> bool {
    let from = if ahead::waiting(slots) {
        slots.count
    } else {
        0
    };
    (from..slots.open()).any(|i| {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(slot_file(slots, i))
            .is_ok_and(|file| matches!(try_lock(&slots.flock, &file), Try::Got))
    })
}

// A slot where one is free at this instant, never a wait (feature 451 T316, the pre-warm's take): none where every
// one is held or there is none to ask.
pub(super) fn free_now(slots: &Slots, who: &str) -> Option<Hold> {
    first_free(slots, who).ok().flatten()
}

// Take a slot for `who`, waiting while every one is held (said through `say` each `notice`); without one where there are none to
// take or the wait passes the ceiling, said too. Every call of the checks takes through `take_or` (feature 451 T425); this is the
// one-set form the tests hold and fill slots with.
#[cfg(test)]
pub(super) fn take(slots: &Slots, who: &str, say: &mut dyn FnMut(&str)) -> Taken {
    take_or(slots, None, who, say).0
}

// `take` from `first`, or where `also` is given from it too (feature 451 T425, the lane's overflow into a free wide slot): at
// each look `first` is asked, then `also`, and the first free slot of either is taken - so a wait on both is the one loop of
// `first`'s own knobs (its ceiling, notice, poll and clock), a `flock -n` a file a look and a poll's sleep between looks, no
// thread and no blocking lock, and it ends at whichever frees first. `also` is only ever an extra: its error is no slot of its
// own, never a run without. The `bool` is true where the slot taken is `also`'s.
pub(super) fn take_or(
    first: &Slots,
    also: Option<&Slots>,
    who: &str,
    say: &mut dyn FnMut(&str),
) -> (Taken, bool) {
    let mut waited = None;
    // a critical build's wait mark, held while it waits (477 T706, `critical.rs`): a pre-warm yields to it
    let mut waiter: Option<File> = None;
    if first.count == 0 {
        return (Taken { hold: None, waited }, false);
    }
    let began = first.clock.now();
    let mut next = first.notice;
    let sets: Vec<&Slots> = std::iter::once(first).chain(also).collect();
    let named = || {
        sets.iter()
            .map(|s| holders(s))
            .filter(|h| !h.is_empty())
            .collect::<Vec<_>>()
            .join("; ")
    };
    loop {
        let so_far = first.clock.now().saturating_sub(began);
        let got = match first_free(first, who) {
            Ok(Some(hold)) => Some((hold, false)),
            Ok(None) => also
                .and_then(|wide| first_free(wide, who).ok().flatten())
                .map(|hold| (hold, true)),
            Err(reason) => {
                say(&format!(
                    "rust-checks: no build slot to take ({reason}) - this cargo call runs without one (feature 451 T284)\n"
                ));
                return (Taken { hold: None, waited }, false);
            }
        };
        if let Some((hold, wide)) = got {
            let taken = Taken {
                hold: Some(hold),
                waited: waited.map(|_| so_far),
            };
            return (taken, wide);
        }
        waited = Some(so_far);
        if waiter.is_none() && first.stem == "critical" {
            waiter = critical::wait_mark(first, who);
        }
        // past the ceiling only where no holder is a live compile of another process (`hung.rs`, 477 T628)
        if so_far >= first.ceiling && !hung::live(&sets, Path::new(PROC)) {
            say(&format!(
                "rust-checks: waited {} s on a build slot, the ceiling ({CEILING} seconds) - this cargo call runs without one; held by: {}\n",
                so_far.as_secs(),
                named()
            ));
            return (Taken { hold: None, waited }, false);
        }
        if so_far >= next {
            say(&format!(
                "rust-checks: waiting on a build slot, {} s so far - {} compiling cargo call(s) run at once on this machine ({}, feature 451 T284); held by: {}\n",
                so_far.as_secs(),
                first.counted(),
                first.knob,
                named()
            ));
            next += first.notice;
        }
        first.clock.sleep(first.poll);
    }
}

// EVERY SLOT, IN ORDER (feature 470 T48): slot 0, then slot 1 and on, each waited for while those before it are held, all signed
// with `who` - the take of a workspace coverage build (`around_every`). Takers of every slot take them in one order and a one-slot
// call never waits holding one, so no two calls ever hold one each and wait on the other's: the module's "never a deadlock" holds.
// One wait over them all, by the set's knobs; past the ceiling, or where a slot cannot be asked, the call runs with what it holds,
// said - a throughput rule, as every slot is, never a refusal.
pub(super) fn take_every(slots: &Slots, who: &str, say: &mut dyn FnMut(&str)) -> Taken {
    let mut files = Vec::new();
    let mut waited = None;
    let began = slots.clock.now();
    let mut next = slots.notice;
    let held = |files: Vec<File>| {
        (!files.is_empty()).then_some(Hold {
            _files: files,
            room: None,
            _pool: None,
        })
    };
    for i in 0..slots.count {
        loop {
            let so_far = slots.clock.now().saturating_sub(began);
            match lock_at(slots, i, who) {
                Ok(Some(file)) => {
                    files.push(file);
                    break;
                }
                Ok(None) => {}
                Err(reason) => {
                    say(&format!(
                        "rust-checks: no build slot to take ({reason}) - this cargo call runs holding {} of the {} (feature 470 T48)\n",
                        files.len(),
                        slots.count
                    ));
                    return Taken {
                        hold: held(files),
                        waited,
                    };
                }
            }
            waited = Some(so_far);
            if so_far >= slots.ceiling && !hung::live(&[slots], Path::new(PROC)) {
                say(&format!(
                    "rust-checks: waited {} s for every build slot, the ceiling ({CEILING} seconds) - this cargo call runs holding {} of the {}; held by: {}\n",
                    so_far.as_secs(),
                    files.len(),
                    slots.count,
                    holders(slots)
                ));
                return Taken {
                    hold: held(files),
                    waited,
                };
            }
            if so_far >= next {
                say(&format!(
                    "rust-checks: waiting for every build slot, {} s so far, {} of the {} held - a workspace coverage build holds them all (feature 470 T48); held by: {}\n",
                    so_far.as_secs(),
                    files.len(),
                    slots.count,
                    holders(slots)
                ));
                next += slots.notice;
            }
            slots.clock.sleep(slots.poll);
        }
    }
    let waited = waited.map(|_| slots.clock.now().saturating_sub(began));
    Taken {
        hold: held(files),
        waited,
    }
}

// A slot around the cargo call `args` that `env` is about to start: taken (its wait, where there was one, written as a `slot-wait`
// `Phase` line and said on stderr), and the holder's mark put in `env` so nothing under the call takes a second. The slot is held
// until what this returns is dropped. Its start mark (`mark.rs`, 470 T49) names the step and crate the call's words say.
pub(super) fn around(
    world: &World,
    args: &[String],
    env: &mut BTreeMap<String, String>,
) -> Option<Hold> {
    let crates = mark::crates_of(world, args);
    around_marked(world, &mark::step_of(args), &crates, args, env)
}

// `around`, its start mark naming `step` and `manifests`' crates (a coverage build's `cover-build`, 470 T49).
pub(super) fn around_as<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    args: &[String],
    env: &mut BTreeMap<String, String>,
) -> Option<Hold> {
    let crates: Vec<String> = manifests
        .iter()
        .map(|m| super::shown(world, m.as_ref()))
        .collect();
    around_marked(world, step, &crates, args, env)
}

fn around_marked(
    world: &World,
    step: &str,
    crates: &[String],
    args: &[String],
    env: &mut BTreeMap<String, String>,
) -> Option<Hold> {
    target_first(world, args, env);
    // a build on the critical path (477 T676, `critical.rs`): its own slot or a free counted one, whichever frees first
    let critical = world.critical.count > 0;
    let (hold, wide) = around_of(world, args, env, &mut |who, say| {
        if critical {
            take_or(&world.critical, Some(&world.slots), who, say)
        } else {
            take_or(&world.slots, None, who, say)
        }
    });
    let own = critical && !wide;
    let set = if own { &world.critical } else { &world.slots };
    if let Some(h) = &hold {
        let slot = if own { "critical" } else { h.mark_as("wide") };
        mark::held(world, &set.dir, slot, step, crates);
    }
    joined(world, &world.slots, env, hold)
}

// `around` with EVERY wide slot (`take_every`, feature 470 T48): a workspace coverage build's, 4.85-5.23 GiB at cargo's -j 22
// where a wide slot is budgeted 2.0 (470 T45); its start mark `every`, naming `step` and `manifests`' crates (470 T49).
pub(super) fn around_every<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    args: &[String],
    env: &mut BTreeMap<String, String>,
) -> Option<Hold> {
    target_first(world, args, env);
    let hold = around_of(world, args, env, &mut |who, say| {
        (take_every(&world.slots, who, say), false)
    })
    .0;
    if hold.is_some() {
        let crates: Vec<String> = manifests
            .iter()
            .map(|m| super::shown(world, m.as_ref()))
            .collect();
        mark::held(world, &world.slots.dir, "every", step, &crates);
    }
    joined(world, &world.slots, env, hold)
}

// The tree's target lock waited out before any slot is asked (feature 461 T253, `target_lock.rs`): a cargo that would block on its
// own tree's build directory holds no slot while it does.
fn target_first(world: &World, args: &[String], env: &BTreeMap<String, String>) {
    let lock = super::target_lock::lock_of(args, env, &world.target);
    super::target_lock::wait_free(&world.slots, &lock, &mut |line| eprint!("{line}"));
}

// The `slot-small` line's code where the build took a wide slot the lane overflowed into (feature 451 T425); 0 is the lane, 1 none.
pub(super) const OVERFLOW: i32 = 2;

// `around`, for a test build or lint pass of `manifest`'s crate alone (feature 451 T347, T355, `kept/alone.rs`): a place in the
// small lane, or where the lane is held a wide slot free at that instant (feature 451 T425: of 87.4 s of lane waits on
// 2026-11-27, a wide slot stood free for 85.7 s), never a place in the wide queue; with both held it waits for whichever frees
// first, by the lane's knobs. A `slot-small` line's span is its wait, its code 0 the lane, `OVERFLOW` a wide slot, 1 none. No lane
// (`L7R_BUILD_SLOTS_SMALL=0`, no wide slots) is `around`.
pub(super) fn around_small(
    world: &World,
    manifest: &Path,
    args: &[String],
    env: &mut BTreeMap<String, String>,
) -> Option<Hold> {
    // no lane, or a build on the critical path (477 T676), which takes its own slot ahead of the lane
    if world.small.count == 0 || world.critical.count > 0 {
        return around(world, args, env);
    }
    target_first(world, args, env);
    let began = SystemTime::now();
    let wide = (world.slots.count > 0).then_some(&world.slots);
    let (hold, overflowed) = around_of(world, args, env, &mut |who, say| {
        take_or(&world.small, wide, who, say)
    });
    let code = match (&hold, overflowed) {
        (None, _) => 1,
        (Some(_), true) => OVERFLOW,
        (Some(_), false) => 0,
    };
    // its start mark (470 T49): the lane's directory and `small`, or the wide slot's and `overflow` - `room` where the slot it
    // overflowed into is a room slot (472 T11)
    if let Some(h) = &hold {
        let (dir, slot) = if overflowed {
            (&world.slots.dir, h.mark_as("overflow"))
        } else {
            (&world.small.dir, "small")
        };
        let crates = [super::shown(world, manifest)];
        mark::held(world, dir, slot, &mark::step_of(args), &crates);
    }
    super::phase::wrote(world, USE, &[manifest], began, code);
    // the lane's share of the tokens wherever it found a place: it is the build that is short, not the slot (489 T47)
    joined(world, &world.small, env, hold)
}

// The taking of `around_of`: given the holder's signature and where to say a wait, the take and whether it overflowed.
type Taker<'a> = dyn FnMut(&str, &mut dyn FnMut(&str)) -> (Taken, bool) + 'a;

fn around_of(
    world: &World,
    args: &[String],
    env: &mut BTreeMap<String, String>,
    take: &mut Taker<'_>,
) -> (Option<Hold>, bool) {
    let began = SystemTime::now();
    let tree = world.root.file_name().unwrap_or_default().to_string_lossy();
    let what: Vec<&str> = args.iter().take(2).map(String::as_str).collect();
    let who = format!(
        "{tree} (pid {}, make {}): cargo {}\n",
        std::process::id(),
        world.make,
        what.join(" ")
    );
    let (taken, overflowed) = take(&who, &mut |line| eprint!("{line}"));
    if taken.waited.is_some() {
        let none: [&Path; 0] = [];
        let code = i32::from(taken.hold.is_none());
        super::phase::wrote(world, STEP, &none, began, code);
    }
    if taken.hold.is_some() {
        env.insert(MARK.to_owned(), "1".to_owned());
    }
    (taken.hold, overflowed)
}

// The cargo about to start in `env` joined to the machine's token pool (477 T700, `pool.rs`) as `slots` asks it, under `hold`, the slot it took: its
// first token waited for by the slots' knobs - a wait written as a `slot-wait` `Phase` line, code 1 where none came - and the
// join kept with the hold, or alone in a hold of no slot where the call took none (past the slots' ceiling).
fn joined(
    world: &World,
    slots: &Slots,
    env: &mut BTreeMap<String, String>,
    hold: Option<Hold>,
) -> Option<Hold> {
    let began = SystemTime::now();
    let (join, waited) = jobs::bound(env, slots);
    if let (Some(j), Some(p)) = (&join, &slots.pool) {
        mark::token(world, &p.dir, j.first());
    }
    if waited.is_some() {
        let none: [&Path; 0] = [];
        super::phase::wrote(world, STEP, &none, began, i32::from(join.is_none()));
    }
    with_pool(hold, join)
}

// `hold` with the pool's `join` kept in it; a hold of no slot where there is a join and no slot.
pub(super) fn with_pool(hold: Option<Hold>, join: Option<pool::Joined>) -> Option<Hold> {
    match (hold, join) {
        (hold, None) => hold,
        (Some(h), Some(j)) => Some(Hold {
            _pool: Some(j),
            ..h
        }),
        (None, Some(j)) => Some(Hold {
            _files: Vec::new(),
            room: None,
            _pool: Some(j),
        }),
    }
}
