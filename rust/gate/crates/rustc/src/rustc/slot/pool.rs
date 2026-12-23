// THE TOKEN POOL (477 T700; the GM 2026-12-17 ~05:2xZ: "Why do we have a limit on the number of compilers per builder when the
// thing that we're trying to throttle is the total number of simultaneously running compilers? ... making it so that only a safe
// number of compilers are running at a time by doing just whatever locking we need to do seems like the obvious thing"). Since 477
// T628 each slot's cargo ran at a fixed -j, so the rustc at once were slots x jobs: a lone build (the tier's promotion) took 3
// while 19 cores idled, and raising a -j raised the worst case with it (477 T689: ~22 rustc, ~9.0 GiB).
//
// So the machine has ONE pool of `L7R_BUILD_TOKENS` compiler tokens, files `token-<i>` beside the slot files, each held by an
// `flock(2)` of its open file - a holder that dies, killed or not, frees its tokens with no daemon and nothing to clear. Every cargo
// a slot's take starts joins the pool through a GNU make jobserver of its own: a fifo (`jobserver-<pid>-<n>`) named to it by
// `CARGO_MAKEFLAGS` and `MAKEFLAGS` as `--jobserver-auth=fifo:<path>`, which cargo 1.87 joins (verified 2026-12-17 on a scratch
// build of `l7r_gate_core`: a fifo of no tokens ran one rustc at a time, 5 m 07 s; two tokens 2 m 10 s) and hands on to each rustc
// it starts. The call takes one token before its cargo starts - cargo's own, the one job it runs with no byte read - and a broker
// thread (`Joined`) feeds the fifo one byte at a time from the pool while cargo reads them, and takes back and frees each byte
// cargo returns or leaves unread. A lone build so grows to every token, and the rustc at once machine-wide are the pool's count
// however many calls share it.
//
// WHY A FIFO A CALL, NOT ONE LONG-LIVED FIFO (deliberate deviation from the task line's "a long-lived jobserver"): a byte read from
// a shared fifo by a process the memguard kills is lost for good, and nothing can tell a lost byte from a held one, so the shared
// pool would shrink with each kill (2026-12-16: memguard killed a rustc and the lane's runner, 477 T621); and one fifo cannot keep
// tokens back for the critical path. A flock is freed by its holder's death, and a call's broker takes only the tokens its run may
// (below), so both hold. The pool is still the one machine-wide count the task asks; only the fifo is per call.
//
// THE RESERVED TOKENS (`L7R_BUILD_TOKENS_RESERVED`): tokens `0..k` are taken only by a run marked `L7R_BUILD_CRITICAL` - the
// correctness tier's checks and the lane gate's builds (`lane_tier::snapshot::command` and `lane_base::ask::in_tree`) - so a promotion
// or a landing always has k to start on; every other call takes from past them, and never fewer than one token.
//
// THE LANE'S OWN TOKEN (`L7R_BUILD_TOKENS_EXPRESS`, 489 T47, the GM 2026-12-17: "a 0.1-second test does not need to wait nine minutes
// on a really slow compile"): the tokens just past the reserve are a small-lane build's alone, and for its FIRST token only, asked where
// no common one is free - so a short build starts while the long ones hold every token they may, and none grows by it. At the
// defaults: 0-1 the critical path's, 2-3 the lane's, 4-7 common; of the four left at 8 GiB (489 T76) the lane and the long builds have
// one each, since a common token is always left. WHY: lane builds that held their place waited about 120 min for a first
// token over 12 h (`docs/records/measurements/2026-12-19/489-t47-express-lane/results.md`).
//
// IDLE TOKENS ARE LENT (494 T22, `policy.rs`): the tokens kept for the critical path and the lane stood idle while the long builds shared
// four - 4.2 of the 8 in use while a build waited (497 T34). So a build GROWS by them too, after the common ones, while nobody entitled
// to them waits. A build's FIRST token is never a lent one: it is held to the build's end. One it grew by is held while its cargo has
// crates ready to compile, not for one rustc: cargo starts the next on it (497 T91: 12 crates ready, one token given back after the 12th).
// The count stands, so the rustc at once are at most what they were.
//
// THE CRITICAL PATH'S TWO ARE NOT LENT (511 T14; `docs/records/measurements/2026-12-23/511-t14-lent-places/results.md`): a lent token comes back
// only when its cargo has no crate ready, so on 2026-12-23 promotion's check stood on one token for 20 minutes, its `MORE` held, beside a
// build that had borrowed 0, 1 and 2. So 0 and 1 are no ordinary build's, at any time, and the lane's two are lent as before. Back-outs:
// the policy's word `one` (0 alone kept back) or `all`.
//
// THE NINTH TOKEN (497 T96; the GM 2026-12-20: "increasing the max simulataneous compilers but only for quick compiles"): one more file,
// `token-quick`, past the count - a small-lane build's FIRST token alone, where every other it may start on is held. It has no number, so
// no look over the eight reaches it: never lent, never grown by, never a long or a critical build's. It is left untaken while the shared
// memory in use stands near memguard's kill (`mem_limit::quick`), under a limit that lowers the count, at a count set by hand, and at
// the policy's word `eight`. WHY: 1,126 quick builds and checks of 2026-12-20T05:25Z to 11:40Z waited 24 minutes an hour, 21.8% of them
// longer than they ran. A replay gave this 0.8 of those minutes, too coarse to rank it, so it is judged live (the audit's entry).
//
// A SHORT BUILD FIRST (494 T22): a long build's first token is not taken while a lane or critical build waits for its own.
// A CRITICAL BUILD'S FIRST BEFORE A SHORT ONE'S (501 T37): nor a lane build's, but the ninth, while a critical build waits for its own,
// so the next token freed is the critical build's (promotion's checks spent a quarter of 73-88 min waiting on a token, 2026-12-21).
//
// A CRITICAL BUILD GROWS FIRST (497 T91): past its first token a critical build raced every other broker for each token freed, and
// develop's refresh, which promotion waits for, compiled 13.2 min on 2026-12-20 while all eight were in use. So while it is short of a token
// its broker holds a shared lock on `MORE`, from a look that finds none free to the first byte that comes back unread, and no other
// build grows meanwhile. A FIRST token does not give way: critical builds ran for 830 of 1,440 min to 2026-12-20T11:45Z, and
// ordinary ones would have stood still through them.
//
// A BUILDER'S GATE BUILD GOES FIRST (499 T57, a trial; `docs/records/measurements/2026-12-20/499-t50-gate-build-seconds/results.md`):
// a builder waits on its tree's `l7r-gate` build, and 200 of 2026-12-20's 208 ran beside other compiles at 3.5 to 4.8 times the rate
// of the 8 alone, holding a mean 2.9 tokens. So that build (`build-slot.sh`'s `_build_slot_gate`, the shell's alone) marks its wait for
// a first token on [`GATE`], which a long build's first gives way to as to a short one's, and while it is short of a further token it
// holds [`GATE_MORE`], which every build's growth here gives way to - a critical build's alone excepted, which still grows first. A
// pre-warm reads both as asked ([`Pool::asked`]). The count stands; a token given there is one another compile waits for.
// Its back-out: `echo off > ~/.cache/l7r-build-slots/gate-first`.
//
// THE WAITER FIRST: a call waiting for its first token holds a shared lock on each of `WANTS` whose tokens it may take, for the wait, and
// no broker takes a further token of that kind meanwhile, so every call runs one rustc before any runs a second. (One mark for all
// three, as before T22 and at `places`, stops every build's growth while one long build waits, the tokens it may not take idle.) A wait is the slot's: booked as
// a `slot-wait` `Phase` line and said each minute, with no ceiling - never a compile outside the count (its plan review); a
// holder that dies frees its tokens, and one left with no compiler and no directory is ended by the waiter (`orphan.rs`, 497 T12),
// so only a live compile is waited on.

