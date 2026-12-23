// `l7r-gate measure sampler` (feature 451 T274): THE MEMORY AND LOAD SAMPLER. The number of builders at once is certified against
// the container's memory limit (10 GiB, no swap) from samples, and on 2026-11-26 those samples were a shell loop the coordinating
// session started by hand - so the three- and four-at-once comment batches ran unsampled (`docs/process/process-decisions.md`, "Two code
// builders at once"). Tooling, not remembering: `make builder-tree` starts the sampler with every handout.
//
// - `start` (`make sampler-start`): one sampler a clone. `<git common dir>/l7r-sampler.pid` holds the sampler's pid and its start
//   time (the 22nd field of its `/proc/<pid>/stat`); a start that finds that process alive says one is running, and one that finds
//   it gone (or a zombie) replaces it. The sampler is `l7r-gate measure sampler run`, started through `setsid` with its standard
//   streams `/dev/null` and none of the caller's descriptors (a caller reading the start through a pipe would otherwise wait
//   twelve hours, and a build slot's `flock` descriptor would be held as long).
// - `run`: the sampler itself. It writes its own pid and start time to the pid file, then every `L7R_SAMPLE_S` seconds (10) one
//   JSON line to `<git common dir>/l7r-events/samples/mem-samples.jsonl`, read straight from the cgroup's files and `/proc` - no
//   `make`, no program started a sample. It ends when the pid file no longer names it (a stop, a second sampler, the clone
//   deleted), after `L7R_SAMPLE_MAX_H` hours (12), and when the file passes [`MAX_BYTES`]; each end is a line of `sampler.log`
//   beside the samples. Where a build replaces its binary it `exec`s the new one (`run --common <dir> --first <its first
//   start>`, the same pid, its hours counted from the first start), so a sample reads with the built code within one interval
//   (461 T61); a re-run that fails samples on and asks again at the next sample. The path watched is the shared tools' `good`
//   link's where the program is a versioned build under it ([`stable`], 470 T32), and a start that finds the running sampler's
//   program deleted stops it and starts a new one.
// - `stop` (`make sampler-stop`): the pid file removed and the sampler sent `TERM`.
// - `status` (`make sampler`): running or not, the file's lines and size, the last line of `sampler.log`.
// - `report` (`make sampler-report`): [`report`].
//
// WHY A FOLDER OF ITS OWN under `l7r-events/`: every reader of that directory takes a `.jsonl` there for a feature's event log -
// the hook's launch lookup scans the most recently written first (`event_log_hooks.rs`, `launch_line`), `make task-time` and the
// step-back bundle read every one, and `make open-features` calls a clone active by the newest file's time - so a file written
// every ten seconds beside them would be scanned by every hook and keep an idle clone "active". None of them descends.
//
// THE OTHER CONTAINERS (461 T230, `others.rs`): each sample also holds the host's pressure beside this container's own (`host`,
// `own`) and every other container's load read through `host-diag` (`others`, or `others_unknown` with why) - the one program a
// sample starts, killed past its timeout. THE COUNT'S OWN STEP (461 T231, `adjust.rs`): after each sample the builder count is
// stepped down one while another container is busy, or while the build slots' waits a tree-hour stay over their line
// (461 T244), and back up once neither has been; a sampler's end removes its stepped count.
//
// THE SIZE BOUND, [`MAX_BYTES`], is 16 MiB: a line was about 280 bytes with four trees held (11,097 bytes for 40 samples,
// measured 2026-11-26) and is about 1,000 with the host's pressure and four other containers (461 T230), so a twelve-hour run at
// ten seconds is 4,320 lines, about 4.3 MB, and 16 MiB holds about 46 sampled hours. A start
// that finds the file past the bound moves it to `mem-samples.1.jsonl` and begins a new one, so sampling never ends for good at
// the bound. A WEEK KEPT (477 T630): that move once dropped the file before it, and with lines of about 2.2 KB (30.4 MB over
// 37.8 h, 2026-12-15/16) the two files held 37.8 h where 477 T621 asked a week's compile peaks. Now each rotated file moves one
// number on (`.1` to `.2` ...) and is dropped only once last written more than [`KEEP_S`] (a week) before the start: a week at
// that rate is about 135 MB on disk. The report and `make tier-counts` read every file ([`files`]); `make holder-peaks` and
// `make cover-builds` read every `mem-samples*` already.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// a process's start time, which the stepped count's reader shares (461 T231)
use l7r_base::builder_pool;
use l7r_lane::builder_auto::{self, began};
use serde_json::{json, Value};

use super::usage_log::after;
use crate::Reply;

pub mod adjust;
pub mod others;
pub mod pss;
pub mod report;

