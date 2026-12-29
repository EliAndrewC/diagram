// THE TOKEN POOL. What has to be bounded is the rustc at once on the whole machine. A fixed -j for each cargo bounds it badly: a
// lone build runs a few rustc while most cores idle, and raising the -j raises the worst case with it. The measurements behind this
// module are in `docs/process/audits/build-slot.md`, its parts 3 to 6; a builder's gate build's are in
// `docs/process/audits/declined-rust-compile-levers.md`.
//
// So the machine has ONE pool of compiler tokens (the setting `compiler-places`, or `KARO_BUILD_TOKENS`), files `token-<i>` beside the slot files, each held by an
// `flock(2)` of its open file - a holder that dies, killed or not, frees its tokens with no daemon and nothing to clear. Every
// cargo a slot's take starts joins the pool through a GNU make jobserver of its own: a fifo (`jobserver-<pid>-<n>`) named to it by
// `CARGO_MAKEFLAGS` and `MAKEFLAGS` as `--jobserver-auth=fifo:<path>`, which cargo joins and hands on to each rustc it starts. The
// call takes one token before its cargo starts - cargo's own, the one job it runs with no byte read - and a broker thread
// (`Joined`) feeds the fifo one byte at a time from the pool while cargo reads them, and takes back and frees each byte cargo
// returns or leaves unread. A lone build so grows to every token its run may take, and the rustc at once machine-wide are the
// pool's tokens at most however many calls share it - but for a call told it has nothing to compile, which takes none (`jobs.rs`).
//
// WHY A FIFO A CALL, NOT ONE LONG-LIVED FIFO FOR ALL: a byte read from a shared fifo by a process that memguard kills is lost for
// good, and nothing can tell a lost byte from a held one, so a shared fifo would shrink with each kill; and one fifo cannot keep
// tokens back for the critical path. A flock is freed by its holder's death, and a call's broker takes only the tokens its run may
// (below), so both hold. The pool is still one machine-wide count; only the fifo is per call.
//
// THE RESERVED TOKENS (`KARO_BUILD_TOKENS_RESERVED`): tokens `0..k` start only a run marked `KARO_BUILD_CRITICAL` - the correctness
// tier's checks and the lane gate's builds (`lane_tier::snapshot::command` and `lane_base::ask::in_tree`) - so a promotion or a
// landing has k to start on; every other call starts from past them, and never has fewer than one token to start on.
//
// THE LANE'S OWN TOKENS (`KARO_BUILD_TOKENS_EXPRESS`): the ones just past the reserve start a small-lane build, or a critical one,
// and no other; the lane asks them where no common one is free - so a short build starts while the long ones hold every token they
// may. Without them the lane's builds had their place and then waited minutes for a token. At the defaults: 0-1 the critical
// path's, 2-3 the lane's, 4-7 common (a count set past eight adds common ones alone); of the four left under an 8 GiB memory limit the lane and the long builds have one each,
// since a common token is always left.
//
// IDLE TOKENS ARE LENT (`policy.rs`): kept for their owners alone, those tokens stood idle while the long builds shared four. So a
// build GROWS by the lane's too, after the common ones, while nobody entitled to them waits. A build's FIRST token is never a lent
// one: it is held to the build's end. One it grew by is held while its cargo has crates ready to compile, not for one rustc: cargo
// starts the next on it.
//
// THE CRITICAL PATH'S TWO ARE NOT LENT: since a lent token comes back only when its cargo has no crate ready, a promotion's check
// can stand for many minutes on one token beside a build that borrowed the rest. So no ordinary build GROWS by 0 or 1.
// NOR DOES A CRITICAL ONE: develop's tool refresh started on 0 and grew by the other seven, and the batch cut beside it waited 258 s
// for its first (2026-12-25); 74 of a day's 90 waits of the promotion checks fell beside a refresh. So the two only START builds.
// Back-outs: the policy's word `one` (0 alone kept back) or `all`.
//
// ONE IDLE PLACE IS LENT AS A FIRST ([`Pool::borrowed`]): over 40 minutes of 2026-12-24 a build waited while a place stood free in 289
// of 476 looks. So the long build first in line starts on the critical path's LAST token (1) once it has seen it idle for a knob's
// seconds (`policy.rs`' `lend`). ONE AT A TIME: it is only ever that token, and only while one below it stands free, so a critical
// build that comes finds a place at once. None is lent while a critical build waits or is short of a token, under a count set by hand
// or lowered with the limit, or with the memory in use past the ninth token's line. IT COMES BACK as soon as the build could grow by a
// common token, which becomes its first in the lent one's stead ([`Broker::look`]); while other builds wait for those it keeps the
// lent one to its end, unless a critical build holds the place below it: then the next common one free is the borrower's before any
// other build's but a critical one's first ([`Pool::regained`]), so that the next critical build has a place. Its back-out: `echo off > ~/.cache/karo-build-slots/lend-idle` (`docs/process/audits/build-slot/part-8.md`).
//
// THE NINTH TOKEN: one more file, `token-quick`, past the count - a small-lane or critical build's FIRST token alone, where every other it may
// start on is held, since a short build often waited longer for a token than it ran. It has no number, so no look over the counted
// ones reaches it: never lent, never grown by, never a long build's. A critical build takes it where another holds place 0 and a borrower
// place 1, or two others hold both. It is left untaken while the shared memory in
// use stands near memguard's kill (`mem_limit::quick`), under a limit that lowers the count, at a count set by hand, and at the
// policy's words `eight` and `places`. A replay was too coarse to say what it saves, so it is judged live
// (`docs/process/audits/build-slot/part-5.md`).
//
// A SHORT BUILD FIRST: a long build's first token is not taken while a lane or critical build waits for its own. A CRITICAL BUILD'S
// FIRST BEFORE A SHORT ONE'S: nor a lane build's, the ninth too, while a critical build waits for its own, so the next token freed
// is the critical build's.
//
// A CRITICAL BUILD GROWS FIRST: past its first token it would otherwise race every other broker for each token freed. So while it
// is short of a token its broker holds a shared lock on `MORE`, from a look that finds none free to the first byte that comes back,
// left unread or returned by cargo, and no other build grows meanwhile. A FIRST token does not give way to it: critical builds run
// for more than half of a busy day, and ordinary ones would stand still through them.
//
// A BUILDER'S GATE BUILD GOES FIRST: a builder waits on its tree's `karo-gate` build, which beside other compiles runs at several
// times the length it has alone. So that build (`build-slot.sh`'s `_build_slot_gate`, the shell's alone; a hand-in's tool builds in
// a builder's tree count as one) marks its wait for a first token on [`GATE`], which a long build's first gives way to as to a
// short one's, and while it is short of a further token it holds [`GATE_MORE`], which every build's growth here gives way to - a
// critical build's alone excepted, which still grows first. The count stands; a
// token given there is one another compile waits for. Its back-out: `echo off > ~/.cache/karo-build-slots/gate-first`.
//
// SO DOES A PRIORITIZED TASK'S (`first.rs`): a long build of its tree marks [`GATE`] for its wait too and does not give way to that mark
// itself. Its tickets are of a kind of their own, so it stands behind no longer waiter off the list, only behind an older one on it. It
// marks no wait for a further token.
//
// THE WAITER FIRST: a call waiting for its first token holds a shared lock on each of `WANTS` whose tokens it may take, for the
// wait, and no broker takes a further token of that kind meanwhile, so every call runs one rustc before any runs a second. (One
// mark for all three, as at `places`, stops every build's growth while one long build waits, the tokens it may not take idle.) A
// wait is the slot's: booked as a `slot-wait` `Phase` line and said each minute, with no ceiling, since a call let go on without a
// token would compile outside the count. A holder that dies frees its tokens, and one left with no compiler and no directory is
// ended by the waiter (`orphan.rs`). Among waiters that may take the same tokens the longest waiter goes first (`ticket.rs`).
//
// A WAITER READS THE SETTINGS AT EACH LOOK ([`Pool::now`]): the counts and the policy's words. One that kept those it began with looked
// only at the old count's tokens after `make tiers SET=compiler-places=<n>`, and its ticket named that count, so that later builds stood
// in a line of their own: a build waited 2,170 s while the count moved four times and 16 later ones were served (2026-12-24). So where
// the settings move, its ticket and its marks move with it, its start kept ([`InLine`]). A build that has its first token grows by the
// settings it started under.

