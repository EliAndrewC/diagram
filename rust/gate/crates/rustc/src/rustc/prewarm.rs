// THE PRE-WARM (feature 451 T316; the GM 2026-11-26: "would it make sense to begin compiling immediately within a work tree
// builder?"): `l7r-gate rust prewarm --since <commit>`, started detached by `make builder-tree` when it hands a pool tree out
// (`task_tree/src/builder_tree.rs`). A pool tree's build cache is warm for what the tree last built; the commits others landed since are
// compiled by the builder's first test run, and a builder reads for a median 4.6 to 5.7 minutes before its first source edit
// (`docs/records/measurements/2026-11-26/split-reproduction`). So the test builds of the crates whose build moved are asked while it reads.
//
// - WHAT IS BUILT: each crate whose build reads a file the commits `<since>..HEAD` changed - its own sources, a crate's it builds
//   from, the workspace's manifests (`Kept::reads_any` over the lint key's inputs, `Reads::Source`) - fewest dependencies first. The
//   build is the one a real run asks first (`stepped`, 449 T93's `binary_key`): `cargo test --no-run`, its words and environment from
//   the builder every cargo call of the checks uses (`cargo_call`), so the run then finds it fresh. Nothing is run and no result is
//   kept: a kept result is a real run's alone. The counting build (`test-counters`) is not warmed, and a coverage
//   build only on a fix-up's handout (`--cover`, 468 T229: its first `make crate-checks` compiled 20 to 38 crates cold, 218-432 s), each
//   moved crate's after the test builds, in its family's cover directory with the coverage run's own words (`cover::warm_words`).
// - IT KEEPS THE SMALL LANE'S KEYS (feature 451 T367, T411). A passing build keeps the key a wide build of the checks keeps
//   (`kept/alone.rs`'s `keeping`), told as the checks tell it - the test build by the binary key's words (`binary_args`), so a
//   builder's first test build after a handout is told alone and never waits for a wide slot. Measured 2026-11-27 from the clone's
//   event log over the three hours after T347 landed: 28 of the 29 first test builds of a crate in a tree after a handout were
//   told wide. Then, after every test build, EACH PASS OF EACH CRATE'S LINT (`lint.rs`'s `passes` and `told`, `-D warnings --no-deps`
//   handed on): clippy's check units are not the test build's, so without them a builder's first lint compiled 2.5 to 28.9 s in a
//   wide slot (451 T355's record). A red pass is its crate's last, as in the lint, and keeps no key. `L7R_PREWARM_LINT=0` warms
//   the test builds alone.
// PROCESS: POOL_TREE_PREWARMED
// - IT YIELDS BETWEEN CRATES. It is the one compile nobody waits on, so it STARTS a crate only while a slot is SPARE: it takes one
//   only where one is free at that instant (`slot::free_now`) and a second is free beside it (`slot::spare`), and never waits in
//   the slots' queue. A real run of the checks in ITS tree (a live member of the run lock's record, `runlock::cmds`; the pre-warm
//   joins none) ends it, that run having the build from there, and so does its ceiling; with no slot spare it starts nothing more
//   until two are free. With one slot on the machine it never builds. While a build on the critical path waits for a slot
//   (`critical-wait` held, 477 T706) it starts none, and the one in flight it kills (the "never cuts" rule's one exception, below).
// - A FIX-UP'S COVERAGE BUILDS GO ON PAST ITS BUILDER'S TEST RUN, THE GATE'S RED CRATES FIRST (468 T254). A coverage build has its
//   own cover directory, which a test or lint run never builds: such a run takes the test builds and lint passes (`stop_before`),
//   and the coverage builds go on until a coverage run (`rust cover`, `rust uncovered`) starts in the tree. The red crates named
//   after `--cover` (the gate's, from the fix-up's repair entry) have their coverage builds asked before every other build, moved
//   or not. WHY: 468 T229's pre-warm warmed 0 coverage builds in 2 of 2 fix-ups - each builder's first `rust-test` or `lint-fix`,
//   2 to 3 min after its handout, ended it with its coverage builds queued behind 34-35 test builds - while the handout-to-first-
//   coverage-build lead is a median 7.8 min (1.3-41.9, 32 fix-ups) and every cold first coverage run (23 of 29 on 2026-12-05,
//   3,206 s) was shorter than its own (`docs/records/measurements/2026-12-05/468-t235-fixup-cover-prewarm/results.md`).
//   The handout names the repair entry too (`--repair <id>`, 468 T276): its gate goes on finding reds after the handout and the
//   lane appends them to that entry, so the pre-warm reads it again before each build and asks a crate red since next (`late.rs`).
// - IT YIELDS TO A BUILDER THAT ARRIVES (468 T240). A pool tree's release starts a pre-warm too, while the tree is idle
//   (`task`'s `builder_tree/prewarm.rs`), so a handout can find one at work. The handout brings the tree to its start: a pre-warm
//   whose tree's HEAD is no longer the commit it builds for ends before its next build (`moved_on`), the one in flight finished
//   first; where the handout left HEAD where it was, the pre-warm goes on building what the builder needs, and the builder's first
//   run of the checks ends it as above. The handout's own pre-warm waits its turn on the tree's `prewarm.lock` for as long as a
//   pre-warm lasts (`turn`, its ceiling), where it gave up after a second and started nothing.
// - IT NEVER CUTS A BUILD IN FLIGHT (feature 451 T336). The first form killed its cargo, and the rustc under it, the moment a real
//   run started or the last slot was taken. A test build killed while its rustc is past the front end can leave the crate's last
//   FINISHED incremental session - the one the next build starts from - written into, and every later link of that crate then
//   fails (`rust-lld: error: undefined hidden symbol ... .llvm.<n>`) until the crate's incremental directories are removed.
//   Measured 2026-11-26 on `rust/guard`: of 54 tries with a build cut, 29 then failed to link (SIGTERM 16 of 31, SIGKILL 7 of 10,
//   SIGINT 6 of 13) - each of them a cut that had changed files of the finished session in place, none a cut in the build's
//   first 3 s - and none of 20 tries left to finish did (`docs/records/measurements/2026-11-26/prewarm-link/`). (Inferred, not read in
//   rustc: the working session's files are hard links of the finished one's, written in place under the dev profile's
//   `opt-level = 2`.) No moment safe to kill at is visible from outside, so the crate in flight is always finished, its slot held
//   until then: a real run's call waits on cargo's own lock of the build directory for the rest of that one crate, holding no build
//   slot while it does (461 T253, `target_lock.rs`), and a compile
//   of another tree can wait in the slots' queue as long (of 160 crates pre-warmed on 2026-11-26 the median took 2.0 s, nine in
//   ten under 13.0 s, the longest, `rust/mode_a`, 82.7 s; the limitation accepted and the alternatives priced in
//   `docs/process/audits/builder-prewarm.md`). Do not bring the kill back to shorten that wait: a failed link costs its builder a
//   from-nothing rebuild (`stale.rs` heals it once), and the wait is bounded by one crate. THE ONE EXCEPTION (477 T706,
//   `slot/critical.rs`): while a build on the critical path - the correctness tier's promotion - waits for a slot, the pre-warm
//   starts nothing and KILLS the build in flight, asking it again once none waits: that wait is the one a session waits on
//   (check-2996, 2026-12-17, 300+ s behind a pre-warm and a tool build), and the heal's rebuild falls on a builder, not on it.
// - A HUNG BUILD IS KILLED (470 T18), AND ITS SLOT IS KEPT TO ITS END (470 T42). One crate's build is not always bounded: on
//   2026-12-01 a pre-warm's cargo of `rust/guard` (in `diagram-backlog-t270`) sat 5h36m in one build, holding one of the two
//   build slots, so every other tree's checks queued for the one left, until the session killed it. T18 then let the slot go the
//   moment the pre-warm would yield - a real run in its tree, no slot spare, its ceiling - the build finishing without one. DO NOT
//   BRING THAT BACK: a slot given back is taken at once by a waiter, so the build in flight became a compile beside the slots'
//   count, started exactly when the machine was crowded ("no slot spare"). Measured 2026-12-01T12Z..12-02T10Z from the clone's
//   event log: 117 pre-warm builds of 30 s or more, 123.3 minutes, most of them `rust/guard/shared` at 90 to 150 s a handout,
//   with lines such as "116.2 s, 115.6 s of it finishing after a run started ... its build slot given back" - the largest
//   compile the slots did not bound, while the two memguard kills of 2026-12-02 came at 4 cargo and 20 to 22 rustc against 2 wide
//   slots and 1 small (470 T40, `docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md`). The hung bound is what ends a build
//   that holds its slot too long, and a real run in its own tree loses nothing to the kept slot: it waits on cargo's lock of the
//   build directory, holding no slot, until this build ends (461 T253). A build still running at `L7R_PREWARM_HUNG` (fifteen minutes,
//   eleven times the longest crate measured) is taken for hung: its process group is killed, its line says so (code 137), and
//   the pre-warm starts nothing more. A link that kill leaves mixed is the one case `stale.rs` heals, once, at the builder's next
//   build - the cost the rule above prices, paid only after fifteen minutes of a build that was not building. A lint pass is one
//   such build: it takes, keeps and is killed by the same rules (470 T07, pinned by its own two tests). Measured 2026-12-01
//   from the clone's event log: of the three handouts that day that moved a deep crate (`rust/guard/shared`, `core`), the
//   pre-warm built 9 to 29 crates' tests in 63 to 110 s and reached no lint pass - the builder's own run, or the tree's next,
//   started first and ended it - so for such a handout the lint's warm is the pre-warm's tail, never what holds a slot. The
//   cause of the 2026-12-01 hang was never read, so a hung build is read from `/proc` BEFORE its kill (470 T20, `hung.rs`).
// - A BUILD ITS PRE-WARM LEFT IS SWEPT (470 T84). That 2026-12-01 cargo outlived its pre-warm by 31 h - its own process group,
//   which the pre-warm's end does not reach - in a futex wait with no rustc under it and no lock held. So cargo's JSON goes to a
//   file read after it ends, never a pipe whose reader can go, and each build carries `BY`; each pre-warm first reads into
//   `alive/` and kills any marked build whose pre-warm is gone once it is past the hung bound (`stranded.rs`).
// - IT NEVER FAILS ANYTHING: nothing waits on it, it exits 0 whatever cargo said (a crate that does not build is the builder's own
//   run's to report), one pre-warm a tree at a time (`prewarm.lock` in the target directory), and it stops at its ceiling.
//   `L7R_PREWARM=0` is no pre-warm.
// - IT IS BOOKED APART: each cargo call it makes writes one `Phase` line, step `prewarm`, make target `prewarm` - never `build`, so
//   `make task-time` puts none of it in the task's own compile (`measure`'s `columns::category`). Its tellings' `slot-tell` lines
//   carry the same make target, so a count of a builder's tellings leaves them out.
// - IT SAYS HOW FAR IT BUILT (470 T08): where every build it was asked ended green it writes the commit it built for as the
//   tree's warm one (`prewarm-built`, the tree's own git directory), which the next handout counts the moved crates from; one
//   ended early writes nothing, so the crates it left are counted again. The handout once advanced that commit itself, and a
//   pre-warm a real run ended early left crates the next handout no longer counted as moved. EACH BUILD IT ENDED GREEN IS KEPT
//   (468 T237, `warm.rs`): the next pre-warm leaves out a build kept warm at a commit since which nothing its crate reads moved,
//   and writes the warm commit once nothing it was asked is left - so a pre-warm a builder's run cuts short still moves the
//   commit on over later handouts, where in b3 to b6 it stood at 454d97c622 from 2026-12-02. THE COVERAGE BUILDS KEEP THEIR OWN
//   BASE (468 T239, `prewarm-cover-built`): once that commit moved, every builder's pre-warm moved it past commits whose coverage
//   builds none warmed (builders run no coverage), so a fix-up's `--cover` counts its coverage builds from the commit its last
//   coverage builds all ended green at - else, none kept or git unable to diff from it, from `--since` - and advances it alone.

