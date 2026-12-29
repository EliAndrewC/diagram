// THE RANKING KEPT ACROSS STOPS: the pool-idle Stop's ranking ([`super::ranked_in`]) is written beside a PRINT of every input it
// reads, and the next Stop whose print reads the same serves it again instead of ranking afresh. A ranking takes seconds on a
// busy machine, a Stop should cost a fraction of one, and between many pairs of Stops nothing the ranking reads has changed.
//
// THE PRINT ([`Print`]) is the inventory of what the ranking reads, taken from a trace of a real Stop's file reads and from the
// reading modules' file names: every entry of the clone's `specs/` to the depth of a feature's `plan/` parts; every directory of
// its `rust/` and each `Cargo.toml` (the crate walk, `held::Crates`); `.settings/`, the reviewer notes and the `Makefile`;
// the pool's, the lane's, the holds', the passes' and the starts' files in the git common directory; every ref with its value and
// the tree it is checked out in (each `git` read of the ranking is at a ref or a commit); whether the lane's two runners and
// their supervisors hold their locks; the passes lapsed now ([`crate::sched_pass::lapsed`]); the binary itself; and
// the earliest time a hold the ranking read lapses by the clock ([`lapses_at`]), past which the print is stale. A file is printed
// by its size, its change and modify times and its inode; a directory's times move when an entry is made, removed or renamed in
// it, so a check stats the paths the print holds and walks nothing.
//
// A FEATURE'S EVENT LOG, read for the day after a landing that a task waits for, grows at every tool call. It is printed by its landing
// lines alone ([`land_lines`]), and the day's end is a time the print lapses at. While such a log kept a ranking from being kept at all,
// one open task with such a wait had every reader rank afresh for days, the lane's runner at every poll.
//
// WHAT IS NEVER KEPT: a print whose file was written in the last [`RACY_SECS`] (a write in the same tick as the print could leave its
// times unchanged). Its readers and writers: the pool-idle Stop's walk, the lane runner's walk for its next brief, its run-list dry
// check, its notice of a listed task whose brief is refused for its size, and the status line's queued count with no run list standing
// ([`super::queued`]), each ranking preferring no feature.
//
// THE LANE'S RUNNERS keep theirs in memory and leave [`FILE`] alone ([`ranked_by_as`]): the print holds the binary, so a runner and a
// guard that shared the file would each write over the other's, and a poll would parse megabytes to be told that nothing changed.
//
// WHAT A RUNNER KEEPS LAPSES [`HELD_SECS`] after its ranking was made, whatever the print says. A `git` read that fails reads as an empty
// answer (`karo_records::features::tasks::blobs`), which no print tells from a true one: kept till an input moved, it left trees idle.
// The lapse bounds as well any input the print misses. It costs a ranking a minute at most, and only while a tree or a light place stands
// free: with none, the runner's walk ends before it ranks, and its notices ask for no ranking.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use super::Ranking;
use crate::builder_queue::Verdict;
use karo_lane_facts::runner;

// The kept ranking under the git common directory: its print's line, then the ranking's.
pub const FILE: &str = "karo-cache/pool-idle-ranking.json";

// How recently a printed file may have been written for the print to be kept, in seconds: a write in the same timestamp tick as
// the print (the kernel's coarse clock, a few milliseconds) could leave a file's times and size as printed, so a print whose
// newest file is younger than this is used for its own Stop alone. A GUESS, a knob: well past any tick, and short beside the 10
// seconds to minutes between the coordinator's Stops.
// PROCESS: GUESS
pub const RACY_SECS: u64 = 2;

// How long a runner's kept ranking, and the walk over it, are given again at most, in seconds: the longest a free tree waits on an answer
// that was wrong when it was made. A GUESS, a knob: a ranking takes 9 to 17 s of processor time, so a shorter one would cost more than
// a quarter of a core while a tree stands free.
// PROCESS: GUESS
pub const HELD_SECS: u64 = 60;

