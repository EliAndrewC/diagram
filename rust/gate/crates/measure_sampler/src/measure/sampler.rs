// `karo-gate measure sampler`: the memory and load sampler. How many builders may work at once is certified against the container's
// memory limit from its samples, so they must be there for every run: `make builder-tree` starts the sampler with every handout,
// and nobody has to remember to.
//
// - `start` (`make sampler-start`): one sampler a clone. `<git common dir>/karo-sampler.pid` holds the sampler's pid and its start
//   time (the 22nd field of its `/proc/<pid>/stat`), so that a pid the system has given to another process is not taken for the
//   sampler. A start that finds the sampler alive says one is running; one that finds it gone (or a zombie) replaces it, and one
//   that finds its program deleted stops it and starts another. The sampler is `karo-gate measure sampler run`, started through
//   `setsid` with none of the caller's descriptors ([`close_inherited`]).
// - `run`: the sampler itself. It writes its own pid and start time to the pid file, then every `KARO_SAMPLE_S` seconds one JSON
//   line to `<git common dir>/karo-events/samples/mem-samples.jsonl`. It ends when the pid file no longer names it (a stop, a second
//   sampler, the clone deleted), after `KARO_SAMPLE_MAX_H` hours, and when the file passes [`MAX_BYTES`]; its start and its end are
//   each a line of `sampler.log` beside the samples. Where a build replaces its binary it `exec`s the new one under the same pid,
//   its hours still counted from its first start (`--first`), so that a sample is read by the built code within one interval. A
//   re-run that fails samples on, and is tried again at the next sample.
// - `stop` (`make sampler-stop`): the pid file removed and the sampler sent `TERM`.
// - `status` (`make sampler`): running or not, the file's lines and size, the last line of `sampler.log`.
// - `report` (`make sampler-report`): [`report`].
//
// The samples have a folder of their own under `karo-events/` because every reader of that directory takes a `.jsonl` there for a
// feature's event log, and none of them descends. A file written every ten seconds beside the logs would be scanned by every hook
// looking for a launch, and would make an idle clone look active to `make open-features`, which goes by the newest file's time.
//
// Each sample also holds the load on the host and of the other containers (`others.rs`), and after each sample the builder count is
// stepped down or back up by what the samples show (`adjust.rs`). A sampler that ends by its hours or the size bound removes the
// stepped count; one that is stopped leaves it, and the queue reads it only while a sampler lives.
//
// A line is about 2.2 kB, so the 16 MiB of [`MAX_BYTES`] hold about 21 hours, more than one sampler runs. A start that finds the
// file past that bound moves it aside and begins a new one, so sampling never ends for good at the bound. The files moved aside are
// kept for [`KEEP_S`], about 135 MB for the week. The report and `make tier-counts` read them all ([`files`]).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// `began` gives a process's start time; the stepped count's reader tells a live sampler by the same one
use karo_lane::builder_auto::{self, began};
use karo_text::builder_pool;
use serde_json::{json, Value};

use super::shared::processor;
use super::shared::samples::rotated;
pub use super::shared::samples::{files, DIR, FILE};
use super::usage_log::{after, handed};
use crate::Reply;

pub mod adjust;
pub mod kinds;
pub mod off_pool;
pub mod others;
pub mod over;
pub mod pss;
pub mod report;