use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use super::kept::{binary_args, git_z, Kept, Reads, Told};
use super::{cargo_call, cover, crates, lint, phase, runlock, shown, slot, test_args, World};
use crate::Reply;

pub(super) mod hung;
pub(super) mod late;
mod stranded;
#[cfg(test)]
mod tests;
mod warm;

// The command's name, its `Phase` step and its make target.
pub(super) const STEP: &str = "prewarm";
// `0` is no pre-warm.
const OFF: &str = "L7R_PREWARM";
// The seconds a pre-warm lasts at most.
const CEILING: &str = "L7R_PREWARM_CEILING";
// `0` warms the test builds alone (feature 451 T411; GUESS, a knob, on: the passes added 17.3 s to a real handout's pre-warm of
// three crates, after 3.0 s of test builds, measured 2026-11-27 on `diagram-backlog-t271` - seconds nobody waits on, in a slot
// taken only while another is spare; `docs/records/measurements/2026-11-27/prewarm-keys/`).
const LINT: &str = "L7R_PREWARM_LINT";
// PROCESS: POOL_TREE_PREWARMED
// THE CEILING (GUESS, a knob: `L7R_PREWARM_CEILING` seconds): fifteen minutes, the build slot's own ceiling - past the 4.6 to 5.7
// minutes a builder reads before its first edit, so a pre-warm nobody cut short is never left running under a tree for long.
const CEILING_S: u64 = 900;
// The seconds one build of a crate may run before it is taken for hung and killed (470 T18).
const HUNG: &str = "L7R_PREWARM_HUNG";
// PROCESS: POOL_TREE_PREWARMED
// THE HUNG BOUND (GUESS, a knob: `L7R_PREWARM_HUNG` seconds): fifteen minutes, eleven times the longest crate pre-warmed on
// 2026-11-26 (`rust/mode_a`, 82.7 s) and the slot's own ceiling. A build still running past it is no build: on 2026-12-01 a
// pre-warm's cargo of `rust/guard` (in `diagram-backlog-t270`) sat 5h36m in one crate, holding a build slot and the tree's
// `prewarm.lock` (the next handout's pre-warm started nothing) until the session killed it.
const HUNG_S: u64 = 900;
// PROCESS: POOL_TREE_PREWARMED
// How often it looks whether its cargo is done, and for a spare slot before it starts a crate (GUESS: the slot's and the run lock's
// own half second).
const POLL: Duration = Duration::from_millis(500);
// The variable every pre-warm build carries, naming its pre-warm's pid (470 T84): how a sweep knows a build whose pre-warm is gone.
pub(super) const BY: &str = "L7R_PREWARM_BY";
const USAGE: &str =
    "usage: l7r-gate rust prewarm --since <commit> [--cover [--repair <id>] [<red crate dir> ...]]\n";
