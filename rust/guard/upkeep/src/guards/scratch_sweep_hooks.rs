// `scratch-sweep-hooks`: a finished session's scratch is swept. Claude Code keeps each session's scratch and task output under
// `/tmp/claude-<uid>/<project slug>/<session id>/`, agents leave loose files and trees beside them, and nothing else removes any of
// it, which comes to tens of gigabytes. A session's first prompt, and one prompt a day per machine, starts a sweep. It removes a
// session's directory once its transcript and everything inside have been idle three days, and a loose top-level entry once nothing
// inside it has changed in three days - never the prompting session's or a running one's, never one a live process has as its cwd,
// its binary or an open file ([`sweep`]), never through a symlink. The build cache and the rest of `/tmp` go by rules of their own
// ([`disk`], [`sweep`]). Each removal and the total are on the guard log.
//
// - A prompt reads only file times, a few small files and the disk's free space, and every sweep is a detached process (`setsid
//   -f`), so a walk of gigabytes costs no prompt anything.
// - The stamp is written under the lock before the walk, so a sweep that dies is not retried on every prompt. The day's sweep heeds
//   both the lock and the stamp; the one a session's first prompt starts heeds the lock alone.
// - The guard's self-check starts no sweep.
// - `dry` neither takes the lock nor touches the stamp.

use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use karo_hooks::protocol::{Answer, Event, Guard, Reply};
use karo_os::log;
use karo_os::session::Session;

pub(crate) mod disk;
pub(crate) mod sweep;

// The guard.
pub const GUARD: Guard = Guard {
    name: "scratch-sweep-hooks",
    events: &["UserPromptSubmit"],
    matcher: "*",
    decide,
};

// PROCESS: NONE (a unit, the seconds in a day, no process decision)
const DAY: f64 = 86_400.0;

// What the guard and its sweep read; every path and every threshold is a seam, so that the tests sweep a fixture tree.
#[derive(Clone)]
pub(crate) struct Config {
    // `/tmp/claude-<uid>`, the uid this process's own.
    pub root: PathBuf,
    // `~/.claude/projects`, where each session's transcript says when it was last used.
    pub projects: PathBuf,
    // The cargo target cache (`~/.cache/l7r-cargo-target`): one build directory a tree that builds, named for the tree.
    pub cargo: PathBuf,
    // Where the session clones are (`/karo/.clones`): a clone's build directory is never removed whole.
    pub clones: PathBuf,
    // The mirror (`/karo`), whose build directory holds the guard hook's kept binary, never removed whole.
    pub mirror: PathBuf,
    // Claude Code's registry of running sessions (`~/.claude/sessions`), read so a live session's scratch is never swept.
    pub sessions: PathBuf,
    // The stamp and the lock (`~/.claude/scratch-sweep`), outside the root so they are never a loose entry.
    pub state: PathBuf,
    // How long a sweep waits for that lock, in seconds (`locked_by`).
    pub lock_wait: f64,
    // How long a dead unit waits for its profile's cargo lock, in seconds (`sweep::dead::WAIT`).
    pub cargo_wait: f64,
    // Idle longer than this and a session's scratch is finished (3 days, `SCRATCH_SWEEP_DAYS`).
    pub age: Duration,
    // At most one sweep this often (1 day).
    pub period: Duration,
    // The session never swept: the prompting one, else `CLAUDE_CODE_SESSION_ID`.
    pub keep: String,
    // Where the live processes are read (`/proc`).
    pub proc: PathBuf,
    pub exe: PathBuf,
    pub off: bool,
    // The free space the gate, the landing and the closing checks ask of the cache's disk, in bytes (`KARO_DISK_FLOOR_GB`).
    pub floor: u64,
    // Idle longer than this and `make cache-clean` takes a loose file, a shell or, past the budget, a profile (`KARO_CACHE_IDLE_HOURS`).
    pub cache_age: Duration,
    // Unwritten this long before its profile's last build and a crate's incremental directory in a live profile is stale
    // (`KARO_CACHE_STALE_HOURS`, `sweep/prune.rs`).
    pub stale: Duration,
    // Past this many bytes in all, the cache's share takes live trees' idle profiles and then old variants (`KARO_CACHE_BUDGET_GB`).
    pub budget: u64,
    // Where a builder's scratch and a `mktemp -d` land (`/tmp`, `SCRATCH_SWEEP_TMP`), and how long one sits idle before it goes
    // (`SCRATCH_SWEEP_TMP_HOURS`), and a task output (`SCRATCH_SWEEP_OUTPUT_HOURS`).
    pub tmp: PathBuf,
    pub tmp_age: Duration,
    pub outputs_age: Duration,
    // How long a review snapshot sits idle before the sweep takes it, unless it carries the verdict of a unit some tree still owes
    // (`SCRATCH_SWEEP_SNAPSHOT_DAYS`).
    pub snapshot_age: Duration,
    // The gate asked which review units every tree owes: `SCRATCH_SWEEP_GATE`, else the kept one, `good/karo-gate` in the shared tools'
    // directory (`KARO_TOOLS_DIR`, else `~/.cache/l7r-tools`). Never one a tree built: builders' trees make none any more, and one an
    // old build left there answers by the rules of its day.
    // PROCESS: DISK_SWEPT_BY_AGE.snapshots_by_age
    pub gate: PathBuf,
    // This process's uid: only its own `/tmp` entries are judged.
    pub uid: u32,
    // Below this share of the disk free, a prompt starts the cache's eviction (`KARO_DISK_FREE_PCT`), as a fraction.
    pub free_at: f64,
    // The disk's size and free bytes where a test or a suite sets them (`SCRATCH_SWEEP_DF="<size> <free>"`); else `df` is asked.
    pub space: Option<(u64, u64)>,
    // `~/.cache` and the guard log's directory, which `make disk-audit` sizes.
    pub cache_home: PathBuf,
    pub guard_log: PathBuf,
    // The hourly sweep's ages, its bound on time and its pause ([`sweep::hourly`]).
    pub hourly: sweep::hourly::Knobs,
}