// The pid file, in the git common directory: `<pid> <start time>`.
pub const PID: &str = builder_auto::SAMPLER_PID;
// The samples' folder, under the git common directory.
pub const DIR: &str = "l7r-events/samples";
// The samples being written.
pub const FILE: &str = "mem-samples.jsonl";
// The file before it, moved there when a start found it past the bound; the ones before that `mem-samples.2.jsonl` and on.
pub const KEPT: &str = "mem-samples.1.jsonl";
// The seconds a rotated file is kept after it was last written (477 T630): a week, the window 477 T621 asked of the compile peaks.
// PROCESS: NONE (a task's measurement window, no process decision)
pub const KEEP_S: u64 = 7 * 86_400;
// Each start and end of a sampler, a line.
const LOG: &str = "sampler.log";
// The seconds between samples unless `L7R_SAMPLE_S` says otherwise: the hand loop's interval of 2026-11-26, kept so the kept logs
// and the sampler's compare sample for sample.
pub const EVERY_S: u64 = 10;
// The hours a sampler runs unless `L7R_SAMPLE_MAX_H` says otherwise. GUESS: longer than any batch of builders run so far (the
// longest, 2026-11-25/26, about ten hours), so a sampler nobody stops still ends.
pub const MAX_H: u64 = 12;
// The size past which a sampler ends and the next start begins a new file (the module's note has the arithmetic).
pub const MAX_BYTES: u64 = 16 << 20;
// THE MARGIN, the anonymous memory a sample is counted over in the report, is the sample's own limit less 3 GiB
// (`l7r_base::mem_limit::margin`, 489 T76; a fixed 7.0 GiB before, which a limit lowered to 8 left 1 GiB under it), unless
// `L7R_MEM_MARGIN_GIB` sets one.

const USAGE: &str = "usage: l7r-gate measure sampler start | stop | status | run --common <git common dir> | report [--since <ISO UTC>] [--until <ISO UTC>] [--log <file>]...\n";

// What a sampler reads of the world outside its clone.
pub struct Env {
    // The clone's git common directory.
    pub common: PathBuf,
    // The cgroup's files (`/sys/fs/cgroup`).
    pub cgroup: PathBuf,
    // `/proc`.
    pub proc: PathBuf,
    // The seconds between samples.
    pub every_s: u64,
    // The seconds a sampler runs.
    pub max_s: u64,
    // The size past which it ends.
    pub max_bytes: u64,
    // The machine's cores.
    pub cores: usize,
    // The margin a sample is counted over, GiB, where the knob sets one; none: the sample's limit less the headroom.
    pub margin_gib: Option<f64>,
    // The build slots' directory, where the live memory limit is written each sample (`l7r_base::mem_limit`).
    pub slots: PathBuf,
    // The detached sampler's program and arguments.
    pub worker: Vec<String>,
    // The tenths of a second a start waits for its sampler to name itself.
    pub wait_tenths: u32,
    // The program this sampler runs, where it re-runs itself once rebuilt (none: never).
    pub exe: Option<PathBuf>,
    // When the first sampler of this run began, where this one is its re-run (`--first`).
    pub first: Option<u64>,
    // Replaces this process by the program and arguments given; what it returns is why it could not.
    pub exec: fn(&[String]) -> std::io::Error,
    // The `host-diag` client and its words before the host's command (`others.rs`); empty: none, every reading unknown.
    pub host_diag: Vec<String>,
    // The milliseconds a `host-diag` call may take.
    pub host_timeout_ms: u64,
    // The builders' ceiling where a test names it; none: the tiers' setting, read each sample.
    pub ceiling: Option<usize>,
    // Where the weekly usage is read, for the usage log's line when it moves (494 T86).
    pub usage: super::usage_log::Homes,
}

impl Env {
    fn live(common: &Path) -> Self {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let exe = std::env::current_exe().unwrap_or_default();
        Self {
            common: common.to_path_buf(),
            cgroup: PathBuf::from("/sys/fs/cgroup"),
            proc: PathBuf::from("/proc"),
            every_s: var("L7R_SAMPLE_S").parse().unwrap_or(EVERY_S).max(1),
            max_s: var("L7R_SAMPLE_MAX_H").parse().unwrap_or(MAX_H) * 3600,
            max_bytes: MAX_BYTES,
            cores: std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
            margin_gib: var("L7R_MEM_MARGIN_GIB").parse().ok(),
            slots: slots_dir(&var("L7R_BUILD_SLOT_DIR"), &var("HOME")),
            worker: [
                "setsid",
                &exe.to_string_lossy(),
                "measure",
                "sampler",
                "run",
                "--common",
                &common.to_string_lossy(),
            ]
            .map(str::to_owned)
            .to_vec(),
            wait_tenths: 30,
            exe: Some(exe),
            first: None,
            exec: exec_live,
            host_diag: host_diag(std::env::var("L7R_HOST_DIAG").ok().as_deref()),
            host_timeout_ms: var("L7R_HOST_DIAG_MS")
                .parse()
                .unwrap_or(others::TIMEOUT_MS),
            ceiling: None,
            usage: super::usage_log::Homes::of(&var),
        }
    }