// The word after `--since <commit>` that warms each moved crate's coverage build too: a fix-up's handout (468 T229, `jobs`).
const COVER: &str = "--cover";
// The word after `--cover` naming the fix-up's repair entry, read again as the pre-warm goes for the reds the gate finds later (468 T276).
const REPAIR: &str = "--repair";
// The commit the tree's build cache is warm for, under its own git directory (470 T08): written here, where a pre-warm built
// everything it was asked, and read by the next handout as what to count the moved crates from (`task`'s `builder_tree.rs`, its
// `BUILT`, the same name: the two crates share no module, and each one's tests pin it).
const BUILT: &str = "prewarm-built";
// The commit the tree's coverage builds are warm for (468 T239), beside `BUILT`: written where a fix-up's pre-warm built every
// coverage build it was asked, and read by the next as what to count the coverage builds from - never by the test builds' base,
// which every builder's pre-warm moves on though none warms a coverage build.
const COVER_BUILT: &str = "prewarm-cover-built";

// What a pre-warm reads the time by.
pub(super) struct Knobs {
    pub(super) poll: Duration,
    pub(super) ceiling: Duration,
    pub(super) proc_root: PathBuf,
    // The seconds it waits its turn on the tree's `prewarm.lock`: a lock just let go can read held for a moment more (a child
    // another thread is starting holds a copy of the open file until its exec, as `slot.rs` says of a slot).
    pub(super) lock_s: f64,
    // How long one build may run before it is taken for hung and killed (`L7R_PREWARM_HUNG`, 470 T18).
    pub(super) hung: Duration,
    // The `/proc` the sweep for stranded builds reads (470 T84, `stranded.rs`): the machine's, a test's own.
    pub(super) strays: PathBuf,
}

impl Knobs {
    // The knobs of a run: the ceiling from `L7R_PREWARM_CEILING` where it names whole seconds.
    pub(super) fn of(world: &World) -> Self {
        let secs = |knob: &str, default: u64| {
            world
                .root
                .opt(knob)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(default)
        };
        let ceiling = Duration::from_secs(secs(CEILING, CEILING_S));
        Self {
            poll: POLL,
            ceiling,
            proc_root: PathBuf::from("/proc"),
            // 468 T240: as long as a pre-warm lasts - one an idle tree's release started, still at work when a handout comes, ends
            // once its build in flight is done where the handout moved the tree on, and builds the same commit's crates where not
            lock_s: ceiling.as_secs_f64(),
            hung: Duration::from_secs(secs(HUNG, HUNG_S)),
            strays: PathBuf::from("/proc"),
        }
    }
}

// How one crate's build ended: cargo's own exit, and how long it ran on after the moment the pre-warm would yield - a real run in
// its tree, no slot spare, the ceiling - where there was one (what never cutting a build costs, said on the crate's line).
pub(super) struct End {
    pub(super) code: i32,
    pub(super) past: Option<Duration>,
    // It ran past the hung bound and was killed (470 T18).
    pub(super) hung: bool,
    // What it was doing, read from `/proc` before the kill (470 T20, `hung.rs`): the record's path, none where it was not written.
    pub(super) record: Option<PathBuf>,
    // How long it ran before it was killed, yielded to a build on the critical path waiting for a slot (477 T706).
    pub(super) yielded: Option<Duration>,
}

// The code a killed build's `Phase` line carries: a shell's for SIGKILL.
const KILLED: i32 = 137;

// SIGKILL to the process group `pid` leads (cargo's own), so the rustc under it goes too, and to `pid` itself, should it lead none -
// by kill(2) through `l7r_base::signal` (468 T189, T193), no process started: the `kill` program it started before cannot start at
// the container's process limit (`pids.max` 2,048, reached 587 times by 2026-12-05), and a hung build then ran on, holding its slot,
// with nothing said. A pid that is not a child's - 0 (this process's own group), 1 (init; its group the whole container's) or one no
// `i32` holds - the shared guard sends nothing and says so once: the old program read 4294967295 as -1 and sent KILL to every process,
// which ended the container twice on 2026-12-05. A target gone reads ESRCH, ignored as the program's failure was.
pub(super) fn kill_group(pid: u32) {
    l7r_base::signal::send_all(&kill_targets(pid), l7r_base::signal::SIGKILL);
}