// The common directory's files the ranking reads. A fix's pending row is in none of them: it is read at staging and develop,
// which the print's refs hold.
// NAMES MAIN: reads main beside staging or develop
pub const COMMON: &[&str] = &[
    "builder-pool.json",
    "builder-pool.log",
    "pool-clone-refused.json",
    "pool-hold.json",
    karo_lane::pool_hold::category::FILE,
    karo_lane::pool_hold::designated::FILE,
    super::forms::FILE,
    "pool-priority.json", // a priority set or ended ranks afresh
    "sched-pass.json",
    "set-downs.jsonl",
    "task-starts.jsonl",
    "karo-lane/lane.jsonl",
    "karo-lane/repairs.jsonl",
    "karo-lane/hold.json",
    "karo-lane/findings.jsonl",
    "logs/refs/remotes/origin/main",
    "worktrees", // a paperwork tree made or dropped (`closing`)
];

// The clone's directories read whole, one level down.
pub const FLAT: [&str; 2] = [".settings", "docs/process/reviewer-notes"];

thread_local! {
    // The event logs the ranking under way read, each with the hash of its landing lines ([`land_lines`]).
    // PROCESS: NONE
    static LANDS: RefCell<Vec<(PathBuf, u64)>> = const { RefCell::new(Vec::new()) };
    // The ranking this thread of a lane's runner keeps ([`ranked_by_as`]).
    // PROCESS: NONE
    static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
    // Whether the walk under way was given the ranking [`HELD`] holds ([`verdict`]).
    // PROCESS: NONE
    static GIVEN: Cell<bool> = const { Cell::new(false) };
    // Whether a walk to keep is under way ([`verdict`]): the ranking under it is held in memory too, or there would be none to keep it by.
    // PROCESS: NONE
    static WALKING: Cell<bool> = const { Cell::new(false) };
    // The earliest time a hold the ranking under way read lapses by the clock ([`lapses_at`]).
    // PROCESS: NONE
    static LAPSES: Cell<Option<u64>> = const { Cell::new(None) };
    // How many rankings [`ranked`] made on this thread, not served kept.
    // PROCESS: NONE
    static MADE: Cell<usize> = const { Cell::new(0) };
}

// The landing lines of the event log `log`, for a reader under a ranking, whose print then holds them. Their index is kept under the git
// common directory `common`, so only what the log grew by is read: a log runs to tens of megabytes.
#[must_use]
pub fn land_lines(common: &Path, log: &Path) -> String {
    let text = landed(common, log);
    LANDS.with_borrow_mut(|l| {
        l.push((
            log.to_path_buf(),
            karo_base::kept_file::fnv(text.as_bytes()),
        ));
    });
    text
}