// The pid file, in the git common directory: `<pid> <start time>`.
pub const PID: &str = builder_auto::SAMPLER_PID;
// The file before it, moved there when a start found it past the bound. The ones before that are `mem-samples.2.jsonl` and on.
pub const KEPT: &str = "mem-samples.1.jsonl";
// The seconds a rotated file is kept after it was last written: a week, so that a week's compile peaks can be read from the
// samples.
// PROCESS: NONE (a measurement's window, no process decision)
pub const KEEP_S: u64 = 7 * 86_400;
// Each start and end of a sampler, a line.
const LOG: &str = "sampler.log";
// The seconds between samples unless `KARO_SAMPLE_S` says otherwise. Ten, as in the logs taken before this sampler, so that the two
// compare sample for sample.
pub const EVERY_S: u64 = 10;
// The hours a sampler runs unless `KARO_SAMPLE_MAX_H` says otherwise, so that one nobody stops still ends. GUESS: longer than the
// longest batch of builders seen when it was set, about ten hours.
pub const MAX_H: u64 = 12;
// The size past which a sampler ends and the next start begins a new file (the opening comment has the arithmetic).
pub const MAX_BYTES: u64 = 16 << 20;
// The margin, the anonymous memory over which the report counts a sample, has no constant here: it is the sample's own limit less 3
// GiB (`karo_gate_memory::mem_limit::margin`), so that it follows a limit that is changed, unless `KARO_MEM_MARGIN_GIB` sets one.

const USAGE: &str = "usage: karo-gate measure sampler start | stop | status | run --common <git common dir> | report [--since <ISO UTC>] [--until <ISO UTC>] [--log <file>]...\n";

// What a sampler reads of the world outside its clone.
pub struct Env {
    // The clone's git common directory.
    pub common: PathBuf,
    // The cgroup's files (`/sys/fs/cgroup`).
    pub cgroup: PathBuf,
    // `/proc`.
    pub proc: PathBuf,
    // `/sys`.
    pub sys: PathBuf,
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
    // The build slots' directory, where the live memory limit is written each sample (`karo_gate_memory::mem_limit`).
    pub slots: PathBuf,
    // The detached sampler's program and arguments.
    pub worker: Vec<String>,
    // The tenths of a second a start waits for its sampler to name itself.
    pub wait_ms: u64,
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
    // Where the weekly usage is read, for the usage log's line when it moves.
    pub usage: super::usage_log::Homes,
}

// The margin a sample is counted over, GiB: the command's `KARO_MEM_MARGIN_GIB`, else the setting `mem-margin-gib`; none at 0, the
// limit's own margin.
fn margin_gib(var: &str, common: &Path) -> Option<f64> {
    let set = || karo_lane_facts::knobs::number(common, "mem-margin-gib", 0.0);
    var.parse()
        .ok()
        .or_else(|| Some(set()).filter(|g| *g > 0.0))
}

impl Env {
    fn live(common: &Path) -> Self {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let exe = std::env::current_exe().unwrap_or_default();
        Self {
            common: common.to_path_buf(),
            cgroup: PathBuf::from("/sys/fs/cgroup"),
            proc: PathBuf::from("/proc"),
            sys: PathBuf::from("/sys"),
            every_s: var("KARO_SAMPLE_S").parse().unwrap_or(EVERY_S).max(1),
            max_s: var("KARO_SAMPLE_MAX_H").parse().unwrap_or(MAX_H) * 3600,
            max_bytes: MAX_BYTES,
            cores: std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
            margin_gib: margin_gib(&var("KARO_MEM_MARGIN_GIB"), common),
            slots: slots_dir(&var("KARO_BUILD_SLOT_DIR"), &var("HOME")),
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
            wait_ms: 3_000,
            exe: Some(exe),
            first: None,
            exec: exec_live,
            host_diag: host_diag(std::env::var("KARO_HOST_DIAG").ok().as_deref()),
            host_timeout_ms: var("KARO_HOST_DIAG_MS")
                .parse()
                .unwrap_or(others::TIMEOUT_MS),
            ceiling: None,
            usage: super::usage_log::Homes::of(&var),
        }
    }

    // The builders' ceiling: the count that `make builders-set` records, read from the coordinator's tree, where the switch record
    // is.
    fn ceiling(&self) -> usize {
        self.ceiling.unwrap_or_else(|| {
            let home = karo_text::layout::Layout::from_common(&self.common).switch_home();
            karo_lane::builder_auto::recorded(Some(&home), karo_lane::builder_auto::BUILDERS)
        })
    }