// What [`kill_group`] signals for `pid`: its group, then itself - kept apart so a test reads the shared guard's refusal of each
// (`l7r_base::signal::arg`) without a signal sent (a wrong answer here, sent, is kill(0) or kill(-1) from the test run).
pub(super) fn kill_targets(pid: u32) -> [l7r_base::signal::Target; 2] {
    use l7r_base::signal::Target;
    [Target::Group(pid), Target::Process(pid)]
}

// One build the pre-warm asks of a crate: its test build, its coverage build (a fix-up's, 468 T229), or one pass of its lint (its
// words).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Job {
    Test,
    Cover,
    Lint(&'static [&'static str]),
}

impl Job {
    // What it is, as a line says it: its test build, its coverage build, or its lint pass and the pass's words.
    fn what(self, words: &[String]) -> String {
        match self {
            Self::Test => "its test build".to_owned(),
            Self::Cover => "its coverage build".to_owned(),
            Self::Lint(_) => format!("its lint pass {}", words[2..].join(" ")),
        }
    }

    // Its words to cargo, and the words handed on to what cargo runs.
    fn words(self, world: &World, manifest: &Path) -> (Vec<String>, &'static [&'static str]) {
        match self {
            Self::Test => (test_args("test", manifest, true), &[]),
            Self::Cover => (cover::warm_words(world, manifest), &[]),
            Self::Lint(words) => (
                words.iter().map(|w| (*w).to_owned()).collect(),
                &lint::STRICT,
            ),
        }
    }

    // Its telling, as the checks tell the same build - a coverage build none, as its run tells none (`cover.rs`'s `build` takes its
    // slot by `around_as`). (Outside a repository, where the checks tell nothing, no commit moved any crate, so nothing is asked.)
    fn told(self, world: &World, manifest: &Path, kept: &Kept) -> Told {
        match self {
            Self::Test => Told::of(world, "test", manifest, kept, &binary_args("test")),
            Self::Cover => Told::wide(),
            Self::Lint(words) => lint::told(world, words, manifest, kept),
        }
    }
}

// The machine has slots and none is free: the next compile to start would wait behind this one.
// Where no place is waited for (494 T22), a call waiting for its first token is that wait, and a critical build asking for a further one (497 T91).
fn crowded(world: &World) -> bool {
    let waiting = |p: &slot::pool::Pool| p.lent.is_some() && p.asked();
    world.slots.count > 0
        && (!slot::spare(&world.slots) || world.slots.pool.as_ref().is_some_and(waiting))
}

// A run of the checks at work in the tree, by what it builds (468 T254).
#[derive(Clone, Copy, PartialEq)]
enum Run {
    // None.
    Idle,
    // A test or lint run, or any other but coverage: it has the test builds and lint passes from here, never a coverage build.
    Other,
    // A coverage run (`rust cover`, `rust uncovered`): it has the coverage builds from here too.
    Cover,
}

// The `rust <cmd>`s whose run builds the coverage builds (468 T254).
const COVERING: [&str; 2] = ["cover", "uncovered"];

fn real_run(world: &World, knobs: &Knobs) -> Run {
    let cmds: Vec<String> = runlock::dirs_of(world)
        .iter()
        .flat_map(|d| runlock::cmds(d, &knobs.proc_root))
        .collect();
    if cmds.iter().any(|c| COVERING.contains(&c.as_str())) {
        Run::Cover
    } else if cmds.is_empty() {
        Run::Idle
    } else {
        Run::Other
    }
}

// Whether the run at work takes `job` from the pre-warm: any run a test build or lint pass, only a coverage run a coverage build.
fn takes(run: Run, job: Job) -> bool {
    match run {
        Run::Idle => false,
        Run::Other => job != Job::Cover,
        Run::Cover => true,
    }
}

// The files the commits `since..head` changed (none where git cannot say).
fn changed_since(world: &World, since: &str, head: &str) -> BTreeSet<String> {
    git_z(&world.root, &["diff", "--name-only", "-z", since, head])
        .into_iter()
        .collect()
}

// For each set of changed files, the crates whose build reads one of them, a crate before the crates that build on it; and the
// content ids their builds are told by - read as a test run reads them (`test`: with what each file compiles in), so a key the
// pre-warm keeps is the one a run is told by.
fn moved(world: &World, changed: &[&BTreeSet<String>]) -> (Vec<Vec<PathBuf>>, Kept) {
    let all = crates(&world.root, &[]);
    let kept = Kept::read(world, "test", Reads::Source, &all);
    // the map crates left out while the map work is off (477 T697)
    let off = l7r_lane::map_work::off_at(&world.root);
    let lists = changed
        .iter()
        .map(|files| {
            let mut found: Vec<(usize, PathBuf)> = all
                .iter()
                .filter(|m| !super::map_work::left_out(&world.root, off, m))
                .filter(|m| kept.reads_any(&world.root, STEP, m, files))
                .map(|m| (kept.builds_from(&world.root, m), m.clone()))
                .collect();
            found.sort();
            found.into_iter().map(|(_, m)| m).collect()
        })
        .collect();
    (lists, kept)
}

// THE COVERAGE BUILDS' OWN BASE (468 T239): the commit `COVER_BUILT` keeps and the files changed since it, said as such - else,
// where none is kept or git cannot diff from it, `since` (the test builds' base, 468 T229's count) and its files. The test builds'
// base moves on with every builder's pre-warm (468 T237) while no builder warms a coverage build (builders run no coverage), so
// counted from it a fix-up's coverage builds left out each crate moved before the tree's last test pre-warm.
fn cover_base(
    world: &World,
    dir: Option<&Path>,
    since: &str,
    head: &str,
) -> (String, BTreeSet<String>, &'static str) {
    let kept = dir
        .and_then(|d| std::fs::read_to_string(d.join(COVER_BUILT)).ok())
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty());
    match kept.and_then(|k| warm::changed(&world.root, &k, head).map(|f| (k, f))) {
        Some((k, files)) => (k, files, "the tree's coverage base, prewarm-cover-built"),
        None => (
            since.to_owned(),
            changed_since(world, since, head),
            "no coverage base kept that git can diff from: the test builds' base",
        ),
    }
}