// [`land_lines`]' read.
fn landed(common: &Path, log: &Path) -> String {
    karo_base::kept_file::text_kept(log, common, &[r#""src":"land""#])
}

// Said by a reader of a hold that lapses at `t` (epoch seconds) by the clock alone (`super::early`): the ranking under way is
// kept no later than the earliest such time.
pub fn lapses_at(t: u64) {
    LAPSES.set(Some(LAPSES.get().map_or(t, |l| l.min(t))));
}

// How many rankings [`ranked`] made afresh on this thread.
#[must_use]
pub fn made() -> usize {
    MADE.get()
}

// A path as printed: its size, modify and change times (nanoseconds) and inode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stat {
    len: u64,
    mtime: i128,
    ctime: i128,
    ino: u64,
}

// `p` stated, following links as its readers do; none where it is absent.
pub(super) fn stat(p: &Path) -> Option<Stat> {
    use std::os::unix::fs::MetadataExt as _;
    let m = std::fs::metadata(p).ok()?;
    let ns = |s: i64, n: i64| i128::from(s) * 1_000_000_000 + i128::from(n);
    Some(Stat {
        len: m.len(),
        mtime: ns(m.mtime(), m.mtime_nsec()),
        ctime: ns(m.ctime(), m.ctime_nsec()),
        ino: m.ino(),
    })
}

// `at` and, `depth` levels down, every entry under it that `keep` keeps (a directory it refuses is neither printed nor walked).
fn walk(at: &Path, depth: usize, keep: &dyn Fn(&Path, bool) -> bool, out: &mut Vec<PathBuf>) {
    out.push(at.to_path_buf());
    if depth == 0 {
        return;
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(at)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        let dir = p.is_dir();
        if !keep(&p, dir) {
            continue;
        }
        if dir {
            walk(&p, depth - 1, keep, out);
        } else {
            out.push(p);
        }
    }
}

// The crate walk's keep (`held::Crates::read`): a directory but `target/` or a hidden one, a file only `Cargo.toml`.
fn crates(p: &Path, dir: bool) -> bool {
    let leaf = p.file_name().unwrap_or_default().to_string_lossy();
    if dir {
        leaf != "target" && !leaf.starts_with('.')
    } else {
        leaf == "Cargo.toml"
    }
}

// Every ref with its value and the tree it is checked out in; none where git gives no answer.
fn refs(common: &Path) -> Option<String> {
    let out = karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args([
                "for-each-ref",
                "--format=%(refname) %(objectname) %(worktreepath)",
            ]),
    )
    .ok()
    .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

// GUARD_EDIT_OK: feature 511 T23 - the correctness tier's supervisor added, its runner starting the builders
// Whether the lane's runner, the correctness tier's and the supervisor of each hold their locks: a runner its supervisor restarts is
// read as one living (`karo_lane::lane_wake::dispatcher_lives`).
fn locks(common: &Path) -> [bool; 4] {
    use karo_lane::lane_wake as w;
    let all = [
        runner::RUNNER_LOCK,
        w::CHECK_LOCK,
        w::SUPERVISE_LOCK,
        w::SUPERVISE_CHECK_LOCK,
    ];
    all.map(|name| runner::lock_held(common, name))
}

// The passes lapsed at `now`, epoch seconds.
fn lapsed(common: &Path, now: u64) -> Vec<String> {
    crate::sched_pass::lapsed(&crate::sched_pass::read(common), now)
}

// The running binary as printed: a rebuilt guard ranks afresh.
fn exe() -> Option<Stat> {
    std::env::current_exe().ok().as_deref().and_then(stat)
}

// What a runner's thread keeps: a ranking with its print and when it was made, and the last walk over it, by its ground ([`verdict`]).
struct Held {
    print: Print,
    ranking: Ranking,
    made: Instant,
    walked: Option<(String, Option<Verdict>)>,
}

impl Held {
    // Whether what is held may be given again: made within [`HELD_SECS`], its print reading the same. The walk is dated by its ranking,
    // so an answer over a ranking a minute old is not kept for another.
    fn still(&self, clone: &Path, common: &Path, now: u64) -> bool {
        self.made.elapsed().as_secs() < HELD_SECS && self.print.still(clone, common, now)
    }
}

// This thread's held ranking dated `secs` further back, for the tests of its lapse.
#[cfg(test)]
pub fn date_back(secs: u64) {
    HELD.with_borrow_mut(|h| {
        let h = h.as_mut().unwrap();
        h.made = h
            .made
            .checked_sub(std::time::Duration::from_secs(secs))
            .unwrap();
    });
}

// THE PRINT OF A RANKING'S INPUTS (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Print {
    clone: PathBuf,
    exe: Option<Stat>,
    refs: Option<String>,
    locks: [bool; 4],
    lapsed: Vec<String>,
    // The repairs whose brief is under way (`karo_lane::lane_wake::briefing`): the runner's own until it ends, and no log says so.
    #[serde(default)]
    briefings: Vec<String>,
    // When a hold the ranking read lapses by the clock alone ([`lapses_at`]: a task held off as too early), epoch seconds.
    #[serde(default)]
    lapses: Option<u64>,
    // The event logs the ranking read, each with the hash of its landing lines ([`land_lines`]).
    #[serde(default)]
    lands: Vec<(PathBuf, u64)>,
    paths: Vec<(PathBuf, Option<Stat>)>,
}