use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use karo_gate_rustc_base::line::Line;

use super::mark;
use super::ticket::{self, Ticket};
use crate::rustc::target_lock::Turn;

// How many compiler tokens the machine has, for one run: over the machine's setting (`make tiers SET=compiler-places=`,
// `karo_lane::compiler_places`), which stands over the default. `0` is no pool (cargo's own -j: a back-out, never a setting).
pub(in crate::rustc) const TOKENS: &str = "KARO_BUILD_TOKENS";
// PROCESS: COMPILER_PLACES_SHARED.one_pool
// THE COUNT (UNRESEARCHED, a knob for the process reviewer): eight. A line fitted to measured builds (3.83 GiB with no rustc, 0.235
// GiB for each) puts eight at 5.7 GiB, well under memguard's kill at about 9.3. Each crate's own peak is unmeasured, and would
// judge it.
pub(in crate::rustc) const TOKENS_DEFAULT: usize = karo_lane::compiler_places::TOKENS;
// How many of them only a run marked critical takes.
pub(in crate::rustc) const RESERVED: &str = "KARO_BUILD_TOKENS_RESERVED";
// PROCESS: COMPILER_PLACES_SHARED.critical_first
// THE RESERVE (UNRESEARCHED, the setting `critical-places`): two.
pub(in crate::rustc) const RESERVED_DEFAULT: usize = karo_lane::compiler_places::CRITICAL.unset;
// How many past those start a small-lane build or a critical one, and no other.
pub(in crate::rustc) const EXPRESS: &str = "KARO_BUILD_TOKENS_EXPRESS";
// PROCESS: COMPILER_PLACES_SHARED.short_builds_apart
// THE LANE'S SHARE (the setting `short-places`): two, one for each of the lane's places, MEASURED by a replay of 12 h at its
// worst case, a long build holding every common token to its end: lane builds wait 509 min for a token at one, 64 at two and 2 at
// three (`docs/process/audits/build-slot/part-4.md`). Each is one fewer of the long builds' six, which the replay does not charge.
pub(in crate::rustc) const EXPRESS_DEFAULT: usize = karo_lane::compiler_places::SHORT.unset;
// The variables cargo reads its jobserver from (`CARGO_MAKEFLAGS` first); both set so a make between reads it too.
pub(in crate::rustc) const FLAGS: [&str; 2] = ["CARGO_MAKEFLAGS", "MAKEFLAGS"];
// The files a waiter for its first token holds a shared lock on, as many as its rank: the common tokens' (every waiter's), the lane's own
// (a lane or critical build's) and the critical path's. `build-slot-pool.sh` names the same.
// PROCESS: COMPILER_PLACES_SHARED.critical_first
const WANTS: [&str; 3] = ["token-want", "token-want-lane", "token-want-critical"];
// The file a critical build that is building holds a shared lock on while it is short of a token.
// PROCESS: COMPILER_PLACES_SHARED.critical_first
const MORE: &str = "token-want-more";
// A builder's gate build's marks: its wait for a first token, and its want of a further one; `build-slot-pool.sh` takes both.
// PROCESS: COMPILER_PLACES_SHARED.gate_build_first
const GATE: &str = "token-want-gate";
// PROCESS: COMPILER_PLACES_SHARED.gate_build_first
const GATE_MORE: &str = "token-want-gate-more";
// A lane build's rank among them, and a critical one's; a long build's is 0.
// PROCESS: NONE
const LANE: usize = 1;
// PROCESS: NONE
const CRITICAL: usize = 2;
// The ninth token's file; `build-slot-pool.sh` names the same.
// PROCESS: COMPILER_PLACES_SHARED.extra_short_place
pub(in crate::rustc) const QUICK: &str = "token-quick";
// How often a broker looks at its fifo (GUESS: a byte unread this long has no reader blocked on it; a lone build has every token it
// may take within 8 looks).
// PROCESS: GUESS
const TICK: Duration = Duration::from_millis(25);
// How long a broker waits to offer again after a byte came back unread (GUESS: a reader that starts just then waits this long).
// PROCESS: GUESS
const QUIET: Duration = Duration::from_millis(250);
// The byte a token is (GNU make's own).
const TOKEN: u8 = b'+';