// One build of a crate, under `hold` where the machine has slots, ALWAYS to its end (the module's "never cuts"): a real run
// starting in the tree, the last slot taken or the ceiling passing while it runs is noted, with the time, and the build goes on.
// Cargo is its own process group, so a signal sent to the pre-warm's group - a terminal's, a caller's timeout - does not reach
// a rustc mid-write either. Its key is kept where it passes (`told`); its `Phase` line carries cargo's own code.
fn build(
    world: &World,
    manifest: &Path,
    job: Job,
    told: &Told,
    knobs: &Knobs,
    (hold, token): Spare,
    until: Instant,
) -> End {
    let (mut words, after) = job.words(world, manifest);
    // counted, as the checks' own builds are (feature 451 T528, `phase::compiled`): cargo's JSON on stdout, written to a file of
    // this pre-warm's and read once cargo has ended (470 T84: a pipe strands cargo when its reader goes); the format moves no
    // fingerprint, so the run after it still finds it fresh
    words.push(phase::JSON.to_owned());
    let json = world
        .target
        .join(format!("prewarm-{}.json", std::process::id()));
    let out = std::fs::create_dir_all(&world.target)
        .and_then(|()| std::fs::File::create(&json))
        .map_or_else(|_| Stdio::null(), Stdio::from);
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    let (all, mut env) = cargo_call(world, &args, manifest, after, None);
    // a coverage build in its family's cover directory, under the coverage run's own settings (468 T229)
    if job == Job::Cover {
        env = cover::warm_env(world, manifest);
    }
    // as under any holder (`slot::around`): nothing the build starts takes a second slot
    env.insert(slot::MARK.to_owned(), "1".to_owned());
    // joined to the token pool on the token `spare_slot` took (477 T700, `slot/pool.rs`), as every slot-taking cargo
    let join = slot::jobs::joined_on(&mut env, &world.slots, token);
    let hold = slot::with_pool(hold, join);
    // the mark a later pre-warm's sweep knows it by, should this one go first (470 T84, `stranded.rs`)
    env.insert(BY.to_owned(), std::process::id().to_string());
    let began = SystemTime::now();
    let mut asked: Option<Instant> = None;
    let mut cut = Cut::default();
    let start = Instant::now();
    let (code, count) = told.keeping(STEP, || {
        let started = Command::new(&world.cargo)
            .current_dir(&*world.root)
            .args(&all)
            .envs(&env)
            .env_remove("L7R_GATE_TREE")
            .stdin(Stdio::null())
            .stdout(out)
            .process_group(0)
            .spawn();
        let code = match started {
            Err(_) => 127,
            Ok(mut child) => loop {
                if let Some(status) = child.try_wait().ok().flatten() {
                    break status.code().unwrap_or(1);
                }
                // noted, never acted on mid-build: the build goes on and keeps its slot to its end (470 T42, the module's words)
                if asked.is_none()
                    && (takes(real_run(world, knobs), job)
                        || crowded(world)
                        || Instant::now() >= until)
                {
                    asked = Some(Instant::now());
                }
                if cut.now(world, knobs, (manifest, job), &mut child, start) {
                    break KILLED;
                }
                std::thread::sleep(knobs.poll);
            },
        };
        let text = std::fs::read_to_string(&json).unwrap_or_default();
        let _ = std::fs::remove_file(&json);
        let count = phase::compiled(&text).filter(|_| code == 0);
        ((code, count), code == 0)
    });
    drop(hold);
    phase::wrote_compiled(world, STEP, &[manifest], (began, code), count);
    End {
        code,
        past: asked.map(|at| at.elapsed()),
        hung: cut.hung,
        record: cut.record,
        yielded: cut.yielded,
    }
}

// Why a build in flight was killed, where it was (`build`'s poll): yielded to a build on the critical path, or hung.
#[derive(Default)]
struct Cut {
    yielded: Option<Duration>,
    hung: bool,
    record: Option<PathBuf>,
}

impl Cut {
    // Kill `child`, `start`ed for `job` of `manifest`, where a build on the critical path waits for a slot (the one cut, 477 T706,
    // `slot/critical.rs`) or it ran past the hung bound (470 T18) - true where it did, the child reaped.
    fn now(
        &mut self,
        world: &World,
        knobs: &Knobs,
        (manifest, job): (&Path, Job),
        child: &mut std::process::Child,
        start: Instant,
    ) -> bool {
        if slot::critical::waiting(&world.slots) {
            self.yielded = Some(start.elapsed());
        } else if start.elapsed() >= knobs.hung {
            // read before the kill, which ends what it shows (470 T20)
            self.record = hung::read(world, &knobs.proc_root, manifest, job, child.id());
            self.hung = true;
        } else {
            return false;
        }
        kill_group(child.id());
        let _ = child.wait();
        true
    }
}

// What is left of the queue, as a line's end says it: the crates whose test build is left, and the coverage builds and lint passes
// after them.
fn left(todo: &VecDeque<(PathBuf, Job)>, what: &str, passes: &str) -> String {
    let count = |job: Job| todo.iter().filter(|(_, j)| *j == job).count();
    let (tests, covers) = (count(Job::Test), count(Job::Cover));
    let lints = todo.len() - tests - covers;
    let after: Vec<String> = [(covers, "coverage build(s)"), (lints, "lint pass(es)")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, kind)| format!("{n} {kind} {passes}"))
        .collect();
    let mut said = format!("{tests} crate(s) {what}");
    match after.as_slice() {
        [one] => {
            let _ = write!(said, ", and {one}");
        }
        [first, second] => {
            let _ = write!(said, ", {first}, and {second}");
        }
        _ => {}
    }
    said
}

fn said(stdout: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr: String::new(),
        code,
    }
}