use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::os::unix::io::AsRawFd as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// How many compiler tokens the machine has; `0` is no pool (cargo's own -j: a back-out, never a setting).
pub(in crate::rustc) const TOKENS: &str = "L7R_BUILD_TOKENS";
// PROCESS: GUESS
// THE COUNT (UNRESEARCHED, a knob for RN-205's reviewer): eight, the task line's start. 477 T621's fit (3.83 GiB base, 0.235 GiB a
// rustc) puts 8 at 5.7 GiB, under the 9 rustc its samples bore (p99 7.94 GiB) and memguard's kill at about 9.3; T664's per-crate
// peaks, unmeasured, judge it.
pub(in crate::rustc) const TOKENS_DEFAULT: usize = l7r_base::mem_limit::TOKENS;
// How many of them only a run marked critical takes.
pub(in crate::rustc) const RESERVED: &str = "L7R_BUILD_TOKENS_RESERVED";
// PROCESS: GUESS
// THE RESERVE (UNRESEARCHED, a knob for RN-205's reviewer): two, the task line's start.
pub(in crate::rustc) const RESERVED_DEFAULT: usize = 2;
// How many past those only a small-lane build takes, as its first.
pub(in crate::rustc) const EXPRESS: &str = "L7R_BUILD_TOKENS_EXPRESS";
// PROCESS: GUESS
// THE LANE'S SHARE (a knob for RN-205's reviewer): two, one for each of the lane's places, MEASURED 2026-12-19 by a replay of 12 h at its
// worst case, a long build holding every common token to its end (`share.py` beside the record above): lane builds wait 509 min for a
// token at one, 64 at two and 2 at three. Each is one fewer of the long builds' six, which the replay does not charge.
pub(in crate::rustc) const EXPRESS_DEFAULT: usize = 2;
// The variables cargo reads its jobserver from (`CARGO_MAKEFLAGS` first); both set so a make between reads it too.
pub(in crate::rustc) const FLAGS: [&str; 2] = ["CARGO_MAKEFLAGS", "MAKEFLAGS"];
// The files a waiter for its first token holds a shared lock on, as many as its rank: the common tokens' (every waiter's), the lane's own
// (a lane or critical build's) and the critical path's. `build-slot.sh` names the same.
// PROCESS: NONE
const WANTS: [&str; 3] = ["token-want", "token-want-lane", "token-want-critical"];
// The file a critical build that is building holds a shared lock on while it is short of a token (497 T91).
// PROCESS: NONE
const MORE: &str = "token-want-more";
// A builder's gate build's marks (499 T57): its wait for a first token, and its want of a further one; `build-slot.sh` takes both.
// PROCESS: NONE
const GATE: &str = "token-want-gate";
// PROCESS: NONE
const GATE_MORE: &str = "token-want-gate-more";
// A lane build's rank among them, and a critical one's; a long build's is 0.
// PROCESS: NONE
const LANE: usize = 1;
// PROCESS: NONE
const CRITICAL: usize = 2;
// The ninth token's file (497 T96); `build-slot.sh` names the same.
// PROCESS: NONE
pub(in crate::rustc) const QUICK: &str = "token-quick";
// How often a broker looks at its fifo (GUESS: a byte unread this long has no reader blocked on it; a lone build grows to 8
// tokens in 8 looks).
// PROCESS: GUESS
const TICK: Duration = Duration::from_millis(25);
// How long a broker waits to offer again after a byte came back unread (GUESS: a reader that starts just then waits this long).
// PROCESS: GUESS
const QUIET: Duration = Duration::from_millis(250);
// The byte a token is (GNU make's own).
const TOKEN: u8 = b'+';

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
    fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> i32;
}
// PROCESS: NONE
const LOCK_SH: i32 = 1;
// PROCESS: NONE
const LOCK_EX: i32 = 2;
// PROCESS: NONE
const LOCK_NB: i32 = 4;
// PROCESS: NONE
const LOCK_UN: i32 = 8;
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
    // The cgroup whose live memory limit may lower the count (489 T76, `Slots::with_limit`); none: the count stands.
    pub(in crate::rustc) cgroup: Option<PathBuf>,
    // Where idle tokens are lent (`policy.rs`), the first of the lane's own and the first common one; none: nothing is lent.
    pub(in crate::rustc) lent: Option<(usize, usize)>,
    // How many of the critical path's tokens, from `0`, this run never borrows (511 T14); none for a critical run.
    pub(in crate::rustc) kept: usize,
    // Whether the policy gives the lane the ninth token (`QUICK`).
    pub(in crate::rustc) ninth: bool,
}