extern "C" {
    fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> i32;
}
pub(in crate::rustc) use karo_os::os_lock::{LOCK_EX, LOCK_NB, LOCK_SH, LOCK_UN};
// Linux's `O_NONBLOCK` (the same on x86_64 and aarch64).
// PROCESS: NONE
const O_NONBLOCK: i32 = 0o4000;

// Each fifo's number within this process.
// PROCESS: NONE
static NEXT: AtomicUsize = AtomicUsize::new(0);

// The pool as one run reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::rustc) struct Pool {
    pub(in crate::rustc) dir: PathBuf,
    pub(in crate::rustc) count: usize,
    // The first token this run may take: `0` for a critical run, past the reserve and the lane's own for any other.
    pub(in crate::rustc) from: usize,
    // How many tokens just below `from` are the lane's own; none for a critical run, which takes them with the rest.
    pub(in crate::rustc) express: usize,
    // Whether this is the lane's (`lane`): its first token may be one of those.
    pub(in crate::rustc) lane: bool,
    // The cgroup whose live memory limit may lower the count (`Slots::with_limit`); none: the count stands.
    pub(in crate::rustc) cgroup: Option<PathBuf>,
    // Where idle tokens are lent (`policy.rs`), the first of the lane's own and the first common one; none: nothing is lent.
    pub(in crate::rustc) lent: Option<(usize, usize)>,
    // How many of the critical path's tokens, from `0`, this run never grows by, a critical one's too.
    pub(in crate::rustc) kept: usize,
    // Whether the policy gives the lane the ninth token (`QUICK`).
    pub(in crate::rustc) ninth: bool,
    // Whether its tree is held by a task that goes first (`first.rs`), which a long build alone reads ([`Pool::goes_first`]).
    pub(in crate::rustc) first: bool,
    // How long the critical path's last token stands idle before a long build may start on it; none: never ([`Pool::borrowed`]).
    pub(in crate::rustc) lend: Option<Duration>,
    // What its settings are read again by; none: they stand as they are.
    pub(in crate::rustc) follows: Option<Follows>,
}