// The line a build of `name`'s crate ends with: warm, with its seconds, or the exit cargo gave.
pub(super) fn said_of(
    name: &str,
    job: Job,
    words: &[String],
    end: &End,
    took: Duration,
    hung: Duration,
) -> String {
    let secs = took.as_secs_f64();
    if end.hung {
        let record = end
            .record
            .as_ref()
            .map_or_else(|| "none written".to_owned(), |p| p.display().to_string());
        return format!(
            "prewarm: {name} - {} ran past {} s ({HUNG}) and was killed; its processes and cargo's locks read before the kill: \
             {record}; a link it leaves mixed is healed by the builder's next build\n",
            job.what(words),
            hung.as_secs()
        );
    }
    // what the loop's head then does - ends the pre-warm, or waits for a spare slot - it does after this crate, never during it
    let past = end.past.map_or_else(String::new, |p| {
        format!(
            ", {:.1} s of it finishing after a run started, no slot was spare or the ceiling passed",
            p.as_secs_f64()
        )
    });
    let named = words[2..].join(" ");
    match (job, end.code) {
        (Job::Test, 0) => format!("prewarm: {name} - its test build is warm ({secs:.1} s{past})\n"),
        (Job::Test, code) => format!("prewarm: {name} - cargo test --no-run exited {code}; left to the builder's own run, which says why\n"),
        (Job::Cover, 0) => format!("prewarm: {name} - its coverage build is warm ({secs:.1} s{past})\n"),
        (Job::Cover, code) => format!("prewarm: {name} - cargo test --no-run --lib (coverage) exited {code}; left to the builder's own coverage run, which says why\n"),
        (Job::Lint(_), 0) => format!("prewarm: {name} - its lint pass {named} is warm ({secs:.1} s{past})\n"),
        (Job::Lint(_), code) => format!("prewarm: {name} - cargo clippy {named} exited {code}; its later passes left to the builder's own lint, which says why\n"),
    }
}

// The jobs of a pre-warm over `crates`, in order: each crate's test build, then each of `covers`' coverage build (a fix-up's
// handout, 468 T229; counted from their own base, 468 T239), then each crate's lint passes unless `LINT` is 0. The coverage build
// before the lint: a fix-up's first `make crate-checks` compiled 20 to 38 crates cold, 218-432 s (11 fix-ups, 2026-12-05), and the
// pre-warm warmed no coverage build, while a lint pass is serial and seconds (451 T355's record). The gate's red crates' coverage
// builds (`red`, 468 T254) before them all: the one coverage build a fix-up's `make crate-checks` surely asks, cold a median of
// 114 s, where a test build the builder's own first run, 1 to 4 min after the handout, builds itself.
fn jobs(
    world: &World,
    crates: &[PathBuf],
    (red, covers): (&[PathBuf], &[PathBuf]),
) -> VecDeque<(PathBuf, Job)> {
    let mut todo: VecDeque<(PathBuf, Job)> = red.iter().map(|m| (m.clone(), Job::Cover)).collect();
    todo.extend(crates.iter().map(|m| (m.clone(), Job::Test)));
    todo.extend(
        covers
            .iter()
            .filter(|m| !red.contains(m))
            .map(|m| (m.clone(), Job::Cover)),
    );
    if world.root.opt(LINT).as_deref() != Some("0") {
        for m in crates {
            todo.extend(
                lint::passes(m)
                    .into_iter()
                    .map(|p| (m.clone(), Job::Lint(p))),
            );
        }
    }
    todo
}

// The work a pre-warm holds: each crate's manifest and the build or pass asked of it.
type Queue = VecDeque<(PathBuf, Job)>;

// The gate's red crates the workspace holds, moved or not (468 T254) - none named is none (`crates` reads none as every crate).
fn reds(world: &World, red: &[String]) -> Vec<PathBuf> {
    red.iter()
        .flat_map(|r| super::crates(&world.root, std::slice::from_ref(r)))
        .filter(|m| m.is_file())
        .collect()
}

// The line naming the gate's red crates whose coverage builds are asked first, none where none is named.
fn said_red(out: &mut String, world: &World, red: &[PathBuf]) {
    if !red.is_empty() {
        let named: Vec<String> = red.iter().map(|m| shown(world, m)).collect();
        let _ = writeln!(
            out,
            "prewarm: the gate's red crate(s) {} - their coverage build(s) asked first",
            named.join(" ")
        );
    }
}

// The line naming the builds an earlier pre-warm left warm at this commit, none where there are none.
fn said_fresh(out: &mut String, fresh: usize) {
    if fresh > 0 {
        let _ = writeln!(
            out,
            "prewarm: {fresh} build(s) warm at this commit from an earlier pre-warm, not asked again"
        );
    }
}

// `run`'s arguments: the commit, whether `--cover` was asked, the fix-up's repair entry and the red crate dirs; none on a usage error.
fn args_of(args: &[String]) -> Option<(&String, bool, Option<&str>, &[String])> {
    let (since, cover, red) = match args {
        [flag, since] if flag == "--since" => (since, false, &[][..]),
        [flag, since, more, red @ ..] if flag == "--since" && more == COVER => (since, true, red),
        _ => return None,
    };
    // the fix-up's repair entry, read again for the reds its gate finds after the handout (468 T276)
    let (repair, red) = match red {
        [flag, id, red @ ..] if flag == REPAIR => (Some(id.as_str()), red),
        [flag, ..] if flag == REPAIR => return None,
        red => (None, red),
    };
    Some((since, cover, repair, red))
}