impl Print {
    // The print of the clone at `clone`, its git common directory `common`, at `now` (epoch seconds): its paths walked.
    #[must_use]
    pub fn take(clone: &Path, common: &Path, now: u64) -> Self {
        let mut paths = Vec::new();
        // each folder features stand in, the lookup's list, so a feature's files are walked as deep, open or closed
        for home in karo_records::features::spec_dir::folders() {
            walk(&clone.join(home), 3, &|_, _| true, &mut paths);
        }
        walk(&clone.join("rust"), usize::MAX, &crates, &mut paths);
        for d in FLAT {
            walk(&clone.join(d), 1, &|_, _| true, &mut paths);
        }
        paths.extend(
            karo_text::makefile::files(clone)
                .iter()
                .map(|f| clone.join(f)),
        );
        paths.extend(COMMON.iter().map(|f| common.join(f)));
        paths.push(super::super::tool_wait::build_file()); // a new build of the tools ends a light task's wait
        Self {
            clone: clone.to_path_buf(),
            exe: exe(),
            refs: refs(common),
            locks: locks(common),
            lapsed: lapsed(common, now),
            briefings: karo_lane::lane_wake::briefing::under_way(common),
            lapses: None,
            lands: Vec::new(),
            paths: paths
                .into_iter()
                .map(|p| {
                    let s = stat(&p);
                    (p, s)
                })
                .collect(),
        }
    }

    // Whether every input still reads as printed for `clone` at `now`: the paths stated again (none walked), the git call last.
    #[must_use]
    pub fn still(&self, clone: &Path, common: &Path, now: u64) -> bool {
        self.clone == clone
            && self.exe == exe()
            && self.paths.iter().all(|(p, s)| stat(p) == *s)
            && self.lapsed == lapsed(common, now)
            && self.lapses.is_none_or(|t| now < t)
            && self.locks == locks(common)
            && self.briefings == karo_lane::lane_wake::briefing::under_way(common)
            && self
                .lands
                .iter()
                .all(|(log, h)| karo_base::kept_file::fnv(landed(common, log).as_bytes()) == *h)
            && self.refs.is_some()
            && self.refs == refs(common)
    }

    // Whether the print cannot be kept at `now`: no refs were read, or a file was written within [`RACY_SECS`] of it.
    #[must_use]
    pub fn racy(&self, now: u64) -> bool {
        let floor = i128::from(now.saturating_sub(RACY_SECS)) * 1_000_000_000;
        self.refs.is_none()
            || self
                .paths
                .iter()
                .any(|(_, s)| s.is_some_and(|s| s.mtime >= floor))
    }
}

// The kept ranking of `file`, where its print still reads the same.
fn read(file: &Path, clone: &Path, common: &Path, now: u64) -> Option<Ranking> {
    let text = std::fs::read_to_string(file).ok()?;
    let (head, body) = text.split_once('\n')?;
    let print: Print = serde_json::from_str(head).ok()?;
    if !print.still(clone, common, now) {
        return None;
    }
    serde_json::from_str(body).ok()
}

// `ranking` kept at `file` with its `print`, in one step (a Stop reading it never meets a torn file); a
// write that fails keeps nothing, and the next Stop ranks afresh.
fn write(file: &Path, print: &Print, ranking: &Ranking) {
    // the two serializations stand in one chain with the writes, so no early return is left that no input reaches
    let text = serde_json::to_string(print)
        .and_then(|head| Ok(format!("{head}\n{}\n", serde_json::to_string(ranking)?)));
    let _ = text.map_err(std::io::Error::from).and_then(|t| {
        file.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| karo_os::file_swap::put(file, t.as_bytes()))
    });
}