// How a run read its pool: whether as a critical one, and the settings its own environment gives, which no file changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::rustc) struct Follows {
    critical: bool,
    by_hand: BTreeMap<&'static str, String>,
}

impl Pool {
    // The pool under `dir` as the run's environment has it: none at `KARO_BUILD_TOKENS=0`; `critical` takes the reserved tokens too.
    pub(in crate::rustc) fn of(
        env: &dyn Fn(&str) -> Option<String>,
        dir: &Path,
        critical: bool,
    ) -> Option<Self> {
        let knob = |k: &str, d: usize| env(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
        // PROCESS: SETTING_CHANGED_WITHOUT_TASK.read_from_the_record
        let laid = |l: karo_lane::compiler_places::Laid| l.read(dir).unwrap_or(l.unset);
        let count = knob(TOKENS, laid(karo_lane::compiler_places::PLACES));
        let most = count.saturating_sub(1);
        let reserved = knob(RESERVED, laid(karo_lane::compiler_places::CRITICAL)).min(most);
        let express = knob(EXPRESS, laid(karo_lane::compiler_places::SHORT)).min(most - reserved);
        (count > 0).then(|| Self {
            dir: dir.to_path_buf(),
            count,
            from: if critical { 0 } else { reserved + express },
            express: if critical { 0 } else { express },
            lane: false,
            cgroup: None,
            lent: super::policy::tokens(env, dir).then_some((reserved, reserved + express)),
            kept: super::policy::kept(env, dir),
            ninth: super::policy::ninth(env, dir),
            first: false,
            lend: super::policy::lend(env, dir),
            follows: None,
        })
    }

    // This pool, read by [`Pool::of`] from `env`, reading its settings again at each look of a wait.
    pub(in crate::rustc) fn following(
        self,
        env: &dyn Fn(&str) -> Option<String>,
        critical: bool,
    ) -> Self {
        let knobs = [
            TOKENS,
            RESERVED,
            EXPRESS,
            super::policy::KNOB,
            super::policy::LEND,
        ];
        let by_hand = knobs.into_iter().filter_map(|k| Some((k, env(k)?)));
        let follows = Some(Follows {
            critical,
            by_hand: by_hand.collect(),
        });
        Self { follows, ..self }
    }

    // This pool as its settings stand at this instant; none where it follows none.
    // PROCESS: COMPILER_PLACES_SHARED.longest_waiter_first
    fn now(&self) -> Option<Self> {
        let follows = self.follows.as_ref()?;
        let env = |k: &str| follows.by_hand.get(k).cloned();
        let read = Self::of(&env, &self.dir, follows.critical)?;
        Some(Self {
            lane: self.lane,
            cgroup: self.cgroup.clone(),
            first: self.first,
            follows: self.follows.clone(),
            ..read
        })
    }

    // This pool as a small-lane build joins it.
    pub(in crate::rustc) fn lane(self) -> Self {
        Self { lane: true, ..self }
    }

    // The tokens this run may take at this look, `from..count`: fewer under a lowered memory limit, never none. A token held past
    // the lowered count is kept until its build gives it back.
    pub(in crate::rustc) fn range(&self) -> std::ops::Range<usize> {
        let count = self.counted();
        self.from.min(count.saturating_sub(1))..count
    }

    // The tokens the machine has at this look.
    fn counted(&self) -> usize {
        use karo_gate_memory::mem_limit;
        self.cgroup.as_ref().map_or(self.count, |cg| {
            let limit = mem_limit::live(cg, &self.dir, std::time::SystemTime::now());
            mem_limit::tokens(limit, self.count)
        })
    }

    // How many of `WANTS` this run's wait is marked on, less one: whose tokens it may take.
    const fn rank(&self) -> usize {
        if self.from == 0 {
            CRITICAL
        } else if self.lane {
            LANE
        } else {
            0
        }
    }

    // Whether its first token goes before every other long build's: a prioritized task's long build, where tokens are lent.
    const fn goes_first(&self) -> bool {
        self.first && self.rank() == 0 && self.lent.is_some()
    }

    // A further token free at this instant for a build already running: a common one, else one lent - each kind only while no call
    // that may take it waits for its first. None for an ordinary build while a critical one or a builder's gate build is short of
    // one.
    fn grown(&self) -> Option<File> {
        let Some((own, common)) = self.lent else {
            return (!self.wanted()).then(|| self.take_free()).flatten();
        };
        if self.rank() != CRITICAL && (self.waited_on(MORE) || self.waited_on(GATE_MORE)) {
            return None;
        }
        let count = self.counted();
        let common = common.min(count.saturating_sub(1));
        let own = own.min(common);
        [common..count, own..common, self.kept.min(own)..own]
            .into_iter()
            .zip(WANTS)
            .find_map(|(tokens, want)| {
                (!self.waited_on(want))
                    .then(|| self.free_in(tokens))
                    .flatten()
            })
    }

    // A common token free at this instant for a build to stand on in its lent one's stead, past the builds that wait or are short of
    // one: only while a critical build holds the place below the lent one, and none waits for its first, which would take it itself.
    // PROCESS: COMPILER_PLACES_SHARED.idle_critical_place_lent
    fn regained(&self) -> Option<File> {
        let (own, common) = self.lent?;
        let asked = self.free_in(0..own.saturating_sub(1)).is_none() && !self.critical_wanted();
        asked
            .then(|| self.free_in(common..self.counted()))
            .flatten()
    }

    fn open(&self, name: &str) -> Option<File> {
        std::fs::create_dir_all(&self.dir).ok()?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.dir.join(name))
            .ok()
    }