    fn samples(&self) -> PathBuf {
        self.common.join(DIR).join(FILE)
    }
}

// The build slots' directory as the slots' readers have it (the rustc crate's `slot.rs`): `given` where set, else the home's cache.
fn slots_dir(given: &str, home: &str) -> PathBuf {
    if given.trim().is_empty() {
        Path::new(home).join(".cache/karo-build-slots")
    } else {
        PathBuf::from(given)
    }
}

// The `host-diag` client: `KARO_HOST_DIAG` where set (empty there: none, `0` too), else [`others::HOST_DIAG`] where it is a file.
fn host_diag(given: Option<&str>) -> Vec<String> {
    let path = given.unwrap_or(others::HOST_DIAG);
    if path.is_empty() || path == "0" || !Path::new(path).is_file() {
        return Vec::new();
    }
    vec![path.to_owned()]
}

// This process replaced by `argv`'s program, `exec(3)`: it returns only where that failed.
fn exec_live(argv: &[String]) -> std::io::Error {
    let Some((program, words)) = argv.split_first() else {
        return std::io::Error::other("no program");
    };
    karo_os::signal::exec(Command::new(program).args(words))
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

// The pids of the processes whose command name is `rustc`.
fn rustc(proc: &Path) -> Vec<u32> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_string_lossy().parse().ok()?;
            (read(&e.path().join("comm")).trim() == "rustc").then_some(pid)
        })
        .collect()
}

// The command names of the builds' own processes: the compiler, cargo, and the linkers it runs.
const BUILDS: [&str; 9] = [
    "rustc", "cargo", "cc", "c++", "ld", "ld.lld", "rust-lld", "collect2", "mold",
];

// The longest command line a sample keeps, in bytes. A GUESS: enough for a program and its first arguments, while the sample stays
// a line of readable length.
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