    // The builders' ceiling (461 T231): the count the tiers record (`make builders-set`) in the switch record's home - the
    // coordinator's tree (463 T055, the layout resolver's answer).
    fn ceiling(&self) -> usize {
        self.ceiling.unwrap_or_else(|| {
            let home = l7r_base::layout::Layout::from_common(&self.common).switch_home();
            l7r_queue::builder_queue::recorded(Some(&home), l7r_queue::builder_queue::BUILDERS)
        })
    }

    fn samples(&self) -> PathBuf {
        self.common.join(DIR).join(FILE)
    }
}

// The build slots' directory as the slots' readers have it (the rustc crate's `slot.rs`): `given` where set, else the home's cache.
fn slots_dir(given: &str, home: &str) -> PathBuf {
    if given.trim().is_empty() {
        Path::new(home).join(".cache/l7r-build-slots")
    } else {
        PathBuf::from(given)
    }
}

// The `host-diag` client: `L7R_HOST_DIAG` where set (empty there: none, `0` too), else [`others::HOST_DIAG`] where it is a file.
fn host_diag(given: Option<&str>) -> Vec<String> {
    let path = given.unwrap_or(others::HOST_DIAG);
    if path.is_empty() || path == "0" || !Path::new(path).is_file() {
        return Vec::new();
    }
    vec![path.to_owned()]
}

// This process replaced by `argv`'s program, `exec(3)`: it returns only where that failed.
fn exec_live(argv: &[String]) -> std::io::Error {
    use std::os::unix::process::CommandExt as _;
    let Some((program, words)) = argv.split_first() else {
        return std::io::Error::other("no program");
    };
    Command::new(program).args(words).exec()
}

fn reply(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

// The number after `key` on the line of `text` that opens with it (`anon 123` of `memory.stat`, `oom_kill 0` of `memory.events`).
fn keyed(text: &str, key: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(' ')?.trim().parse().ok())
}

// A pressure file's `total=` on its `some` or `full` line, microseconds stalled since the cgroup began.
fn stalled(text: &str, kind: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with(kind))?;
    line.split_whitespace()
        .find_map(|w| w.strip_prefix("total=")?.parse().ok())
}

// The processes whose command name is `rustc`.
fn rustc(proc: &Path) -> usize {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .filter(|e| read(&e.path().join("comm")).trim() == "rustc")
        .count()
}

// The command names of the builds' own processes: the compiler, cargo, and the linkers it runs.
const BUILDS: [&str; 9] = [
    "rustc", "cargo", "cc", "c++", "ld", "ld.lld", "rust-lld", "collect2", "mold",
];

// The longest command line a sample keeps, in bytes (461 T209): enough for a program and its first arguments - a GUESS knob, so a
// sample line stays a line (a compiler's command line, which the builds' rule leaves out anyway, runs to tens of kilobytes).
pub const ARGS_CAP: usize = 240;

// The largest process outside the builds: its pid, command name, command line and resident bytes.
#[derive(Debug, PartialEq, Eq)]
struct Top {
    pid: u32,
    comm: String,
    args: String,
    rss: u64,
}

// A process's command line, its NUL-separated words joined by spaces and cut at [`ARGS_CAP`] on a character's boundary, ` ...`
// marking the cut; empty where it gives none (a kernel thread, a zombie).
fn args_of(dir: &Path) -> String {
    let raw = std::fs::read(dir.join("cmdline")).unwrap_or_default();
    let text = String::from_utf8_lossy(&raw).replace('\0', " ");
    let text = text.trim_end();
    if text.len() <= ARGS_CAP {
        return text.to_owned();
    }
    let cut = (0..=ARGS_CAP)
        .rev()
        .find(|&i| text.is_char_boundary(i))
        .unwrap_or(0);
    format!("{} ...", text[..cut].trim_end())
}