// `l7r-gate rust prewarm --since <commit> [--cover [--repair <id>] [<red crate dir> ...]]`: what it did, a line a crate, exit 0 but for a usage error.
pub(super) fn run(world: &World, args: &[String], knobs: &Knobs) -> Reply {
    let Some((since, cover, repair, red)) = args_of(args) else {
        return said(USAGE.to_owned(), 2);
    };
    if world.root.opt(OFF).as_deref() == Some("0") {
        return said(format!("prewarm: off ({OFF}=0)\n"), 0);
    }
    // the builds an earlier pre-warm left running, past the hung bound, read and ended first (470 T84): any tree's
    let mut out = stranded::sweep(world, &knobs.strays, knobs.hung);
    let Some(_one) = turn(&world.target.join("prewarm.lock"), knobs) else {
        out.push_str("prewarm: another pre-warm of this tree is at work - nothing started\n");
        return said(out, 0);
    };
    // the commit it builds for, named once: a commit the builder makes meanwhile is not one it built
    let head = crate::plan::git_line(&world.root, &["rev-parse", "HEAD"]);
    let dir = git_dir(world);
    let tested = changed_since(world, since, &head);
    let covered = cover.then(|| cover_base(world, dir.as_deref(), since, &head));
    let mut changed = vec![&tested];
    changed.extend(covered.as_ref().map(|(_, files, _)| files));
    let (mut lists, kept) = moved(world, &changed);
    let covers = cover.then(|| lists.pop()).flatten().unwrap_or_default();
    let crates = lists.pop().unwrap_or_default();
    // the gate's red crates the workspace holds, moved or not (468 T254) - none named is none (`crates` reads none as every crate)
    let red = reds(world, red);
    let mut todo = jobs(world, &crates, (&red, &covers));
    // whether every test build and lint pass, and every coverage build, it ran ended green: each base advances on its own
    let (mut green, mut green_covers) = (true, true);
    said_moved(
        &mut out,
        (&crates, since),
        covered.as_ref().map(|(base, _, how)| (base.as_str(), *how)),
        &covers,
    );
    said_red(&mut out, world, &red);
    let mut late = late::Late::of(world, repair, &todo, &red);
    // the builds an earlier pre-warm, cut short, left warm at a commit since which nothing they read moved (468 T237, `warm.rs`)
    let mut warm = warm::Warm::read(dir.as_deref());
    said_fresh(&mut out, warm.leave_out(world, &kept, &head, &mut todo));
    let until = Instant::now() + knobs.ceiling;
    // the test builds and lint passes a test or lint run took from it, its coverage builds going on (468 T254)
    let mut handed: VecDeque<(PathBuf, Job)> = VecDeque::new();
    loop {
        out.push_str(&late.join(world, &mut todo));
        let Some((manifest, job)) = todo.front().cloned() else {
            break;
        };
        match stop_before(world, knobs, &head, (&mut todo, &mut handed), until) {
            Next::Go => {}
            Next::Handed(why) => {
                out.push_str(&why);
                continue;
            }
            Next::Stop(why) => {
                out.push_str(&why);
                break;
            }
        }
        let (words, _) = job.words(world, &manifest);
        let Ok((hold, token)) = spare_slot(world, &manifest, &words) else {
            // no slot free, none spare beside it, or no token free: a real compile's first
            std::thread::sleep(knobs.poll);
            continue;
        };
        let began = Instant::now();
        let told = job.told(world, &manifest, &kept);
        let end = build(world, &manifest, job, &told, knobs, (hold, token), until);
        if let Some(ran) = end.yielded {
            // kept at the queue's head, asked again once no critical build waits (`spare_slot`)
            let _ = writeln!(
                out,
                "prewarm: {} - {} yielded to a build on the critical path waiting for a slot (477 T706): killed after {:.1} s, asked again once none waits",
                shown(world, &manifest),
                job.what(&words),
                ran.as_secs_f64()
            );
            continue;
        }
        if job == Job::Cover {
            green_covers &= end.code == 0;
        } else {
            green &= end.code == 0;
        }
        if end.code == 0 {
            warm.built(world, &manifest, job, &head);
        }
        todo.pop_front();
        let line = said_of(
            &shown(world, &manifest),
            job,
            &words,
            &end,
            began.elapsed(),
            knobs.hung,
        );
        out.push_str(&line);
        if after(&mut out, &mut todo, &end, (&manifest, job)) {
            break;
        }
    }
    // what a run took is still not built here: neither base advances past it
    todo.extend(handed);
    advance(
        dir.as_deref(),
        &head,
        &todo,
        (green, cover && green_covers),
        &warm,
    );
    said(out, 0)
}

// What follows a crate's build in `run`, true where the pre-warm ends: a hung build ends it, a red lint pass is its crate's last.
fn after(
    out: &mut String,
    todo: &mut VecDeque<(PathBuf, Job)>,
    end: &End,
    (manifest, job): (&Path, Job),
) -> bool {
    if end.hung {
        // a build that hangs says the tree's build is wrong: nothing more is started on it
        let _ = writeln!(
            out,
            "prewarm: a build hung - {}",
            left(todo, "not built", "not run")
        );
        return true;
    }
    if matches!(job, Job::Lint(_)) && end.code != 0 {
        // a red pass is the lint's last, as in the lint itself (`lint::linted`)
        todo.retain(|(m, j)| m.as_path() != manifest || *j == Job::Test);
    }
    false
}

// Each base the pre-warm earned, advanced to `head`: the test builds' where none is left in `todo` and all it ran ended green,
// the coverage builds' likewise (`covers_green` false where it built none asked) - the coverage builds come before the lint
// passes, so a pre-warm cut short among the passes still advances the coverage base; the warm builds kept as they stand.
fn advance(
    dir: Option<&Path>,
    head: &str,
    todo: &VecDeque<(PathBuf, Job)>,
    (green, covers_green): (bool, bool),
    warm: &warm::Warm,
) {
    let left = |cover: bool| todo.iter().any(|(_, j)| (*j == Job::Cover) == cover);
    let advanced = !left(false) && green && !head.is_empty();
    let covers_advanced = covers_green && !left(true) && !head.is_empty();
    if advanced {
        warm_at(dir, BUILT, head);
    }
    if covers_advanced {
        warm_at(dir, COVER_BUILT, head);
    }
    warm.keep(advanced, covers_advanced);
}

// The pre-warm's opening lines: how many crates' builds moved since `since`, and with `--cover` how many coverage builds moved
// since their base and why that base.
fn said_moved(
    out: &mut String,
    (crates, since): (&[PathBuf], &str),
    covered: Option<(&str, &str)>,
    covers: &[PathBuf],
) {
    let _ = writeln!(
        out,
        "prewarm: {} crate(s) whose build moved since {since}",
        crates.len()
    );
    if let Some((base, how)) = covered {
        let _ = writeln!(
            out,
            "prewarm: {} crate(s) whose coverage build moved since {base} ({how})",
            covers.len()
        );
    }
}

// What the pre-warm does before its next build.
enum Next {
    Go,
    // A test or lint run took the test builds and lint passes; the coverage builds go on (468 T254) - the line saying so.
    Handed(String),
    // It builds nothing more - the line it ends on.
    Stop(String),
}