impl Config {
    pub(crate) fn from_env(env: &dyn Fn(&str) -> Option<String>, uid: u32) -> Self {
        let set = |k: &str| env(k).filter(|v| !v.is_empty());
        let home = PathBuf::from(set("HOME").unwrap_or_default());
        // A moved HOME is a fixture's: a hook suite's part moves HOME (`tests/hooks/parts.sh`) and sets none of the knobs below, so a
        // prompt through every guard would start a real sweep judging the machine's `/tmp`, session root and clones beside the
        // fixture's empty session registry. A HOME that is not the account's own (`/etc/passwd`) takes those paths under it; an
        // empty HOME, or an account the database holds no row for, keeps the machine's.
        let machine = account_home(uid)
            .is_none_or(|real| home.as_os_str().is_empty() || same_dir(&home, &real));
        let base = |p: &str| {
            if machine {
                PathBuf::from(p)
            } else {
                home.join(p.trim_start_matches('/'))
            }
        };
        let days: f64 = set("SCRATCH_SWEEP_DAYS")
            .and_then(|v| v.parse().ok())
            .filter(|d: &f64| d.is_finite() && *d >= 0.0)
            .unwrap_or(3.0);
        let knob = |k: &str, default: f64| {
            set(k)
                .and_then(|v| v.parse().ok())
                .filter(|n: &f64| n.is_finite() && *n >= 0.0)
                .unwrap_or(default)
        };
        let floor_gb = knob("KARO_DISK_FLOOR_GB", disk::FLOOR_GB);
        let cache_hours = knob("KARO_CACHE_IDLE_HOURS", disk::IDLE_HOURS);
        // the main checkout alone: its own trees in the develop branch layout, `<mirror>/.worktrees`, are asked of the layout
        // resolver where a sweep reads them
        let mirror = set("SCRATCH_SWEEP_MIRROR").map_or_else(|| base("/karo"), PathBuf::from);
        Self {
            root: set("SCRATCH_SWEEP_ROOT")
                .map_or_else(|| base(&format!("/tmp/claude-{uid}")), PathBuf::from),
            projects: set("SCRATCH_SWEEP_PROJECTS")
                .map_or_else(|| home.join(".claude/projects"), PathBuf::from),
            cargo: set("SCRATCH_SWEEP_CARGO")
                .map_or_else(|| home.join(".cache/l7r-cargo-target"), PathBuf::from),
            clones: set("SCRATCH_SWEEP_CLONES").map_or_else(
                || base("/karo").join(karo_text::layout::CLONES),
                PathBuf::from,
            ),
            mirror,
            sessions: set("SCRATCH_SWEEP_SESSIONS")
                .map_or_else(|| home.join(".claude/sessions"), PathBuf::from),
            state: set("SCRATCH_SWEEP_STATE")
                .map_or_else(|| home.join(".claude/scratch-sweep"), PathBuf::from),
            lock_wait: 1.0,
            cargo_wait: sweep::dead::WAIT,
            age: Duration::from_secs_f64(days * DAY),
            period: Duration::from_secs_f64(DAY),
            keep: set("CLAUDE_CODE_SESSION_ID").unwrap_or_default(),
            // a hook suite's stand-in process table, so that a build running elsewhere on the machine holds no fixture's cleanup
            proc: set("SCRATCH_SWEEP_PROC").map_or_else(|| PathBuf::from("/proc"), PathBuf::from),
            exe: std::env::current_exe().unwrap_or_default(),
            off: set("KARO_SELF_CHECK").is_some(),
            // whole bytes of a gigabyte (10^9, df's and the refusal's unit); the float's cast saturates and the knob is finite
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a finite, non-negative knob"
            )]
            floor: (floor_gb * 1e9) as u64,
            cache_age: Duration::from_secs_f64(cache_hours * 3600.0),
            stale: Duration::from_secs_f64(
                knob("KARO_CACHE_STALE_HOURS", disk::STALE_HOURS) * 3600.0,
            ),
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a finite, non-negative knob"
            )]
            budget: (knob("KARO_CACHE_BUDGET_GB", disk::BUDGET_GB) * 1e9) as u64,
            tmp: set("SCRATCH_SWEEP_TMP").map_or_else(|| base("/tmp"), PathBuf::from),
            tmp_age: Duration::from_secs_f64(
                knob("SCRATCH_SWEEP_TMP_HOURS", disk::TMP_HOURS) * 3600.0,
            ),
            outputs_age: Duration::from_secs_f64(
                knob("SCRATCH_SWEEP_OUTPUT_HOURS", disk::TMP_HOURS) * 3600.0,
            ),
            snapshot_age: Duration::from_secs_f64(
                knob("SCRATCH_SWEEP_SNAPSHOT_DAYS", disk::SNAPSHOT_DAYS) * DAY,
            ),
            gate: set("SCRATCH_SWEEP_GATE").map_or_else(
                || {
                    let tools = set("KARO_TOOLS_DIR")
                        .map_or_else(|| home.join(".cache/l7r-tools"), PathBuf::from);
                    karo_os::kept_build::link(&tools).join("karo-gate")
                },
                PathBuf::from,
            ),
            uid,
            free_at: knob("KARO_DISK_FREE_PCT", disk::FREE_PCT) / 100.0,
            space: set("SCRATCH_SWEEP_DF").and_then(|v| {
                let (a, b) = v.split_once(' ')?;
                Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
            }),
            cache_home: home.join(".cache"),
            guard_log: set("GUARD_LOG_DIR")
                .map_or_else(|| home.join(".claude/guard-log"), PathBuf::from),
            hourly: sweep::hourly::Knobs::of(&knob),
        }
    }

    // The cache's disk: its size and free bytes (`space`, else `df`); None where neither says.
    pub(crate) fn disk(&self) -> Option<(u64, u64)> {
        self.space.or_else(|| disk::df(&self.cargo))
    }

    // The same for each folder of the external drive that a linked build directory leads to (`builds_outside`), found by the links and not
    // by the setting, so that a fixture's cache leads to no real drive. The build directories there are swept by the rules of those here,
    // under their own paths, which are the ones `/proc` names, with a budget and marks of their own.
    // PROCESS: DISK_SWEPT_BY_AGE.outside_swept_too
    pub(crate) fn outside(&self) -> Vec<Self> {
        let mut roots: Vec<PathBuf> = std::fs::read_dir(&self.cargo)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let to = std::fs::read_link(e.path()).ok()?;
                let same = to.file_name() == Some(&*e.file_name());
                to.parent().filter(|_| same).map(PathBuf::from)
            })
            .collect();
        roots.sort();
        roots.dedup();
        let at = |cargo| Self {
            cargo,
            state: self.state.join("outside"),
            ..self.clone()
        };
        roots.into_iter().map(at).collect()
    }

    // [`Config::outside`], those whose drive is there.
    pub(crate) fn outside_there(&self) -> Vec<Self> {
        let mut all = self.outside();
        all.retain(|o| karo_lane_facts::builds_outside::there(&o.cargo).is_ok());
        all
    }

    // The configuration from the environment, through `karo_text::env`, so that a test reads its own.
    fn read() -> Self {
        Self::from_env(&karo_text::env::opt, uid())
    }

    fn stamp(&self) -> PathBuf {
        self.state.join("stamp")
    }

    // No sweep within the period: the stamp is missing, or older than a day (or from the future, a clock set back).
    fn due(&self, now: SystemTime) -> bool {
        match std::fs::metadata(self.stamp()).and_then(|m| m.modified()) {
            Ok(t) => !matches!(now.duration_since(t), Ok(d) if d < self.period),
            Err(_) => true,
        }
    }
}