// THE LARGEST PROCESS OUTSIDE THE BUILDS (461 T163): its pid, command name, command line and resident bytes (`VmRSS` of its
// `status`), a process of the builds' own ([`BUILDS`]) or one whose program is under a `target/` directory (a test binary, a build
// script) left out - so a resident that is no build's shows in the samples (on 2026-11-28 the session's rust-analyzer grew from 1.4
// to 3.2 GiB over six hours and no sample said so: `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/`). The pid and
// command line since 461 T209: an `l7r-gate` of 1.23 GiB was the largest 2026-11-29 16:01-16:11Z and no record said which one, nor whether
// it grew. None where no process gives a size.
fn largest(proc: &Path) -> Option<Top> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid: u32 = e.file_name().to_string_lossy().parse().ok()?;
            let dir = e.path();
            let comm = read(&dir.join("comm")).trim().to_owned();
            let built = std::fs::read_link(dir.join("exe"))
                .is_ok_and(|exe| exe.components().any(|c| c.as_os_str() == "target"));
            if comm.is_empty() || built || BUILDS.contains(&comm.as_str()) {
                return None;
            }
            let status = read(&dir.join("status"));
            let kb: u64 = status
                .lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))?
                .split_whitespace()
                .next()?
                .parse()
                .ok()?;
            Some(Top {
                pid,
                args: args_of(&dir),
                comm,
                rss: kb * 1024,
            })
        })
        .max_by(|a, b| a.rss.cmp(&b.rss).then_with(|| b.comm.cmp(&a.comm)))
}

// What the pid file names: a pid and its start time.
fn named(env: &Env) -> Option<(u32, u64)> {
    let text = read(&env.common.join(PID));
    let (pid, start) = text.trim().split_once(' ')?;
    Some((pid.parse().ok()?, start.parse().ok()?))
}

// The sampler the pid file names, where that process is alive.
fn running(env: &Env) -> Option<u32> {
    let (pid, start) = named(env)?;
    (began(&env.proc, pid) == Some(start)).then_some(pid)
}

#[expect(clippy::many_single_char_names, reason = "the fields of a date")]
fn utc(secs: u64) -> String {
    let (y, m, d, h, mi, s) = l7r_base::log::civil(secs);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// ONE SAMPLE at `secs`: anonymous memory (`anon`, the in-use figure here: shmem and unreclaimable slab are zero, the rest of
// `cur` is page cache, which is given back), `memory.current`, `memory.peak` and `memory.max` in bytes, the memory and CPU
// stall totals in microseconds, the one-minute load and the cores, the OOM kills, the `rustc` processes, who holds each
// held pool tree, the largest process outside the builds (`top`, `top_rss`, `top_pid`, `top_args`: [`largest`]), and the process
// slots - `pids` (`pids.current`, `pids.max`) and `pid_top`, the command names holding the most threads (463 T108) - and each held
// tree's memory (`tree_pss`, [`pss`], 501 T12). A figure its file does not give is left out (`max` where the limit is `max`, `cpu_some_us` where
// `/proc/pressure/cpu` is not there).
#[must_use]
pub fn sample(env: &Env, secs: u64) -> Value {
    let cg = |name: &str| read(&env.cgroup.join(name));
    let pressure = cg("memory.pressure");
    let pool = builder_pool::read(&env.common);
    let busy: Vec<&builder_pool::Tree> = pool.iter().filter(|t| !t.free()).collect();
    let held: Vec<String> = busy
        .iter()
        // 497 T07: a light builder compiles nothing, so it is no builder of the count this steps
        .filter(|t| !t.light())
        .map(|t| t.holder())
        .collect();
    let load1: Option<f64> = read(&env.proc.join("loadavg"))
        .split_whitespace()
        .next()
        .and_then(|w| w.parse().ok());
    let mut row = json!({
        "utc": utc(secs),
        "anon": keyed(&cg("memory.stat"), "anon"),
        "cur": cg("memory.current").trim().parse::<u64>().ok(),
        "peak": cg("memory.peak").trim().parse::<u64>().ok(),
        "max": cg("memory.max").trim().parse::<u64>().ok(),
        "mem_some_us": stalled(&pressure, "some"),
        "mem_full_us": stalled(&pressure, "full"),
        "cpu_some_us": stalled(&read(&env.proc.join("pressure/cpu")), "some"),
        "load1": load1,
        "cores": env.cores,
        "oom_kill": keyed(&cg("memory.events"), "oom_kill"),
        "rustc": rustc(&env.proc),
        "held": held,
    });
    if let (Some(top), Some(fields)) = (largest(&env.proc), row.as_object_mut()) {
        fields.insert("top".to_owned(), Value::from(top.comm));
        fields.insert("top_rss".to_owned(), Value::from(top.rss));
        fields.insert("top_pid".to_owned(), Value::from(top.pid));
        if !top.args.is_empty() {
            fields.insert("top_args".to_owned(), Value::from(top.args));
        }
    }
    // the process slots and the names holding them (463 T108): at 2026-12-01 17:24Z the container reached its pids.max of 2048
    // and nothing said what filled it
    if let (Some(slots), Some(fields)) = (l7r_base::pids::read(&env.cgroup), row.as_object_mut()) {
        let mut pids = serde_json::Map::new();
        pids.insert("current".to_owned(), Value::from(slots.current));
        if let Some(max) = slots.max {
            pids.insert("max".to_owned(), Value::from(max));
        }
        fields.insert("pids".to_owned(), Value::Object(pids));
    }
    // each held tree's own memory, a light one's too (501 T12, `pss.rs`)
    let trees = pss::of(&env.proc, &busy);
    if let (false, Some(fields)) = (trees.is_empty(), row.as_object_mut()) {
        fields.insert("tree_pss".to_owned(), json!(trees));
    }
    let names = l7r_base::pids::top(&env.proc, l7r_base::pids::TOP);
    if let (false, Some(fields)) = (names.is_empty(), row.as_object_mut()) {
        let names: Vec<Value> = names
            .into_iter()
            .map(|n| json!({"comm": n.comm, "procs": n.procs, "threads": n.threads}))
            .collect();
        fields.insert("pid_top".to_owned(), Value::from(names));
    }
    let (host, own) = others::psi(&env.proc, &env.cgroup);
    // the row's fields (`json!` with braces builds an object), taken without a branch no row reaches
    let mut fields = row.as_object_mut().map(std::mem::take).unwrap_or_default();
    fields.retain(|_, v| !v.is_null());
    for (key, place) in [("host", host), ("own", own)] {
        if place.as_object().is_some_and(|o| !o.is_empty()) {
            fields.insert(key.to_owned(), place);
        }
    }
    Value::Object(fields)
}

// THE HANDOUT'S MEMORY READING put on `row` as `mem_use` (470 T25): the shared slice's anon + kernel where the row's `shared`
// holds it, else this container's own under `cgroup` - `l7r_base::memuse`'s reading as `make builder-tree` takes it from this
// row - with its `from`, the refusal's `line` and the `reserve` under it (470 T38: the lane gate's and the tier's peaks less what
// their sessions hold, `l7r_base::memuse::reserve`); nothing where neither reads.
pub fn mem_use(row: &mut Value, cgroup: &Path, reserve: u64) {
    let reading = l7r_base::memuse::of_row(row).or_else(|| l7r_base::memuse::own(cgroup));
    if let (Some(u), Some(fields)) = (reading, row.as_object_mut()) {
        fields.insert("mem_use".to_owned(), u.json(reserve));
    }
}

// The other containers' reading through `host-diag` (`others.rs`), or why there is none.
fn host_reading(env: &Env) -> Result<String, String> {
    if env.host_diag.is_empty() {
        return Err(format!(
            "no client ({} is not there, or L7R_HOST_DIAG names none)",
            others::HOST_DIAG
        ));
    }
    let mut argv = env.host_diag.clone();
    argv.push(others::SCRIPT.to_owned());
    others::call(&argv, std::time::Duration::from_millis(env.host_timeout_ms))
}

// `line` at the end of `path`; a line that cannot be written is lost, never an error of the sampler's - and its folder is not
// made here: a sampler whose clone was deleted under it ends without making the clone's directories again.
fn append(path: &Path, line: &str) {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path);
    if let Ok(mut f) = file {
        let _ = writeln!(f, "{line}");
    }
}