    // A token free at this instant, taken; none where every one this run may take is held.
    pub(in crate::rustc) fn take_free(&self) -> Option<File> {
        self.free_in(self.range())
    }

    // The lane's own tokens at this look, below the common ones: empty for any other set of slots.
    fn own(&self) -> std::ops::Range<usize> {
        let end = self.range().start;
        let own = if self.lane { self.express } else { 0 };
        (self.from - own).min(end)..end
    }

    // Whether one build more has room: at the full count, none set by hand, with the memory in use under the ninth token's line.
    fn room(&self) -> bool {
        self.cgroup.as_ref().is_some_and(|cg| {
            self.counted() == self.count
                && karo_gate_memory::mem_limit::quick(cg, &self.dir, std::time::SystemTime::now())
        })
    }

    // The critical path's last token, for a long build's first: once each look since `stood` found it idle for `lend`, one below it
    // free too, no critical build wanting one, no older waiter of the call's kind (its ticket `own`) and room in memory.
    // PROCESS: COMPILER_PLACES_SHARED.idle_critical_place_lent
    fn borrowed(&self, own: Option<&Ticket>, stood: &mut Option<Instant>) -> Option<File> {
        let idle = self.lend.filter(|_| self.rank() == 0)?;
        let last = self.lent?.0.checked_sub(1)?;
        let refused = ticket::behind(&self.dir, &self.kind(), own)
            || self.critical_wanted()
            || self.waited_on(MORE)
            || (!self.goes_first() && self.waited_on(GATE))
            || !self.room();
        let token = (!refused)
            .then(|| self.free_in(last..last + 1))
            .flatten()
            .filter(|_| self.free_in(0..last).is_some());
        if token.is_none() {
            *stood = None;
        }
        token.filter(|_| stood.get_or_insert_with(Instant::now).elapsed() >= idle)
    }

    // Whether `first`, a call's first token, is one lent to it by `borrowed`.
    fn is_lent(&self, first: &File) -> bool {
        self.rank() == 0 && self.lent.zip(index(first)).is_some_and(|(l, i)| i < l.0)
    }

    // Whether `token` is a common one, which a long build's first may be for good.
    fn is_common(&self, token: &File) -> bool {
        self.lent.zip(index(token)).is_some_and(|(l, i)| i >= l.1)
    }

    // The ninth token, taken where it is free: a lane build's or a critical one's, where there is room.
    fn ninth_free(&self) -> Option<File> {
        let open = self.ninth && self.rank() != 0 && self.room();
        open.then(|| self.open(QUICK).filter(|f| locked(f, LOCK_EX | LOCK_NB)))
            .flatten()
    }

