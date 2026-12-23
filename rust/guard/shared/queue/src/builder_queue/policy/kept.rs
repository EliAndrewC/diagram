// THE RANKING KEPT ACROSS STOPS: the pool-idle Stop's ranking ([`super::ranked_in`]) is written beside a PRINT of every input it
// reads, and the next Stop whose print reads the same serves it again instead of ranking afresh. A ranking takes seconds on a
// busy machine, a Stop should cost a fraction of one, and between many pairs of Stops nothing the ranking reads has changed.
//
// THE PRINT ([`Print`]) is the inventory of what the ranking reads, taken from a trace of a real Stop's file reads and from the
// reading modules' file names: every entry of the clone's `specs/` to the depth of a feature's `plan/` parts; every directory of
// its `rust/` and each `Cargo.toml` (the crate walk, `held::Crates`); `docs/settings/`, the reviewer notes and the `Makefile`;
// the pool's, the lane's, the holds', the passes' and the starts' files in the git common directory; every ref with its value and
// the tree it is checked out in (each `git` read of the ranking is at a ref or a commit); whether the lane's two runners and
// their supervisors hold their locks; the passes lapsed now ([`crate::sched_pass::lapsed`]); the binary itself; and
// the earliest time a hold the ranking read lapses by the clock ([`lapses_at`]), past which the print is stale. A file is printed
// by its size, its change and modify times and its inode; a directory's times move when an entry is made, removed or renamed in
// it, so a check stats the paths the print holds and walks nothing.
//
// WHAT IS NEVER KEPT: a ranking that read a feature's event log for a landing's day ([`unkept`]: the log grows at every tool
// call, and the wait reads the clock), and a print whose file was written in the last [`RACY_SECS`] (a write in the same tick as
// the print could leave its times unchanged). Its readers and writers: the pool-idle Stop's walk, the lane runner's run-list dry
// check, its notice of a listed task whose brief is refused for its size, and the status line's queued count with no run list
// standing ([`super::queued`]), each ranking preferring no feature.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Ranking;

// The kept ranking under the git common directory: its print's line, then the ranking's.
pub const FILE: &str = "l7r-cache/pool-idle-ranking.json";

// How recently a printed file may have been written for the print to be kept, in seconds: a write in the same timestamp tick as
// the print (the kernel's coarse clock, a few milliseconds) could leave a file's times and size as printed, so a print whose
// newest file is younger than this is used for its own Stop alone. A GUESS, a knob: well past any tick, and short beside the 10
// seconds to minutes between the coordinator's Stops.
// PROCESS: GUESS
pub const RACY_SECS: u64 = 2;

// The common directory's files the ranking reads. A fix's pending row is in none of them: it is read at staging and develop,
// which the print's refs hold.
pub const COMMON: [&str; 14] = [
    "builder-pool.json",
    "builder-pool.log",
    "pool-clone-refused.json",
    "pool-hold.json",
    "pool-priority.json", // a priority set or ended ranks afresh
    "sched-pass.json",
    "set-downs.jsonl",
    "task-starts.jsonl",
    "l7r-lane/lane.jsonl",
    "l7r-lane/repairs.jsonl",
    "l7r-lane/hold.json",
    "l7r-lane/findings.jsonl",
    "logs/refs/remotes/origin/main",
    "worktrees", // a paperwork tree made or dropped (`closing`)
];

// The clone's directories read whole, one level down.
pub const FLAT: [&str; 2] = ["docs/settings", "docs/process/reviewer-notes"];

thread_local! {
    // Whether the ranking under way read what no print holds ([`unkept`]).
    // PROCESS: NONE
    static UNKEPT: Cell<bool> = const { Cell::new(false) };
    // The earliest time a hold the ranking under way read lapses by the clock ([`lapses_at`]).
    // PROCESS: NONE
    static LAPSES: Cell<Option<u64>> = const { Cell::new(None) };
    // How many rankings [`ranked`] made on this thread, not served kept.
    // PROCESS: NONE
    static MADE: Cell<usize> = const { Cell::new(0) };
}