impl Pool {
    // The pool under `dir` as the run's environment has it: none at `L7R_BUILD_TOKENS=0`; `critical` takes the reserved tokens too.
    pub(in crate::rustc) fn of(
        env: &dyn Fn(&str) -> Option<String>,
        dir: &Path,
        critical: bool,
    ) -> Option<Self> {
        let knob = |k: &str, d: usize| env(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
        let count = knob(TOKENS, TOKENS_DEFAULT);
        let most = count.saturating_sub(1);
        let reserved = knob(RESERVED, RESERVED_DEFAULT).min(most);
        let express = knob(EXPRESS, EXPRESS_DEFAULT).min(most - reserved);
        (count > 0).then(|| Self {
            dir: dir.to_path_buf(),
            count,
            from: if critical { 0 } else { reserved + express },
            express: if critical { 0 } else { express },
            lane: false,
            cgroup: None,
            lent: super::policy::tokens(env, dir).then_some((reserved, reserved + express)),
            kept: if critical {
                0
            } else {
                super::policy::kept(env, dir)
            },
            ninth: super::policy::ninth(env, dir),
        })
    }

    // This pool as a small-lane build joins it (489 T47).
    pub(in crate::rustc) fn lane(self) -> Self {
        Self { lane: true, ..self }
    }

    // The tokens this run may take at this look, `from..count`: fewer under a lowered memory limit (489 T76), never none. A token
    // held past the lowered count is kept until its rustc ends.
    fn range(&self) -> std::ops::Range<usize> {
        let count = self.counted();
        self.from.min(count.saturating_sub(1))..count
    }

    // The tokens the machine has at this look.
    fn counted(&self) -> usize {
        use l7r_base::mem_limit;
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

    // A further token free at this instant for a build already running: a common one, else one lent - each kind only while no call
    // that may take it waits for its first.
    // None for an ordinary build while a critical one or a builder's gate build is short of one (497 T91, 499 T57).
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

    // The ninth token, taken where it is free: a lane build's alone, at the full count, with the memory in use under its line.
    fn ninth_free(&self) -> Option<File> {
        let cg = self.cgroup.as_ref()?;
        let open = self.ninth
            && self.rank() == LANE
            && self.counted() == self.count
            && l7r_base::mem_limit::quick(cg, &self.dir, std::time::SystemTime::now());
        open.then(|| self.open(QUICK).filter(|f| locked(f, LOCK_EX | LOCK_NB)))
            .flatten()
    }

    // A call's first token free at this instant: a common one, else one of the lane's own, else the ninth.
    // None for a long build while a short or critical one, or a builder's gate build, waits for its own, where tokens are lent (494 T22,
    // 499 T57); and for a short one, but the ninth, which no critical build takes, while a critical one waits for its own (501 T37).
    fn first_free(&self) -> Option<File> {
        if self.lent.is_some() {
            if self.rank() == 0 && (self.waited_on(WANTS[LANE]) || self.waited_on(GATE)) {
                return None;
            }
            if self.rank() == LANE && self.waited_on(WANTS[CRITICAL]) {
                return self.ninth_free();
            }
        }
        self.take_free()
            .or_else(|| self.free_in(self.own()))
            .or_else(|| self.ninth_free())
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
        WANTS[..=self.rank()]
            .iter()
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

    // Whether a build anyone waits for asks for a token: a call for its first, or a critical one or a builder's gate build that is
    // building for a further one.
    pub(in crate::rustc) fn asked(&self) -> bool {
        self.wanted() || self.waited_on(MORE) || self.waited_on(GATE_MORE)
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
    // past `ceiling`. `None` where none came.
    pub(in crate::rustc) fn take_first(
        &self,
        wait: Option<&Wait<'_>>,
    ) -> (Option<File>, Option<Duration>) {
        if let Some(t) = self.first_free() {
            return (Some(t), None);
        }
        let Some(w) = wait else {
            return (None, None);
        };
        // the waiter's mark, held for the wait
        let want = self.want();
        let began = Instant::now();
        let mut said = Duration::ZERO;
        let mut idle = Vec::new();
        let got = loop {
            if let Some(t) = self.first_free() {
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
                    self.range().len() + self.own().len(),
                    self.counted()
                ));
                idle = super::orphan::swept(Path::new("/proc"), &self.dir, &idle, w.say);
            }
            l7r_base::arena::settle();
            std::thread::sleep(w.poll);
        };
        drop(want);
        (got, Some(began.elapsed()))
    }
}

// How a call waits for its first token.
pub(in crate::rustc) struct Wait<'a> {
    pub(in crate::rustc) ceiling: Duration,
    pub(in crate::rustc) notice: Duration,
    pub(in crate::rustc) poll: Duration,
    pub(in crate::rustc) say: &'a dyn Fn(&str),
}

fn locked(file: &File, op: i32) -> bool {
    // SAFETY: flock(2) on a descriptor this process holds open touches no memory
    unsafe { flock(file.as_raw_fd(), op) == 0 }
}

// A call joined to the pool: its first token and its fifo's broker, which frees every token it holds and removes the fifo when
// dropped - after the cargo it served has ended.
pub(in crate::rustc) struct Joined {
    first: File,
    // The fifo and its broker; none for a token held alone (`alone`).
    fifo: Option<PathBuf>,
    stop: Arc<AtomicBool>,
    broker: Option<JoinHandle<()>>,
}

impl Joined {
    // The first token the call joined on, which its start mark's `Token` line names (499 T30, `mark::token`).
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
        }
    }
}