// The samples files under `dir`, oldest first: the rotated `mem-samples.<n>.jsonl` from the highest `n` down, then [`FILE`].
#[must_use]
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = rotated(dir).into_iter().rev().map(|(_, p)| p).collect();
    out.push(dir.join(FILE));
    out
}

// The rotated files under `dir` with their numbers, lowest first ([`KEPT`] the `1`).
fn rotated(dir: &Path) -> Vec<(u32, PathBuf)> {
    let mut out: Vec<(u32, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let n = name
                .to_str()?
                .strip_prefix("mem-samples.")?
                .strip_suffix(".jsonl")?
                .parse()
                .ok()?;
            Some((n, e.path()))
        })
        .collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

// [`FILE`] under `dir` moved to [`KEPT`], each rotated file before it one number on (the highest first, so none is written over),
// and those last written more than [`KEEP_S`] before `now` removed: how many were removed.
fn rotate(dir: &Path, now: std::time::SystemTime) -> usize {
    let mut dropped = 0;
    for (n, path) in rotated(dir).into_iter().rev() {
        let age = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .map_or(0, |d| d.as_secs());
        if age > KEEP_S {
            let _ = std::fs::remove_file(&path);
            dropped += 1;
        } else {
            let _ = std::fs::rename(&path, dir.join(format!("mem-samples.{}.jsonl", n + 1)));
        }
    }
    let _ = std::fs::rename(dir.join(FILE), dir.join(KEPT));
    dropped
}

fn size(path: &Path) -> u64 {
    path.metadata().map_or(0, |m| m.len())
}