    // A call's first token free at this instant: a common one, else one of the lane's own, else the ninth. Where tokens are lent,
    // none for a long build while a short or critical one, or a builder's gate build, or a prioritized task's, waits for its own; and
    // none for a short one while a critical one waits for its own. None at all while one of its kind that
    // has waited longer than the call, whose ticket is `own`, still waits.
    fn first_free(&self, own: Option<&Ticket>) -> Option<File> {
        if ticket::behind(&self.dir, &self.kind(), own) {
            return None;
        }
        if self.lent.is_some() {
            let gate = !self.goes_first() && self.waited_on(GATE);
            if self.rank() == 0 && (self.waited_on(WANTS[LANE]) || gate) {
                return None;
            }
            if self.rank() == LANE && self.waited_on(WANTS[CRITICAL]) {
                return None;
            }
        }
        self.take_free()
            .or_else(|| self.free_in(self.own()))
            .or_else(|| self.ninth_free())
    }

    // How the tickets of the calls that may start on the same tokens as this one begin (`ticket.rs`).
    pub(in crate::rustc) fn kind(&self) -> String {
        format!(
            "wait-{}{}-{}-{}-{}-{}{}{}-",
            if self.goes_first() { "first-" } else { "" },
            self.rank(),
            self.from,
            self.express,
            self.count,
            u8::from(self.cgroup.is_some()),
            u8::from(self.lent.is_some()),
            u8::from(self.ninth)
        )
    }

    fn free_in(&self, mut tokens: std::ops::Range<usize>) -> Option<File> {
        tokens.find_map(|i| {
            let file = self.open(&format!("token-{i}"))?;
            locked(&file, LOCK_EX | LOCK_NB).then_some(file)
        })
    }

    // The waiter's marks taken: a shared lock on each of `WANTS` to its rank, held while the files are (blocking: a broker's look
    // holds one exclusively for an instant); none of one that cannot be opened.
    pub(in crate::rustc) fn want(&self) -> Vec<File> {
        let gate = self.goes_first().then_some(&GATE);
        WANTS[..=self.rank()]
            .iter()
            .chain(gate)
            .filter_map(|w| self.open(w).filter(|f| locked(f, LOCK_SH)))
            .collect()
    }

    // Whether a call waits for its first token: a waiter's shared lock on `token-want` stands.
    pub(in crate::rustc) fn wanted(&self) -> bool {
        self.waited_on(WANTS[0])
    }

    // The mark of a critical build short of a further token; none for any other build, or where nothing is lent.
    fn short(&self) -> Option<File> {
        (self.lent.is_some() && self.rank() == CRITICAL)
            .then(|| self.open(MORE).filter(|f| locked(f, LOCK_SH)))
            .flatten()
    }

    // Whether a critical build waits for its first token.
    pub(in crate::rustc) fn critical_wanted(&self) -> bool {
        self.waited_on(WANTS[CRITICAL])
    }

    fn waited_on(&self, want: &str) -> bool {
        self.open(want).is_some_and(|f| {
            let free = locked(&f, LOCK_EX | LOCK_NB);
            if free {
                locked(&f, LOCK_UN);
            }
            !free
        })
    }

    // The call's first token: one free at once, or with `wait` the first freed - `poll` between looks, `say` each `notice`, none
    // past `ceiling`. `None` where none came. Beside it, where it waited, the line it stood in.
    pub(in crate::rustc) fn take_first(
        &self,
        wait: Option<&Wait<'_>>,
    ) -> (Option<File>, Option<Line>) {
        let pool = self.now().unwrap_or_else(|| self.clone());
        if let Some(t) = pool.first_free(None) {
            return (Some(t), None);
        }
        let Some(w) = wait else {
            return (None, None);
        };
        // the waiter's mark and its place in line, held for the wait
        let mut line = InLine::new(pool);
        let began = Instant::now();
        let mut said = Duration::ZERO;
        let mut idle = Vec::new();
        let got = loop {
            if let Some(t) = line.look() {
                break Some(t);
            }
            let waited = began.elapsed();
            if waited >= w.ceiling {
                break None;
            }
            if waited >= said + w.notice {
                said = waited;
                (w.say)(&format!(
                    "rust-checks: waiting on a compiler token, {} s so far: all {} of the {} that it may start on held (477 T700)\n",
                    waited.as_secs(),
                    line.pool.range().len() + line.pool.own().len(),
                    line.pool.counted()
                ));
                idle = super::orphan::swept(Path::new("/proc"), &self.dir, &idle, w.say);
            }
            karo_os::arena::settle();
            std::thread::sleep(w.poll);
        };
        let stood = Line::stood(&line.began, &line.pool.kind(), line.since);
        drop(line);
        (got, Some(stood))
    }
}

// A call standing in line for its first token: the pool as its last look read it, its marks and its ticket.
struct InLine {
    pool: Pool,
    // The kind of its first ticket, and when it took it.
    began: String,
    since: SystemTime,
    want: Vec<File>,
    own: Option<Ticket>,
    // Since when each look found the critical path's last token idle (`Pool::borrowed`).
    stood: Option<Instant>,
}