// Said by a reader of what no print holds (a feature's event log, read for a landing's day): the ranking under way is not kept.
pub fn unkept() {
    UNKEPT.set(true);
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
fn stat(p: &Path) -> Option<Stat> {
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
    let out = l7r_base::spawn::output(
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

// GUARD_EDIT_OK: feature 511 T23 - the correctness tier's supervisor added, its runner starting the builders at `staged`
// Whether the lane's runner, the correctness tier's and the supervisor of each hold their locks: a runner its supervisor restarts is
// read as one living (`l7r_lane::lane_wake::dispatcher_lives`).
fn locks(common: &Path) -> [bool; 4] {
    use l7r_lane::lane_wake as w;
    let all = [
        w::RUNNER_LOCK,
        w::CHECK_LOCK,
        w::SUPERVISE_LOCK,
        w::SUPERVISE_CHECK_LOCK,
    ];
    all.map(|name| w::lock_held(common, name))
}

// The passes lapsed at `now`, epoch seconds.
fn lapsed(common: &Path, now: u64) -> Vec<String> {
    crate::sched_pass::lapsed(&crate::sched_pass::read(common), now)
}

// The running binary as printed: a rebuilt guard ranks afresh.
fn exe() -> Option<Stat> {
    std::env::current_exe().ok().as_deref().and_then(stat)
}

// THE PRINT OF A RANKING'S INPUTS (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Print {
    clone: PathBuf,
    exe: Option<Stat>,
    refs: Option<String>,
    locks: [bool; 4],
    lapsed: Vec<String>,
    // When a hold the ranking read lapses by the clock alone ([`lapses_at`]: a task held off as too early), epoch seconds.
    #[serde(default)]
    lapses: Option<u64>,
    paths: Vec<(PathBuf, Option<Stat>)>,
}

impl Print {
    // The print of the clone at `clone`, its git common directory `common`, at `now` (epoch seconds): its paths walked.
    #[must_use]
    pub fn take(clone: &Path, common: &Path, now: u64) -> Self {
        let mut paths = Vec::new();
        // each folder features stand in, the lookup's list, so a feature's files are walked as deep in either layout
        for home in l7r_records::features::spec_dir::folders() {
            walk(&clone.join(home), 3, &|_, _| true, &mut paths);
        }
        walk(&clone.join("rust"), usize::MAX, &crates, &mut paths);
        for d in FLAT {
            walk(&clone.join(d), 1, &|_, _| true, &mut paths);
        }
        paths.push(clone.join("Makefile"));
        paths.extend(COMMON.iter().map(|f| common.join(f)));
        Self {
            clone: clone.to_path_buf(),
            exe: exe(),
            refs: refs(common),
            locks: locks(common),
            lapsed: lapsed(common, now),
            lapses: None,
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

// `ranking` kept at `file` with its `print`, through a scratch file and a rename (a Stop reading it never meets a torn file); a
// write that fails keeps nothing, and the next Stop ranks afresh.
fn write(file: &Path, print: &Print, ranking: &Ranking) {
    // the two serializations stand in one chain with the writes, so no early return is left that no input reaches
    let text = serde_json::to_string(print)
        .and_then(|head| Ok(format!("{head}\n{}\n", serde_json::to_string(ranking)?)));
    let scratch = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = text
        .map_err(std::io::Error::from)
        .and_then(|t| {
            file.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&scratch, t))
        })
        .and_then(|()| std::fs::rename(&scratch, file));
}

// THE POOL-IDLE STOP'S RANKING: [`super::ranked_in`] of `clone` over `logs`, preferring no feature - the one last kept where
// every input still reads as its print does, else ranked afresh and kept with the print taken before it.
#[must_use]
pub fn ranked(clone: &Path, logs: &l7r_lane::lane_wake::Reading) -> Ranking {
    ranked_by(clone, || super::ranked_in(clone, "", logs))
}

// [`ranked`], its fresh ranking `rank`'s.
pub fn ranked_by(clone: &Path, rank: impl FnOnce() -> Ranking) -> Ranking {
    let common = super::super::common_of(clone);
    let file = common.join(FILE);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = l7r_base::iso::now() as u64;
    if let Some(r) = read(&file, clone, &common, now) {
        return r;
    }
    let mut print = Print::take(clone, &common, now);
    UNKEPT.set(false);
    LAPSES.set(None);
    let r = rank();
    print.lapses = LAPSES.take();
    MADE.set(MADE.get() + 1);
    if !UNKEPT.replace(false) && !print.racy(now) {
        write(&file, &print, &r);
    }
    r
}