// The program at this sampler's path where it is no longer the one this process runs - a build replaced it (461 T61: pid
// 3387947 ran the code it started with for its twelve hours, listing the lane's tree in 215 samples after 461 T13 left it out).
// Two `stat`s, the cheap stand-in for a content id: `<proc>/self/exe` follows the kernel's link to the file this process runs,
// even once unlinked, and its device and inode are the path's until a build puts a new file there. A path not there (a build
// mid-link) is no rebuild. The path is [`stable`]'s, the `good` link's where the program is a versioned tools' build.
fn rebuilt(env: &Env) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt as _;
    // the tools' `good` link where the program is a versioned build under it (470 T32, [`stable`])
    let exe = stable(env.exe.as_deref()?);
    let id = |p: &Path| p.metadata().ok().map(|m| (m.dev(), m.ino()));
    let (running, there) = (id(&env.proc.join("self/exe"))?, id(&exe)?);
    (running != there).then_some(exe)
}

// THE PATH A SAMPLER WATCHES for its next build (470 T32): the shared tools' `good` link's where `exe` sits in a versioned build
// beside it (`<tools>/good.<commit>/l7r-gate`, the `good` link naming the newest), else `exe` itself. `current_exe` resolves the
// link, and a versioned file is never written again - so pid 19106, started 2026-12-02T02:02:57Z from `good.93f514a8c3`, watched a
// path no build moved and ran without 470 T25's `mem_use` for four hours.
pub(super) fn stable(exe: &Path) -> PathBuf {
    let linked = || {
        let dir = exe.parent()?;
        dir.file_name()?.to_str()?.strip_prefix("good.")?;
        let path = dir.parent()?.join("good").join(exe.file_name()?);
        path.exists().then_some(path)
    };
    linked().unwrap_or_else(|| exe.to_path_buf())
}

// The re-run's words: the sampler's own `run`, its first start carried so its hours count from there.
fn rerun(env: &Env, exe: &Path, first: u64) -> Vec<String> {
    let common = env.common.to_string_lossy();
    [
        &*exe.to_string_lossy(),
        "measure",
        "sampler",
        "run",
        "--common",
        &common,
        "--first",
        &first.to_string(),
    ]
    .map(str::to_owned)
    .to_vec()
}

// THE SAMPLER'S LOOP, as process `me` (its pid and start time): the pid file written, then a sample and a nap until the pid file
// names another, the hours pass or the file passes its bound - and, its binary rebuilt, the new one `exec`ed in its place, the
// same pid and start time, so the pid file still names it (461 T61). Why it ended, which `sampler.log` keeps too.
pub fn work(
    env: &Env,
    me: (u32, u64),
    clock: &mut dyn FnMut() -> u64,
    nap: &mut dyn FnMut(u64),
) -> &'static str {
    let pid = env.common.join(PID);
    let dir = env.common.join(DIR);
    let mine = format!("{} {}\n", me.0, me.1);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&pid, &mine);
    let at0 = clock();
    let first = env.first.unwrap_or(at0);
    let (said, from) = match env.first {
        None => ("started", String::new()),
        Some(f) => (
            "runs its rebuilt binary",
            format!(" (its hours from {})", utc(f)),
        ),
    };
    append(
        &dir.join(LOG),
        &format!(
            "{} pid {} {said}, a sample every {} s{from}",
            utc(at0),
            me.0,
            env.every_s
        ),
    );
    let mut swept = 0;
    let mut last = others::Last::new();
    let mut adjuster = adjust::Adjuster::seeded(&env.samples(), at0, env.every_s);
    let why = loop {
        let at = clock();
        if read(&pid) != mine {
            break "the pid file no longer names it (stopped, or another sampler took its place)";
        }
        // the size bound before the hours: a file past it is said whatever the clock, so a slow sample (a loaded host) never hides it
        // (499 T93)
        if size(&env.samples()) >= env.max_bytes {
            break "the samples file is past its size bound - the next start begins a new one";
        }
        if at.saturating_sub(first) >= env.max_s {
            break "its hours are up (L7R_SAMPLE_MAX_H)";
        }
        if let Some(exe) = rebuilt(env) {
            // returns only where the re-run failed (a build mid-write): sample on in this code, and ask again at the next sample
            let _ = (env.exec)(&rerun(env, &exe, first));
        }
        let mut row = sample(env, at);
        let got = host_reading(env);
        let own_mem = read(&env.cgroup.join("memory.current")).trim().parse().ok();
        others::add(&mut row, got, own_mem, at, &mut last);
        mem_use(
            &mut row,
            &env.cgroup,
            l7r_base::memuse::reserve(&env.proc, &env.common),
        );
        // the step asked first: it puts the sample's build-slot reading on the row (461 T244)
        let said = adjuster.after(&env.common, &mut row, at, env.ceiling(), env.every_s);
        // the limit as the adjuster reads it, for the build slots (489 T76)
        if let Some(limit) = adjuster.limit.now() {
            l7r_base::mem_limit::write(&env.slots, l7r_base::mem_limit::FILE, limit);
        }
        // and the shared slice's memory in use, for the ninth compiler token (497 T96); a sample with none leaves the last to go stale
        if let Some(used) = row["shared"]["used"].as_u64() {
            l7r_base::mem_limit::write(&env.slots, l7r_base::mem_limit::USED, used);
        }
        append(&env.samples(), &row.to_string());
        // the weekly percentage, where it moved since the usage log's last line (494 T86)
        super::usage_log::moved(&env.common, &env.usage, at);
        // and the work done since each task's hand-in (494 T87)
        if at.saturating_sub(swept) >= after::EVERY_S {
            after::sweep(&env.common, &env.usage, at);
            swept = at;
        }
        if let Some(said) = said {
            append(&dir.join(LOG), &said);
        }
        nap(env.every_s);
    };
    if read(&pid) == mine {
        let _ = std::fs::remove_file(&pid);
        // its stepped count goes with it (461 T231): the next sampler starts at the ceiling
        let _ = std::fs::remove_file(builder_auto::path(&env.common));
    }
    append(
        &dir.join(LOG),
        &format!("{} pid {} ended: {why}", utc(clock()), me.0),
    );
    why
}