// The home `/etc/passwd` holds for `uid`; None where it holds no row for it.
fn account_home(uid: u32) -> Option<PathBuf> {
    let uid = uid.to_string();
    std::fs::read_to_string("/etc/passwd")
        .ok()?
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|f| f.get(2) == Some(&uid.as_str()))
        .and_then(|f| f.get(5).map(PathBuf::from))
}

// One directory: equal as written (a trailing slash aside), or as resolved.
fn same_dir(a: &std::path::Path, b: &std::path::Path) -> bool {
    a.components().eq(b.components())
        || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

// This process's uid, from its own `/proc` entry - never a hard-coded 1000.
fn uid() -> u32 {
    std::fs::metadata("/proc/self").map_or(u32::MAX, |m| m.uid())
}

fn decide(event: &Event, _: &Session) -> Vec<Answer> {
    judge(event, &Config::read(), SystemTime::now())
}

// Start each sweep that is owed, detached: the scratch sweep, the eviction below the disk's free-space share, and the dead builds'. Say
// the line the last eviction wrote, once.
pub(crate) fn judge(event: &Event, c: &Config, now: SystemTime) -> Vec<Answer> {
    start(event, c, now);
    if c.off {
        return Vec::new();
    }
    let keep = event
        .input
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    disk::trigger(c, keep, now);
    // the dead builds (`sweep/dead.rs`), looked for and swept beside the prompt, at idle priority
    if sweep::dead_due(c, now) {
        let _ = Command::new("setsid")
            .args(["-f", "nice", "-n", "19", "ionice", "-c", "3"])
            .arg(&c.exe)
            .args(["--scratch-sweep", "dead", "--keep", keep])
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    disk::note(c).map(Answer::Notice).into_iter().collect()
}

// Starts the scratch sweep where one is owed, and says whether it did, so that a test asks this and need not wait to see that no
// sweeper appears.
// PROCESS: DISK_SWEPT_BY_AGE.swept_at_prompt
fn start(event: &Event, c: &Config, now: SystemTime) -> bool {
    let keep = event
        .input
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    // A session's first prompt sweeps too, for what a crash left: a session seen for the first time (no `seen/<id>` mark) starts a
    // sweep however recent the day's, as `now`, which heeds the lock and not the period. The sweep takes a mark once it is a month
    // old.
    let seen = c.state.join("seen").join(keep);
    let first = !keep.is_empty() && !seen.exists();
    if c.off || !(first || c.due(now)) {
        return false;
    }
    if first {
        let _ = std::fs::create_dir_all(c.state.join("seen"));
        let _ = File::create(&seen);
    }
    let _ = Command::new("setsid")
        .arg("-f")
        .arg(&c.exe)
        .args([
            "--scratch-sweep",
            if first { "now" } else { "run" },
            "--keep",
            keep,
        ])
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    true
}

// `--scratch-sweep run` (the hook's: once a period), `now` (on demand: the lock, not the period) or `dry` (what either would remove),
// each with `--keep <session id>`; the other modes are the disk's and the build cache's ([`disk`]).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    with(args, &mut Config::read(), SystemTime::now())
}

pub(crate) fn with(args: &[String], c: &mut Config, now: SystemTime) -> Reply {
    let say = |stdout: String, code: i32| Reply {
        stdout,
        stderr: String::new(),
        code,
    };
    if let (Some("--keep"), Some(id)) = (args.get(1).map(String::as_str), args.get(2)) {
        c.keep.clone_from(id);
    }
    match args.first().map(String::as_str) {
        Some("dry") => {
            let mut gone = dead_builds(c, true, "sweep");
            let plan = sweep::plan(c, now, total(&gone));
            gone.extend(plan);
            say(report(&gone, "would remove"), 0)
        }
        Some(mode @ ("run" | "now")) => match locked(c, now, mode == "run") {
            Some(text) => say(text, 0),
            None => say(
                "scratch-sweep: another sweep holds the lock, or one ran within the day\n"
                    .to_owned(),
                0,
            ),
        },
        // the disk and the build cache (`disk.rs`)
        Some("floor") => {
            // below it, what no build can use goes first, and the disk is read again
            // PROCESS: GATE_ASKS_FREE_DISK.dead_builds_first
            let short = disk::free(&c.cargo).is_some_and(|f| f < c.floor);
            if short {
                let _ = locked_by(c, || dead_builds(c, false, "floor"));
            }
            disk::floor(c, disk::free(&c.cargo), now)
        }
        // the dead builds alone, which a prompt starts, and what they hold
        Some(mode @ ("dead" | "dead-dry")) => {
            let dry = mode == "dead-dry";
            let run = || dead_builds(c, dry, "dead-builds");
            // the sweep's lock is taken only where a tree moved, so a look that finds none holds up no other sweep
            let items = if dry {
                Some(run())
            } else if sweep::dead_moved(c) || c.outside_there().iter().any(sweep::dead_moved) {
                locked_by(c, run)
            } else {
                Some(Vec::new())
            };
            match items {
                Some(items) => say(report(&items, if dry { "would remove" } else { "removed" }), 0),
                None => say("dead: another sweep holds the lock\n".to_owned(), 1),
            }
        }
        Some(mode @ ("cache" | "cache-dry")) => disk::cache(c, now, mode == "cache-dry"),
        // the sweep a busy machine can run, started each hour by the lane's runners: only listed but for the word `act`
        Some("hourly") => {
            sweep::hourly::run(c, now, args.get(1).is_some_and(|a| a == "act"))
        }
        // what later builds replaced in a target of the shared tools, run by their refresh
        Some("replaced") => say(
            args.get(1)
                .map(|target| sweep::replaced::run(c, target.as_ref(), now))
                .unwrap_or_default(),
            0,
        ),
        // the low-disk trigger's eviction and the audit
        Some(mode @ ("evict" | "evict-dry")) => disk::evict(c, now, mode == "evict-dry"),
        Some("audit") => disk::audit(c, now),
        Some("landed") => disk::landed(c, &args[1..], now),
        Some("trees") => say(
            disk::trees(c, now)
                .into_iter()
                .map(|t| t + "\n")
                .collect(),
            0,
        ),
        _ => Reply {
            stdout: String::new(),
            stderr: "usage: karo-guard --scratch-sweep run | now | dry | floor | cache | cache-dry | evict | evict-dry | hourly [act] | replaced <target> | dead | dead-dry | audit | trees | landed <feature> <task-starts.jsonl> <task>... [--keep <session id>]\n"
                .to_owned(),
            code: 2,
        },
    }
}

// The dead builds (`sweep/dead.rs`) removed, each profile's on the guard log as `by`; only listed where `dry`.
fn dead_builds(c: &Config, dry: bool, by: &str) -> Vec<sweep::Item> {
    // a prompt's own start reads only the trees that moved; the others, asked for space, read all
    let moved = by == "dead-builds" && !dry;
    let mut items = sweep::dead_builds(c, dry, moved);
    for o in c.outside_there() {
        items.extend(sweep::dead_builds(&o, dry, moved));
    }
    for item in items.iter().filter(|_| !dry) {
        record(
            &json!({ "session_id": c.keep }),
            "removed",
            &item.path.to_string_lossy(),
            json!({ "bytes": item.bytes, "why": item.why, "by": by }),
        );
    }
    items
}

// `work` under the sweep's lock, waited for `lock_wait` at most (a second); None where another sweep holds it or the state directory
// cannot be made. It waits at all because a process that another thread forks inherits the lock until its exec, so a lock already let go
// can look held for an instant.
fn locked_by<T>(c: &Config, work: impl FnOnce() -> T) -> Option<T> {
    locked_within(c, c.lock_wait, work)
}

// [`locked_by`] with the lock waited for `wait` seconds at most.
fn locked_within<T>(c: &Config, wait: f64, work: impl FnOnce() -> T) -> Option<T> {
    let _lock = karo_os::tool::flock_within(&c.state.join("lock"), wait).ok()??;
    Some(work())
}

// The sweep under the lock ([`locked_by`]). None where another holds it, or `periodic` and a sweep ran within the period.
// PROCESS: DISK_SWEPT_BY_AGE.swept_at_prompt
fn locked(c: &Config, now: SystemTime, periodic: bool) -> Option<String> {
    locked_by(c, || swept(c, now, periodic)).flatten()
}

// `locked`'s work: the stamp written first, so that a sweep that dies is not retried on every prompt, then the sweep, each removal and
// the total logged. None where `periodic` and a sweep ran within the period.
fn swept(c: &Config, now: SystemTime, periodic: bool) -> Option<String> {
    if periodic && !c.due(now) {
        return None;
    }
    File::create(c.stamp()).ok()?.set_modified(now).ok()?;
    let input = json!({ "session_id": c.keep });
    // the clean scratch worktrees first, so their /tmp entries and build directories go in this same plan
    for tree in sweep::clean_trees(c, now) {
        record(
            &input,
            "removed",
            &tree.to_string_lossy(),
            json!({ "why": "a clean scratch worktree, idle, its HEAD on a ref" }),
        );
    }
    let mut gone = dead_builds(c, false, "sweep");
    let plan = sweep::plan(c, now, 0);
    let removed: Vec<sweep::Item> = plan
        .into_iter()
        .filter(|i| sweep::take(c, i, now))
        .collect();
    for item in &removed {
        record(
            &input,
            "removed",
            &item.path.to_string_lossy(),
            json!({ "bytes": item.bytes, "why": item.why }),
        );
    }
    gone.extend(removed);
    let total = total(&gone);
    record(
        &input,
        "swept",
        &format!("{} removed, {} freed", gone.len(), size(total)),
        json!({ "count": gone.len(), "bytes": total }),
    );
    Some(report(&gone, "removed"))
}

// What the items hold on disk.
fn total(items: &[sweep::Item]) -> u64 {
    items.iter().map(|i| i.bytes).sum()
}

fn record(input: &Value, event: &str, detail: &str, context: Value) {
    let _ = log::write(&log::Entry {
        guard: "scratch-sweep",
        event,
        detail,
        rule: "scratch-sweep",
        context: Some(context),
        input,
        session_name: "",
    });
}

// One line an entry, then the count and the total.
fn report(items: &[sweep::Item], verb: &str) -> String {
    let mut lines: Vec<String> = items
        .iter()
        .map(|i| format!("{verb} {} ({}, {})", i.path.display(), size(i.bytes), i.why))
        .collect();
    let total = total(items);
    lines.push(format!(
        "scratch-sweep: {} entries, {} - {verb}",
        items.len(),
        size(total)
    ));
    lines.join("\n") + "\n"
}

// Bytes as megabytes, to one place.
fn size(bytes: u64) -> String {
    let tenths = bytes / 100_000;
    format!("{}.{} MB", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