impl InLine {
    fn new(pool: Pool) -> Self {
        let began = pool.kind();
        Self {
            since: SystemTime::now(),
            want: pool.want(),
            own: Ticket::new(&pool.dir, &began),
            began,
            stood: None,
            pool,
        }
    }

    // One look, by the settings as they stand: where they moved, the call's marks and ticket first moved to the line of its kind now.
    fn look(&mut self) -> Option<File> {
        if let Some(now) = self.pool.now().filter(|now| *now != self.pool) {
            self.want = now.want();
            if let Some(t) = &mut self.own {
                t.stand(&now.dir, &now.kind());
            }
            self.stood = None;
            self.pool = now;
        }
        let own = self.own.as_ref();
        let free = self.pool.first_free(own);
        free.or_else(|| self.pool.borrowed(own, &mut self.stood))
    }
}

// How a call waits for its first token.
pub(in crate::rustc) struct Wait<'a> {
    pub(in crate::rustc) ceiling: Duration,
    pub(in crate::rustc) notice: Duration,
    pub(in crate::rustc) poll: Duration,
    pub(in crate::rustc) say: &'a dyn Fn(&str),
}

// The number of the token `file` holds; none for the ninth, which has none.
fn index(file: &File) -> Option<usize> {
    let name = super::mark::token_name(file)?;
    name.strip_prefix("token-")?.parse().ok()
}

pub(in crate::rustc) fn locked(file: &File, op: i32) -> bool {
    karo_os::os_lock::asked(file, op).unwrap_or(false)
}

// A call joined to the pool: its first token and its fifo's broker, which frees every token it holds and removes the fifo when
// dropped - after the cargo it served has ended.
pub(in crate::rustc) struct Joined {
    first: File,
    // The fifo and its broker; none for a token held alone (`alone`).
    fifo: Option<PathBuf>,
    stop: Arc<AtomicBool>,
    broker: Option<JoinHandle<Duration>>,
    // The turn of the build directory it compiles in (`target_lock.rs`), let go with the tokens.
    turn: Option<Turn>,
}

impl Joined {
    // The first token the call joined on, which its start mark's `Token` line names (`mark::token`).
    pub(in crate::rustc) const fn first(&self) -> &File {
        &self.first
    }

    // A token held with no fifo: a call whose fifo could not be made runs at -j 1 on it (`jobs::joined_on`).
    pub(in crate::rustc) fn alone(first: File) -> Self {
        Self {
            first,
            fifo: None,
            stop: Arc::new(AtomicBool::new(true)),
            broker: None,
            turn: None,
        }
    }

    // The join holding `turn` too.
    pub(in crate::rustc) fn in_turn(mut self, turn: Turn) -> Self {
        self.turn = Some(turn);
        self
    }
}

impl Drop for Joined {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let lacked = self.broker.take().map(|b| {
            b.thread().unpark();
            b.join().unwrap_or_default()
        });
        if let Some(f) = &self.fifo {
            let _ = std::fs::remove_file(f);
            mark::lacked(f, lacked.unwrap_or_default());
        }
    }
}

// The cargo about to start in `env` joined to `pool` on its first token `first`: its fifo made, its variables set (any fixed -j
// taken out) and its broker started. The token given back where the fifo cannot be made.
pub(in crate::rustc) fn join(
    pool: &Pool,
    first: File,
    env: &mut BTreeMap<String, String>,
) -> Result<Joined, File> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let fifo = pool
        .dir
        .join(format!("jobserver-{}-{n}", std::process::id()));
    let _ = std::fs::remove_file(&fifo);
    // made, then opened read and write, so the open never blocks on the other end and no read waits; a path holding a NUL, a
    // fifo that cannot be made and one that cannot be opened all give the token back
    let end = CString::new(fifo.as_os_str().as_bytes())
        .ok()
        // SAFETY: `path` is a NUL-terminated string that outlives the call
        .filter(|path| unsafe { mkfifo(path.as_ptr(), 0o600) } == 0)
        .and_then(|_| {
            OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NONBLOCK)
                .open(&fifo)
                .ok()
        });
    let Some(end) = end else {
        return Err(first);
    };
    let flags = format!("-j --jobserver-auth=fifo:{}", fifo.display());
    for k in FLAGS {
        env.insert(k.to_owned(), flags.clone());
    }
    env.remove(super::jobs::CARGO);
    let stop = Arc::new(AtomicBool::new(false));
    // the settings as they stand now: its first token was taken by them, however long the wait
    let pool = pool.now().unwrap_or_else(|| pool.clone());
    let on = Broker::new(pool, end, QUIET).on(&first);
    let s = Arc::clone(&stop);
    let broker = std::thread::spawn(move || broke(on, &s));
    Ok(Joined {
        first,
        fifo: Some(fifo),
        stop,
        broker: Some(broker),
        turn: None,
    })
}