// The largest process outside the builds, by resident bytes (`VmRSS` of its `status`), so that a memory holder that is no build's
// shows in the samples: a language server can grow by gigabytes over a few hours with nothing else to say so. A process of the
// builds' own ([`BUILDS`]) or one whose program is under a `target/` directory (a test binary, a build script) is left out. The pid
// and command line say which of several processes of one name it is, and whether the same one grew. None where no process gives a
// size.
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
    let (y, m, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// One sample, at `secs`. `anon`, anonymous memory, is the figure for memory in use: the rest of `cur` is kernel memory, which
// `mem_use` counts as well, and page cache, which is given back. The stall totals are in microseconds. `held` names who holds each
// held pool tree but the light ones. `top` and the fields beside it are the largest process outside the builds ([`largest`]),
// `pids` and `pid_top` the process slots in use and the command names holding the most threads, and `tree_pss` each held tree's
// memory ([`pss`]), and `kinds` the memory and processor time of each tree by the kind of its work ([`kinds`]). `off_pool` names the cargo whose compilers are outside the token pool, in a sample past its count ([`off_pool`]).
// `cpu_ghz`, `cpu_temp_c`, `cpu_limit_w` and `pkg_throttle_ms` say how fast the processor is let run ([`processor::sampled`]).
//
// A figure its file does not give is left out (`max` where the limit is the word `max`, `cpu_some_us` where `/proc/pressure/cpu` is
// not there).
#[must_use]
pub fn sample(env: &Env, secs: u64) -> Value {
    let cg = |name: &str| read(&env.cgroup.join(name));
    let pressure = cg("memory.pressure");
    let pool = builder_pool::read(&env.common);
    let busy: Vec<&builder_pool::Tree> = pool.iter().filter(|t| !t.free()).collect();
    let held: Vec<String> = busy
        .iter()
        // a light tree's builder compiles nothing, so it is not one of the builders whose count these samples step
        .filter(|t| !t.light())
        .map(|t| t.holder())
        .collect();
    let load1: Option<f64> = read(&env.proc.join("loadavg"))
        .split_whitespace()
        .next()
        .and_then(|w| w.parse().ok());
    let compilers = rustc(&env.proc);
    let limit = cg("memory.max").trim().parse::<u64>().ok();
    let mut row = json!({
        "utc": utc(secs),
        "anon": keyed(&cg("memory.stat"), "anon"),
        "cur": cg("memory.current").trim().parse::<u64>().ok(),
        "peak": cg("memory.peak").trim().parse::<u64>().ok(),
        "max": limit,
        "mem_some_us": stalled(&pressure, "some"),
        "mem_full_us": stalled(&pressure, "full"),
        "cpu_some_us": stalled(&read(&env.proc.join("pressure/cpu")), "some"),
        "load1": load1,
        "cores": env.cores,
        "oom_kill": keyed(&cg("memory.events"), "oom_kill"),
        "rustc": compilers.len(),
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
    // how fast the processor is let run
    if let Some(fields) = row.as_object_mut() {
        fields.extend(processor::sampled(&env.sys));
    }
    // the process slots and the names holding them: a container that reaches its `pids.max` can start nothing, and says nothing of
    // what filled it
    if let (Some(slots), Some(fields)) = (karo_base::pids::read(&env.cgroup), row.as_object_mut()) {
        let mut pids = serde_json::Map::new();
        pids.insert("current".to_owned(), Value::from(slots.current));
        if let Some(max) = slots.max {
            pids.insert("max".to_owned(), Value::from(max));
        }
        fields.insert("pids".to_owned(), Value::Object(pids));
    }
    let outside = off_pool::of(&env.proc, &env.slots, limit, &compilers);
    if let (false, Some(fields)) = (outside.is_empty(), row.as_object_mut()) {
        fields.insert("off_pool".to_owned(), Value::from(outside));
    }
    // each held tree's own memory, a light one's too
    let pages = kinds::pages(&env.common);
    let mut places = pss::paths(&busy);
    places.extend(pages.iter().cloned());
    let work = pss::working(&env.proc, &places);
    let trees = pss::by_holder(&work, &busy);
    if let (false, Some(fields)) = (trees.is_empty(), row.as_object_mut()) {
        fields.insert("tree_pss".to_owned(), json!(trees));
    }
    // a sample with no tree worked in says so by an empty one
    if let Some(fields) = row.as_object_mut() {
        fields.insert(kinds::KEY.to_owned(), kinds::of(&work, &busy, &pages));
    }
    let names = karo_base::pids::top(&env.proc, karo_base::pids::TOP);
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

// The memory in use, put on `row` as `mem_use`: the shared slice's anon + kernel where the row's `shared` holds it, else this
// container's own under `cgroup`, with where it came `from`, the `line` that the correctness tier's revive waits under and the
// `reserve` that line is lowered by (`karo_gate_memory::memuse::reserve`). Nothing where neither can be read.
pub fn mem_use(row: &mut Value, cgroup: &Path, reserve: u64) {
    let reading =
        karo_gate_memory::memuse::of_row(row).or_else(|| karo_gate_memory::memuse::own(cgroup));
    if let (Some(u), Some(fields)) = (reading, row.as_object_mut()) {
        fields.insert("mem_use".to_owned(), u.json(reserve));
    }
}

// The other containers' reading through `host-diag` (`others.rs`), or why there is none.
fn host_reading(env: &Env) -> Result<String, String> {
    if env.host_diag.is_empty() {
        return Err(format!(
            "no client ({} is not there, or KARO_HOST_DIAG names none)",
            others::HOST_DIAG
        ));
    }
    let mut argv = env.host_diag.clone();
    argv.push(others::SCRIPT.to_owned());
    others::call(&argv, std::time::Duration::from_millis(env.host_timeout_ms))
}

// `line` at the end of `path`. A line that cannot be written is lost, since a lost sample must not end the sampler. Its folder is
// not made here, so that a sampler whose clone was deleted under it does not make the clone's directories again.
fn append(path: &Path, line: &str) {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path);
    if let Ok(mut f) = file {
        let _ = writeln!(f, "{line}");
    }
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

// The program at this sampler's path, where a build has replaced the one this process runs: without this a sampler would run the
// code it started with for all its hours. Two `stat`s stand in for comparing contents, which would be slow: `<proc>/self/exe`
// follows the kernel's link to the file this process runs, even once unlinked, and its device and inode are the path's until a
// build puts a new file there. A path that is not there (a build mid-link) is no rebuild.
fn rebuilt(env: &Env) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt as _;
    // the tools' `good` link where the program is a versioned build under it
    let exe = stable(env.exe.as_deref()?);
    let id = |p: &Path| p.metadata().ok().map(|m| (m.dev(), m.ino()));
    let (running, there) = (id(&env.proc.join("self/exe"))?, id(&exe)?);
    (running != there).then_some(exe)
}

// The path a sampler watches for its next build: that of the shared tools' link that runs (`karo_os::kept_build`: `running`, else `good`) where `exe` sits in a versioned build beside
// it (`<tools>/good.<commit>/karo-gate`, the `good` link naming the newest), else `exe` itself. `current_exe` resolves the link, and
// a versioned file is never written again, so a sampler watching `exe` there would never see a build.
pub(super) fn stable(exe: &Path) -> PathBuf {
    let linked = || {
        let dir = exe.parent()?;
        dir.file_name()?.to_str()?.strip_prefix("good.")?;
        let path = karo_os::kept_build::link(dir.parent()?).join(exe.file_name()?);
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

// The sampler's loop, as process `me` (its pid and start time): the pid file written, then a sample and a nap until the pid file
// names another, the hours pass or the file passes its bound. Where its binary is rebuilt the new one is `exec`ed in its place,
// with the same pid and start time, so the pid file still names it. Returns why it ended, which `sampler.log` keeps too.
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
    let mut looks = handed::Looks::default();
    let mut last = others::Last::new();
    let mut over = over::Over::default();
    let mut adjuster = {
        let lines = adjust::Lines::of(&env.common);
        adjust::Adjuster::seeded(&env.samples(), at0, env.every_s, &lines)
    };
    let why = loop {
        let at = clock();
        if read(&pid) != mine {
            break "the pid file no longer names it (stopped, or another sampler took its place)";
        }
        // the size bound is asked before the hours, so that a file past it is said so even where slow samples have used up the
        // hours
        if size(&env.samples()) >= env.max_bytes {
            break "the samples file is past its size bound - the next start begins a new one";
        }
        if at.saturating_sub(first) >= env.max_s {
            break "its hours are up (KARO_SAMPLE_MAX_H)";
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
            karo_gate_memory::memuse::reserve(&env.proc, &env.common),
        );
        // asked before the row is written, because it puts the sample's build-slot reading on the row
        let said = adjuster.after(&env.common, &mut row, at, env.ceiling(), env.every_s);
        // the limit as the adjuster reads it, for the build slots
        if let Some(limit) = adjuster.limit.now() {
            karo_gate_memory::mem_limit::write(
                &env.slots,
                karo_gate_memory::mem_limit::FILE,
                limit,
            );
        }
        // and the shared slice's memory in use, by which the build slots give out a ninth compiler token; a sample with none leaves
        // the last to go stale
        if let Some(used) = row["shared"]["used"].as_u64() {
            karo_gate_memory::mem_limit::write(&env.slots, karo_gate_memory::mem_limit::USED, used);
        }
        append(&env.samples(), &row.to_string());
        // a builder whose tree passed the memory one builder may take
        for line in over.after(env, &row, at) {
            append(&dir.join(LOG), &line);
        }
        // the weekly percentage, where it moved since the usage log's last line
        super::usage_log::moved(&env.common, &env.usage, at);
        // each task a hand-in ended since, after the move, which its line would else hide
        looks.look(&env.common, &env.usage, at);
        // and the work done since each task's hand-in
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
        // its stepped count goes with it: the next sampler starts at the ceiling
        let _ = std::fs::remove_file(builder_auto::path(&env.common));
    }
    append(
        &dir.join(LOG),
        &format!("{} pid {} ended: {why}", utc(clock()), me.0),
    );
    why
}

// Every descriptor past the standard three marked close-on-exec, so that the detached sampler holds none of the caller's. A `make
// builder-tree` read through a pipe would otherwise wait for the sampler to end, and a build slot's or a run lock's `flock` would
// be held for all its hours.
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

// The sampler `pid` sent `TERM` by kill(2) through `karo_os::signal`, no process started: at the container's process limit the
// `kill` program cannot start, and the sampler would run on with nothing said. A sampler already gone is no fault, so a refusal is
// ignored.
fn term(pid: u32) {
    karo_os::signal::send(term_target(pid), karo_os::signal::SIGTERM);
}

// What [`term`] signals for `pid`: the process itself, never its group. A pid file can hold any number, and the shared guard sends
// nothing to 0 (the caller's own group), 1 (init) or a pid no `i32` holds, which could be read as -1, every process. Kept apart so
// that a test can read that refusal (`karo_os::signal::arg`) without a signal sent.
fn term_target(pid: u32) -> karo_os::signal::Target {
    karo_os::signal::Target::Process(pid)
}

// Whether process `pid`'s program is deleted, as a versioned tools' build is once pruned: the kernel's link to it then ends in
// ` (deleted)`.
fn deleted(env: &Env, pid: u32) -> bool {
    std::fs::read_link(env.proc.join(pid.to_string()).join("exe"))
        .is_ok_and(|p| p.to_string_lossy().ends_with(" (deleted)"))
}

// `start`: the running sampler named, or a new one started detached, a dead one's pid file replaced and a samples file past its
// bound moved aside first.
fn start(env: &Env) -> Reply {
    let file = env.samples();
    let mut said = String::new();
    // a sampler whose program is deleted runs code that a build has replaced and has no file to watch, so it is stopped and a new
    // one started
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
    let until = std::time::Instant::now() + std::time::Duration::from_millis(env.wait_ms);
    let mut looks = others::looks(100);
    while running(env).is_none() && std::time::Instant::now() < until {
        std::thread::sleep(looks());
    }
    match running(env) {
        Some(pid) => reply(format!("{said}sampler: started (pid {pid}), a sample every {} s to {} for at most {} h - make sampler-stop ends it, make sampler-report reads it\n", env.every_s, file.display(), env.max_s / 3600), 0),
        None => reply(format!("{said}sampler: started, but it has not written {} after {} s - make sampler says whether it runs\n", env.common.join(PID).display(), env.wait_ms / 1_000), 1),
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

// The wait between two samples: what the last one read, its sweep of the transcripts above all, is freed by now and given back first.
fn nap(s: u64) {
    karo_os::arena::settle();
    std::thread::sleep(std::time::Duration::from_secs(s));
}

// `run`: the sampler, as this process, on the clock.
fn run(env: &Env) -> Reply {
    let pid = std::process::id();
    let me = (pid, began(&env.proc, pid).unwrap_or(0));
    let why = work(env, me, &mut now, &mut nap);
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

// `karo-gate measure sampler <args>` from `cwd`: the clone is `--common <dir>`'s, else the one `cwd` is in, read from the files by
// the layout resolver because git refuses a tree that only its files describe. `--first <secs>` is a re-run's first start.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
    };
    let Some(common) = flag("--common")
        .map(PathBuf::from)
        .or_else(|| karo_text::layout::common_dir(cwd))
    else {
        return reply("sampler: not in a git repository\n".to_owned(), 2);
    };
    let mut env = Env::live(&common);
    env.first = flag("--first").and_then(|f| f.parse().ok());
    verb(args, &env)
}

#[cfg(test)]
mod tests;