impl Drop for Joined {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(b) = self.broker.take() {
            let _ = b.join();
        }
        if let Some(f) = &self.fifo {
            let _ = std::fs::remove_file(f);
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
    let (p, s) = (pool.clone(), Arc::clone(&stop));
    let broker = std::thread::spawn(move || broke(&p, end, &s, TICK, QUIET));
    Ok(Joined {
        first,
        fifo: Some(fifo),
        stop,
        broker: Some(broker),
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

// THE BROKER: each `tick`, every byte in the fifo is read back and its token freed - a byte offered and left unread, or one cargo
// returned; the bytes cargo holds are the tokens still held. A byte offered and gone is a reader's, so another is offered at the
// next look; a byte back unread puts the next offer `quiet` away. An offer is a token free at that instant, taken only while no
// call that may take it waits for its first (`Pool::grown`); a critical build's broker that finds none says so (`Pool::short`) until a
// byte comes back, which is its cargo wanting no more. Ends at `stop`, every token it holds freed.
pub(in crate::rustc) fn broke(
    pool: &Pool,
    mut end: File,
    stop: &AtomicBool,
    tick: Duration,
    quiet: Duration,
) {
    let mut held: Vec<File> = Vec::new();
    let mut short: Option<File> = None;
    let mut next = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(tick);
        let back = drain(&mut end);
        held.truncate(held.len().saturating_sub(back));
        if back > 0 {
            next = Instant::now() + quiet;
            short = None;
        }
        if Instant::now() >= next {
            if let Some(t) = pool.grown() {
                if (&end).write_all(&[TOKEN]).is_ok() {
                    held.push(t);
                }
            } else if short.is_none() {
                short = pool.short();
            }
        }
    }
}