// The bytes in the fifo read back, every one: how many.
fn drain(end: &mut File) -> usize {
    let mut buf = [0u8; 64];
    let mut n = 0;
    loop {
        // a fifo this end also writes never reads 0; no byte left is `WouldBlock`
        match end.read(&mut buf) {
            Ok(k) if k > 0 => n += k,
            _ => return n,
        }
    }
}

// THE BROKER: each look ([`Broker::look`]), every byte in the fifo is read back and its token freed - a byte offered and left unread,
// or one cargo returned; the bytes cargo holds are the tokens still held. A byte offered and gone is a reader's, so another is offered
// at the next look; a byte back unread puts the next offer `quiet` away. An offer is a token free at that instant, taken only while no
// call that may take it waits for its first (`Pool::grown`); a critical build's broker that finds none says so (`Pool::short`) until a
// byte comes back, which is its cargo wanting no more. While the call's first is a lent one, a common token it would offer is
// kept as its first instead and the lent one let go. Dropped, it frees every token it holds.
pub(in crate::rustc) struct Broker {
    pool: Pool,
    end: File,
    held: Vec<File>,
    short: Option<File>,
    // The call's first token where it is lent, the same open file, so that its lock is let go here; and the one that took its place,
    // none or one.
    lent: Option<File>,
    own: Vec<File>,
    quiet: Duration,
    next: Duration,
    // Since when no token could be offered to a cargo that has left none unread, and how long that has been in all.
    lacks: Option<Duration>,
    lacked: Duration,
}

impl Broker {
    // `pool`'s broker on the fifo's `end`, no token held yet.
    pub(in crate::rustc) const fn new(pool: Pool, end: File, quiet: Duration) -> Self {
        Self {
            pool,
            end,
            held: Vec::new(),
            short: None,
            lent: None,
            own: Vec::new(),
            quiet,
            next: Duration::ZERO,
            lacks: None,
            lacked: Duration::ZERO,
        }
    }

    // How long, to `now`, the call had no further token to take. AT MOST what it waited: a cargo with no crate ready to compile asks for
    // none, and only an offer left unread shows that.
    // PROCESS: COMPILER_PLACES_SHARED.further_wait_logged
    pub(in crate::rustc) fn lacked(&self, now: Duration) -> Duration {
        self.lacked
            + self
                .lacks
                .map_or(Duration::ZERO, |since| now.saturating_sub(since))
    }

    // This broker for a call that started on `first`.
    pub(in crate::rustc) fn on(mut self, first: &File) -> Self {
        let lent = self.pool.is_lent(first);
        self.lent = lent.then(|| first.try_clone().ok()).flatten();
        self
    }

    // `token` kept as the call's first, the lent one let go: the lock is the open file's, whoever else holds it open.
    fn give_back(&mut self, token: File) {
        if let Some(lent) = self.lent.take() {
            locked(&lent, LOCK_UN);
        }
        self.own.push(token);
    }

    // The call wants no further token, or has one offered.
    fn served(&mut self, now: Duration) {
        self.lacked = self.lacked(now);
        self.lacks = None;
    }

    // One look, `now` since the broker began.
    pub(in crate::rustc) fn look(&mut self, now: Duration) {
        let back = drain(&mut self.end);
        self.held.truncate(self.held.len().saturating_sub(back));
        if back > 0 {
            self.next = now + self.quiet;
            self.short = None;
            self.served(now);
        }
        let regained = self.lent.as_ref().and_then(|_| self.pool.regained());
        if let Some(t) = regained {
            self.give_back(t);
        } else if now >= self.next {
            if let Some(t) = self.pool.grown() {
                self.served(now);
                if self.lent.is_some() && self.pool.is_common(&t) {
                    self.give_back(t);
                } else if (&self.end).write_all(&[TOKEN]).is_ok() {
                    self.held.push(t);
                }
            } else {
                self.lacks.get_or_insert(now);
                if self.short.is_none() {
                    self.short = self.pool.short();
                }
            }
        }
    }
}

// A broker's looks, one a [`TICK`], until `stop`, which wakes it; how long the call had no further token to take.
fn broke(mut broker: Broker, stop: &AtomicBool) -> Duration {
    let began = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        broker.look(began.elapsed());
        std::thread::park_timeout(TICK);
    }
    broker.lacked(began.elapsed())
}