// Asked before each build: the tree moved on from `head` (468 T240), a real run of the checks started in it, or its ceiling
// `until` passed - each the line it ends on, `todo` named as left. A coverage run ends it; a test or lint run takes the test builds
// and lint passes (into `handed`) and ends it only where no coverage build is left, whose own cover directory no such run builds
// (468 T254: T229's fix-up pre-warms warmed 0 coverage builds, each ended by its builder's first `rust-test` or `lint-fix`).
fn stop_before(
    world: &World,
    knobs: &Knobs,
    head: &str,
    (todo, handed): (&mut Queue, &mut Queue),
    until: Instant,
) -> Next {
    if let Some(now) = moved_on(world, head) {
        return Next::Stop(format!("prewarm: the tree moved from {} to {} (a handout brought it on, or a commit was made) - it builds for a commit no longer there: {}\n", short(head), short(&now), left(todo, "left to it", "with them")));
    }
    let run = real_run(world, knobs);
    if !todo.iter().any(|(_, j)| takes(run, *j)) {
        return if Instant::now() >= until {
            Next::Stop(format!(
                "prewarm: stopped at its ceiling of {} s ({CEILING}) - {}\n",
                knobs.ceiling.as_secs(),
                left(todo, "not built", "not run")
            ))
        } else {
            Next::Go
        };
    }
    let (taken, kept): (VecDeque<_>, VecDeque<_>) =
        todo.drain(..).partition(|(_, j)| takes(run, *j));
    let said = left(&taken, "left to it", "with them");
    let covers = taken.iter().any(|(_, j)| *j == Job::Cover);
    handed.extend(taken);
    *todo = kept;
    if covers {
        return Next::Stop(format!(
            "prewarm: a coverage run started in this tree and has the coverage builds from here - {said}\n"
        ));
    }
    if todo.is_empty() {
        return Next::Stop(format!(
            "prewarm: a run of the checks started in this tree and has the build from here - {said}\n"
        ));
    }
    Next::Handed(format!("prewarm: a run of the checks started in this tree and has the test builds and lint passes from here - {said}; its {} coverage build(s) go on until a coverage run starts\n", todo.len()))
}

// The build slot a pre-warm build of cargo `words` takes, asked as this tree's pre-warm: none where the machine has no slots, one free at once with another spare beside it
// (`Err` where there is no such slot - a real compile's first), its start mark written (470 T49, `slot/mark.rs`, closed by its
// `prewarm` line; `room` where `free_now` took a room slot, 472 T11).
fn spare_slot(world: &World, manifest: &Path, words: &[String]) -> Result<Spare, ()> {
    if world.slots.count == 0 {
        return Ok((None, None));
    }
    // none while a build on the critical path waits for a slot (477 T706, `slot/critical.rs`)
    if slot::critical::waiting(&world.slots) {
        return Err(());
    }
    let tree = world.root.file_name().unwrap_or_default().to_string_lossy();
    let who = format!(
        "{tree} (pid {}, pre-warm): cargo {}\n",
        std::process::id(),
        words.join(" ")
    );
    let hold = slot::free_now(&world.slots, &who)
        .filter(|_| slot::spare(&world.slots))
        .ok_or(())?;
    // and a compiler token free at once (477 T700): with none, no build - a pre-warm never compiles past the pool's count
    let token = match &world.slots.pool {
        Some(p) => Some(p.take_free().ok_or(())?),
        None => None,
    };
    // where no place is waited for (494 T22) the spare one beside it is a token: the last a long build may start on is left, and
    // every one while a critical build asks for a further (497 T91)
    if let Some(p) = world.slots.pool.as_ref().filter(|p| p.lent.is_some()) {
        drop(p.take_free().filter(|_| !p.asked()).ok_or(())?);
    }
    let crates = [shown(world, manifest)];
    slot::mark::held(
        world,
        &world.slots.dir,
        hold.mark_as("wide"),
        "prewarm",
        &crates,
    );
    Ok((Some(hold), token))
}

// What `spare_slot` took: the slot, and the token its build joins the pool on (477 T700, `slot/pool.rs`).
type Spare = (Option<slot::Hold>, Option<std::fs::File>);

// THE TREE'S `prewarm.lock`, WAITED FOR (468 T240): asked once each poll until `knobs.lock_s` passes - a pre-warm an idle tree's
// release started can still be at work when a handout starts its own, and the handout's once gave up after a second and started
// nothing. One `flock -n` a poll, never `flock_within`'s 20 ms loop over a wait as long as a pre-warm lasts.
fn turn(lock: &Path, knobs: &Knobs) -> Option<std::fs::File> {
    let until = Instant::now() + Duration::from_secs_f64(knobs.lock_s.max(0.0));
    loop {
        if let Ok(Some(held)) = l7r_base::tool::flock_within(lock, 0.0) {
            return Some(held);
        }
        if Instant::now() >= until {
            return None;
        }
        std::thread::sleep(knobs.poll);
    }
}

// THE PRE-WARM YIELDS TO A BUILDER THAT ARRIVES (468 T240): the tree's HEAD where it is no longer `head`, the commit the pre-warm
// builds for - a handout brought the tree on to its start (or a commit was made), so what is left is built for a commit no longer
// there. Asked between builds, never during one (the module's "never cuts"); none where either commit is unknown.
fn moved_on(world: &World, head: &str) -> Option<String> {
    let now = crate::plan::git_line(&world.root, &["rev-parse", "HEAD"]);
    (!head.is_empty() && !now.is_empty() && now != head).then_some(now)
}

// A commit as a line says it: its first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// The tree's own git directory, none where git names none.
fn git_dir(world: &World) -> Option<PathBuf> {
    Some(crate::plan::git_line(
        &world.root,
        &["rev-parse", "--absolute-git-dir"],
    ))
    .filter(|d| !d.is_empty())
    .map(PathBuf::from)
}

// THE BASE ADVANCES ONLY AS FAR AS IT BUILT (470 T08): every build it was asked ended green, or was kept warm at a commit since
// which nothing it reads moved (468 T237), so the tree's cache is warm for `head` and the next handout counts the moved crates from
// there. A pre-warm a real run, no spare slot or the ceiling ended early, or one a build of which did not end green, writes
// nothing, and the next handout counts again from the commit before: a build it ended green is kept (`warm.rs`) and not asked
// again, one it left is built. (A red at the handout's commit keeps that commit from
// advancing until a pre-warm ends green; the gated commits a tree is handed out at are green, so that is rare and costs re-asking
// fresh crates, never a crate left unbuilt.) The coverage builds' own base (`COVER_BUILT`, 468 T239) advances by the same rule over
// the coverage builds alone.
fn warm_at(dir: Option<&Path>, name: &str, head: &str) {
    if let Some(dir) = dir {
        let _ = std::fs::write(dir.join(name), format!("{head}\n"));
    }
}