// Every descriptor past the standard three marked close-on-exec, so the detached sampler holds none of the caller's (as the page
// sessions' runner does, `pages/src/runner.rs`): a `make builder-tree` read through a pipe would otherwise wait for the sampler
// to end, and a build slot's or a run lock's `flock` would be held for its twelve hours.
fn close_inherited() {
    extern "C" {
        fn fcntl(fd: i32, cmd: i32, arg: i32) -> i32;
    }
    let fds: Vec<i32> = std::fs::read_dir("/proc/self/fd")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    for fd in fds.into_iter().filter(|fd| *fd > 2) {
        // SAFETY: F_SETFD (2) sets only the descriptor's close-on-exec flag (FD_CLOEXEC, 1); a descriptor gone already is an EBADF
        unsafe {
            fcntl(fd, 2, 1);
        }
    }
}

// The sampler `pid` sent `TERM` by kill(2) through `l7r_base::signal` (468 T189, T193), no process started: the `kill` program
// started here before cannot start at the container's process limit (`pids.max` 2,048, reached 587 times by 2026-12-05), and the
// sampler then ran on - beside a new one at a start, for its twelve hours at a stop - with nothing said. A target gone reads ESRCH,
// ignored as the program's failure was.
fn term(pid: u32) {
    l7r_base::signal::send(term_target(pid), l7r_base::signal::SIGTERM);
}

// What [`term`] signals for `pid`: the process itself, never its group. The shared guard sends nothing to 0 (the caller's own
// group), 1 (init) or a pid no `i32` holds (the `kill` program read 4294967295 as -1, every process) - a pid file can name any of
// them. Kept apart so a test reads that refusal (`l7r_base::signal::arg`) without a signal sent.
fn term_target(pid: u32) -> l7r_base::signal::Target {
    l7r_base::signal::Target::Process(pid)
}

// Whether process `pid`'s program is deleted - the kernel's link to it reads ` (deleted)` - as a versioned tools' build is once pruned
// (470 T32: pid 19106 ran `good.93f514a8c3/l7r-gate (deleted)`, and every handout's start said one was running).
fn deleted(env: &Env, pid: u32) -> bool {
    std::fs::read_link(env.proc.join(pid.to_string()).join("exe"))
        .is_ok_and(|p| p.to_string_lossy().ends_with(" (deleted)"))
}