// THE POOL-IDLE STOP'S RANKING: [`super::ranked_in`] of `clone` over `logs`, preferring no feature - the one last kept where
// every input still reads as its print does, else ranked afresh and kept with the print taken before it. Under a runner's sweep, the one
// that sweep made ([`super::sweep`]).
#[must_use]
pub fn ranked(clone: &Path, logs: &karo_lane::lane_wake::Reading) -> Ranking {
    super::sweep::ranked(clone, logs, || {
        ranked_by(clone, || {
            let r = super::ranked_in(clone, "", logs);
            super::count::ranked(logs.common(), &r);
            r
        })
    })
}

// [`ranked`], its fresh ranking `rank`'s.
pub fn ranked_by(clone: &Path, rank: impl FnOnce() -> Ranking) -> Ranking {
    ranked_by_as(
        clone,
        WALKING.get() || karo_lane::lane_log::tail::on(),
        rank,
    )
}

// [`ranked_by`], the ranking kept in this thread's memory where `held` (a lane's runner, which keeps its logs so too) and else at
// [`FILE`].
pub fn ranked_by_as(clone: &Path, held: bool, rank: impl FnOnce() -> Ranking) -> Ranking {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = karo_os::iso::now() as u64;
    ranked_at(clone, held, now, rank)
}

// [`ranked_by_as`] at `now`, epoch seconds.
pub fn ranked_at(clone: &Path, held: bool, now: u64, rank: impl FnOnce() -> Ranking) -> Ranking {
    let common = super::super::common_of(clone);
    let file = common.join(FILE);
    if let Some(r) = served(held, &file, (clone, &common), now) {
        return r;
    }
    let mut print = Print::take(clone, &common, now);
    LANDS.take();
    LAPSES.set(None);
    let r = rank();
    print.lapses = LAPSES.take();
    print.lands = LANDS.take();
    MADE.set(MADE.get() + 1);
    if print.racy(now) {
        return r;
    }
    keep(held, &file, print, &r);
    r
}

// The kept ranking whose print still reads the same: this thread's where `held`, else `file`'s. This and [`keep`] stand out of the generic
// function, since the coverage run counts each of its copies by itself.
fn served(held: bool, file: &Path, (clone, common): (&Path, &Path), now: u64) -> Option<Ranking> {
    if !held {
        return read(file, clone, common, now);
    }
    let still = |h: &&Held| h.still(clone, common, now);
    let r = HELD.with_borrow(|h| h.as_ref().filter(still).map(|h| h.ranking.clone()));
    GIVEN.set(r.is_some());
    r
}

// `r` kept with its `print`, in this thread's memory where `held`, else at `file`.
fn keep(held: bool, file: &Path, print: Print, r: &Ranking) {
    if !held {
        return write(file, &print, r);
    }
    HELD.set(Some(Held {
        print,
        ranking: r.clone(),
        made: Instant::now(),
        walked: None,
    }));
    GIVEN.set(true);
}

// THE RUNNER'S WALK KEPT: `walk`'s verdict over the ranking this thread holds, given again while the ranking may be ([`Held::still`]) and
// `ground` reads the same, which says all the walk reads that no print holds (the processes alive, the picks held back). A walk reads each
// feature's tasks at `staging` and asks the handout of hundreds of picks, and most polls find nothing to brief. A walk that read no held
// ranking is not kept.
pub fn verdict(
    clone: &Path,
    ground: &str,
    walk: impl FnOnce() -> Option<Verdict>,
) -> Option<Verdict> {
    let common = super::super::common_of(clone);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = karo_os::iso::now() as u64;
    let kept = HELD.with_borrow(|h| {
        let h = h.as_ref()?;
        let (_, v) = h.walked.as_ref().filter(|(g, _)| g == ground)?;
        h.still(clone, &common, now).then(|| v.clone())
    });
    if let Some(v) = kept {
        return v;
    }
    GIVEN.set(false);
    WALKING.set(true);
    let v = walk();
    WALKING.set(false);
    if GIVEN.get() {
        HELD.with_borrow_mut(|h| {
            if let Some(h) = h {
                h.walked = Some((ground.to_owned(), v.clone()));
            }
        });
    }
    v
}