// `start`: the running sampler named, or a new one started detached - a dead one's pid file replaced, a samples file past its
// bound moved aside first.
fn start(env: &Env) -> Reply {
    let file = env.samples();
    let mut said = String::new();
    // a sampler whose program is deleted runs code a build has replaced: stopped here, a new one started (470 T32)
    if let Some(pid) = running(env).filter(|pid| deleted(env, *pid)) {
        let _ = std::fs::remove_file(env.common.join(PID));
        term(pid);
        append(
            &env.common.join(DIR).join(LOG),
            &format!(
                "{} pid {pid} stopped: its program was deleted (a build replaced it; 470 T32)",
                utc(now())
            ),
        );
        let _ = writeln!(said, "sampler: the one running (pid {pid}) runs a program since deleted - a build replaced it: stopped, a new one started");
    }
    if let Some(pid) = running(env) {
        return reply(format!("sampler: one is running (pid {pid}), a sample every {} s to {} - make sampler-stop ends it\n", env.every_s, file.display()), 0);
    }
    if let Some((pid, _)) = named(env) {
        said = format!("sampler: the one the pid file named (pid {pid}) is gone - replaced\n");
    }
    if size(&file) >= env.max_bytes {
        let kept = file.with_file_name(KEPT);
        let dropped = rotate(&env.common.join(DIR), std::time::SystemTime::now());
        let _ = writeln!(
            said,
            "sampler: the samples file was past its bound ({} bytes): moved to {}, a new one begun; rotated files last written over a week ago, dropped: {dropped}",
            env.max_bytes,
            kept.display()
        );
    }
    let _ = std::fs::remove_file(env.common.join(PID));
    close_inherited();
    let spawned = env
        .worker
        .split_first()
        .ok_or_else(|| "no program".to_owned())
        .and_then(|(program, args)| {
            Command::new(program)
                .args(args)
                .current_dir(&env.common)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("{program}: {e}"))
        });
    if let Err(e) = spawned {
        return reply(format!("{said}sampler: not started ({e})\n"), 1);
    }
    for _ in 0..env.wait_tenths {
        if running(env).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    match running(env) {
        Some(pid) => reply(format!("{said}sampler: started (pid {pid}), a sample every {} s to {} for at most {} h - make sampler-stop ends it, make sampler-report reads it\n", env.every_s, file.display(), env.max_s / 3600), 0),
        None => reply(format!("{said}sampler: started, but it has not written {} after {} s - make sampler says whether it runs\n", env.common.join(PID).display(), env.wait_tenths / 10), 1),
    }
}

// `stop`: the pid file removed, which ends the sampler at its next sample, and the process sent `TERM`, which ends it now.
fn stop(env: &Env) -> Reply {
    let was = running(env);
    let _ = std::fs::remove_file(env.common.join(PID));
    let Some(pid) = was else {
        return reply("sampler: none is running\n".to_owned(), 0);
    };
    term(pid);
    append(
        &env.common.join(DIR).join(LOG),
        &format!("{} pid {pid} stopped (make sampler-stop)", utc(now())),
    );
    reply(
        format!(
            "sampler: stopped (pid {pid}); its samples are {} - make sampler-report reads them\n",
            env.samples().display()
        ),
        0,
    )
}

// `status`: running or not, what the samples file holds, and the log's last line.
fn status(env: &Env) -> Reply {
    let file = env.samples();
    let state = running(env).map_or_else(
        || "sampler: none is running - make sampler-start (make builder-tree starts one with each handout)".to_owned(),
        |pid| format!("sampler: running (pid {pid}), a sample every {} s", env.every_s),
    );
    let log = read(&env.common.join(DIR).join(LOG));
    let stepped = builder_auto::record(&env.common).map_or_else(
        || "the builder count is not stepped (461 T231): the tiers' setting stands".to_owned(),
        |r| {
            format!(
                "the builder count is stepped to {} of {} since {}: {}",
                r["count"],
                r["ceiling"],
                r["utc"].as_str().unwrap_or("?"),
                r["why"].as_str().unwrap_or("?")
            )
        },
    );
    reply(
        format!(
            "{state}\nsampler: {} holds {} lines, {} bytes (its bound {})\nsampler: last, {}\nsampler: {stepped}\n",
            file.display(),
            read(&file).lines().count(),
            size(&file),
            env.max_bytes,
            log.lines().last().unwrap_or("nothing logged")
        ),
        0,
    )
}

// `run`: the sampler, as this process, on the clock.
fn run(env: &Env) -> Reply {
    let pid = std::process::id();
    let me = (pid, began(&env.proc, pid).unwrap_or(0));
    let why = work(env, me, &mut now, &mut |s| {
        std::thread::sleep(std::time::Duration::from_secs(s));
    });
    reply(format!("sampler: ended - {why}\n"), 0)
}

fn verb(args: &[String], env: &Env) -> Reply {
    match args.first().map(String::as_str) {
        Some("start") => start(env),
        Some("stop") => stop(env),
        Some("status") => status(env),
        Some("run") => run(env),
        Some("report") => report::cli(&args[1..], env),
        _ => reply(USAGE.to_owned(), 2),
    }
}

// `l7r-gate measure sampler <args>` from `cwd`: the clone is `--common <dir>`'s, else the one `cwd` is in, read from the files by the
// layout resolver and no git asked (463 T055: git refused a tree its files alone describe); `--first <secs>` is a re-run's first start.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
    };
    let Some(common) = flag("--common")
        .map(PathBuf::from)
        .or_else(|| l7r_base::layout::common_dir(cwd))
    else {
        return reply("sampler: not in a git repository\n".to_owned(), 2);
    };
    let mut env = Env::live(&common);
    env.first = flag("--first").and_then(|f| f.parse().ok());
    verb(args, &env)
}

#[cfg(test)]
mod tests;
