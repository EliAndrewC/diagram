// A SLOW TEST RUN CAUGHT ALIVE (feature 451 T463, found by T455): six green runs of the land crate's tests took 61 to 102 s, 58 to
// 93 s over same-time controls, and 70 runs did not reproduce one (`docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time/results.md`), so the
// next one is caught where it runs. A watched run - a crate's test binary run directly (`side.rs`) or its `cargo test` (`tested`) -
// starts a thread beside its `wait`; once the program has run past `AFTER`, the thread writes ONCE what that program and every
// process under it is doing, read from `/proc` as the record's `watch.sh` read it: each one's pid, parent, age, state, wait channel,
// working directory, command line and ignored and caught signals (`SigIgn`, `SigCgt`: T455's one lead is a TERM that may not land),
// and each of its threads' name, state and wait channel - libtest names a test's thread after the test, cut by the kernel to 15
// characters (`land::stop::tes` at best). The file goes beside the event logs, in `alive/`, as the sampler's `samples/` does, and
// the run's `test` Phase line names it (`"alive"`); each record written prunes the directory to its newest `KEEP` (451 T473). The run is never signalled, never polled and never waited on for the record: a
// run inside its bound joins a thread that ended when the run did.
//
// THE CEILING (feature 461 T107): batch 461-4's gate ran the lane crate's coverage test binary for 4 h 51 min (06:42Z to 11:33Z
// 2026-11-28), one `batch::tests` thread in `pipe_read` and one `runner::run::tests` thread in `do_poll`, and nothing ended it: this
// watch recorded it and went on waiting. So a watched run past `CEILING` is recorded once more and KILLED - the program and every
// process under it, by `SIGKILL`, the tree read from `/proc` at that instant - and its run is red, its last stderr line naming the
// ceiling, the test threads still running (their names cut to 15 characters by the kernel), the processes and the record. The coverage
// run's test binary (`cover.rs`, the incident's path) is watched as the other two are. WHY the tree and not a process group of its own
// (the task line's words): the run shares the gate's group today, which `make land-stop`'s TERM to every held group reaches
// (`land/stop.rs`); a group of its own would leave a stopped landing's test binary running. A process that left the tree before the
// kill (reparented) is the leak pin's (`left.rs`), which ends what holds the run's `TMPDIR`. Label: the algorithmically easier route.

mod unended;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use l7r_base::layout::log_path_in;

use super::{shown, World};

// How long a test program runs before it is recorded: a GUESS knob. WHY 30 s: the land crate's green runs took 1.9 to 12.3 s in
// 70 runs at load1 6 to 29, and its slow ones 61 to 102 s (T455's record, sections 1 and 4), so a run past 30 s is one of those; a
// run caught later than 30 s still shows what it waits on; a loaded run of a large crate may pass it too, and is recorded as well.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const AFTER: Duration = Duration::from_secs(30);

// The variable that moves `AFTER`, in milliseconds (a test's short bound).
const KNOB: &str = "L7R_RUST_ALIVE_MS";

// How long a test program runs before it is killed and read red (461 T107): a GUESS knob. WHY 15 minutes: the slowest green crate
// test run in the event logs took 757 s (`rust/guard/shared`, 2026-11-27T05:35Z, `make rust-test`) and the slowest green coverage
// run 160 s (`rust/gate/crates/land`, 2026-11-25); since 2026-11-27T18Z the slowest were 109 s (test) and 66 s (cover-run), and the two
// runs of 24 and 25 minutes in that window were hangs ended by hand (exit 143, their records' threads in `pipe_read`), measured
// 2026-11-28 over the clone's `l7r-events/*.jsonl` `test` and `cover-run` Phase lines. A Phase line spans a crate's every binary, so one
// program's run is shorter still. 15 minutes is 1.2 times the slowest honest crate and ends a hang 4 h 36 min sooner than batch 461-4.
// PROCESS: `COMPILER_RUNS_SUPERVISED`
const CEILING: Duration = Duration::from_secs(15 * 60);

// The variable that moves `CEILING`, in milliseconds (a test's short ceiling).
const CEILING_KNOB: &str = "L7R_RUST_CEILING_MS";

// The variable a test names a file with that holds a watch's record until it exists (468 T80; test builds only, see `opened`).
#[cfg(test)]
pub(super) const GATE_KNOB: &str = "L7R_RUST_ALIVE_GATE";

// SIGKILL: a run past its ceiling is ended outright.
const SIGKILL: i32 = 9;

// A record's most bytes: a GUESS knob. A test binary's threads are about a line each, so this holds a run of hundreds of processes.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const CAP: usize = 64 * 1024;

// The most records the directory keeps, the one just written among them: a GUESS knob (451 T473). WHY 50: a record is at most
// `CAP`, so the directory stays under about 3.2 MiB, and a slow run is rare - T455 saw six in its window and 70 runs reproduced
// none (`docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time/results.md`) - so 50 holds weeks of them; a loaded day of large crates past
// `AFTER` costs the oldest records first.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const KEEP: usize = 50;

// A command line's most characters in the record, as `watch.sh` cut it.
const ARGS: usize = 300;

// The kernel's clock ticks a second in `/proc/<pid>/stat`'s start time (`USER_HZ`, 100 on every Linux this runs on).
const TICKS: f64 = 100.0;

// Where a watched run's record goes, and after how long.
pub(super) struct Bound {
    after: Duration,
    ceiling: Duration,
    dir: PathBuf,
    name: String,
    #[cfg(test)]
    gate: Option<PathBuf>,
}

impl Bound {
    // A crate's bound and ceiling, its record under the tree's event-log directory.
    pub(super) fn of(world: &World, manifest: &Path) -> Bound {
        let ms = |knob: &str, or: Duration| {
            world
                .root
                .opt(knob)
                .and_then(|v| v.parse().ok())
                .map_or(or, Duration::from_millis)
        };
        let dir = dir(world);
        let name = shown(world, manifest).replace('/', "-");
        Bound {
            after: ms(KNOB, AFTER),
            ceiling: ms(CEILING_KNOB, CEILING),
            dir,
            name,
            #[cfg(test)]
            gate: world.root.opt(GATE_KNOB).map(PathBuf::from),
        }
    }

    // The watch on a run just started, `pid` its program and `seen` its output as read so far: its record past the bound, and past
    // the ceiling its kill.
    pub(super) fn watch(&self, pid: u32, program: &str, seen: Seen) -> Watch {
        let said = move || {
            String::from_utf8_lossy(&seen.lock().unwrap_or_else(PoisonError::into_inner))
                .into_owned()
        };
        let (stop, stopped) = mpsc::channel::<()>();
        let (after, ceiling) = (self.after.min(self.ceiling), self.ceiling);
        let (dir, name, program) = (self.dir.clone(), self.name.clone(), program.to_owned());
        #[cfg(test)]
        let gate = self.gate.clone();
        let caught = std::thread::spawn(move || {
            let waited =
                |d: Duration| stopped.recv_timeout(d) == Err(mpsc::RecvTimeoutError::Timeout);
            if !waited(after) {
                return Caught::default();
            }
            #[cfg(test)]
            if !opened(gate.as_deref(), &stopped) {
                return Caught::default();
            }
            let head = format!("{program} past {} ms", after.as_millis());
            let record = write(&dir, &name, pid, &head);
            let at = Path::new("/proc");
            let slow = Some(slow(at, (pid, &program, &said()), after, record.as_deref()));
            if !waited(ceiling.saturating_sub(after)) {
                return Caught {
                    record,
                    ceiling: None,
                    slow,
                };
            }
            let head = format!(
                "{program} at its ceiling of {} ms, killed",
                ceiling.as_millis()
            );
            let last = write(&dir, &name, pid, &head);
            let line = killed(at, (pid, &program, &said()), ceiling, last.as_deref());
            Caught {
                record: record.or(last),
                ceiling: Some(line),
                slow,
            }
        });
        Watch { stop, caught }
    }
}

// Whether a test's gate file is there before its run ends (468 T80), looked for every 10 ms: no gate is open. WHY: a test that means
// "the record holds the program's child" cannot get it from a clock - the record is written once at its bound, and under load the
// stand-in had not forked its child by a 100 ms bound (468 T79), nor is any bound sure to be long enough - so the stand-in makes the
// gate once its child runs, and the record is read only then. Test builds only: a real run's record is never held.
#[cfg(test)]
fn opened(gate: Option<&Path>, stopped: &mpsc::Receiver<()>) -> bool {
    let Some(gate) = gate else { return true };
    while !gate.exists() {
        if stopped.recv_timeout(Duration::from_millis(10)) != Err(mpsc::RecvTimeoutError::Timeout) {
            return false;
        }
    }
    true
}

// What a watch caught: the record of a run past its bound and its `SLOW` line, and the red line of one killed at its ceiling.
#[derive(Default)]
pub(super) struct Caught {
    pub(super) record: Option<PathBuf>,
    pub(super) ceiling: Option<String>,
    pub(super) slow: Option<String>,
}

// THE RUN PAST ITS BOUND NAMED IN THE CHECK'S OUTPUT (497 T10): the lane crate's test binary ran past 100 s three times by hand on
// 2026-12-19 against 15 to 20 s, the stuck test unknown - the record went to `alive/` alone, its threads named nowhere the run's
// reader looked, and no later run of 39 caught it again. So the check's output names it: this line, written at the bound, on the
// end of the run's stderr, which `rustc.rs`'s `ended` shows on a green crate too. A user-space stack cannot be had here - ptrace is
// refused in this container, `sudo gdb -p` too (measured 2026-12-20: "ptrace: Inappropriate ioctl for device"), and
// `/proc/<tid>/syscall` and `/proc/<pid>/stack` are refused - so the step each test waits in is its thread's kernel wait channel
// (`pipe_read` a child's output, `do_wait` a child's end, `futex_wait_queue` a lock or a channel, `do_poll`, `hrtimer_nanosleep` a
// sleep) beside the processes under the binary, each with its own; `slowest` adds the tests' full names once the run has ended.
pub(super) const SLOW: &str = "rust-checks: SLOW";

// A run's output as its reader has read it so far (`drain.rs`'s `Reader`).
pub(super) type Seen = Arc<Mutex<Vec<u8>>>;

// A run read at its bound or its ceiling: its program's pid, the program and its output so far.
type Run<'a> = (u32, &'a str, &'a str);

// The `SLOW` line of the run of `root`, read from `proc` at its bound `after`: the tests still running by their full names
// (`unended.rs`), then each thread and process with its wait.
pub(super) fn slow(
    proc: &Path,
    (root, program, said): Run,
    after: Duration,
    record: Option<&Path>,
) -> String {
    let pids = tree(proc, root);
    let (threads, procs) = running(proc, &pids);
    let tests = unended::unended(proc, &pids, program, said);
    let none = || "none named".to_owned();
    format!(
        "{SLOW}: a test program still ran past its bound of {} s ({KNOB}): tests still running {}; test threads {} (cut to 15 \
         characters by the kernel), each in the wait it stood in; processes {}; its record: {}\n",
        after.as_secs_f64(),
        if tests.is_empty() { none() } else { tests.join(", ") },
        if threads.is_empty() { none() } else { threads.join(", ") },
        if procs.is_empty() { none() } else { procs.join("; ") },
        record.map_or("none written".to_owned(), |p| p.display().to_string())
    )
}

// How many tests `slowest` names: a GUESS knob - the hung test of a run past its bound is its slowest, and two more show what
// ran slow beside it.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const SLOWEST: usize = 3;

// The `SLOW` line naming the slowest of a run's per-test `lines` (`split`) in full, slowest first; none where it printed none.
pub(super) fn slowest(lines: &[String]) -> String {
    let mut timed: Vec<(f64, &str)> = lines
        .iter()
        .filter_map(|l| {
            let (head, time) = l.rsplit_once(" <")?;
            let name = head.strip_prefix("test ")?.split(" ... ").next()?;
            Some((time.strip_suffix("s>")?.parse().ok()?, name))
        })
        .collect();
    if timed.is_empty() {
        return String::new();
    }
    timed.sort_by(|a, b| b.0.total_cmp(&a.0));
    let named: Vec<String> = timed
        .iter()
        .take(SLOWEST)
        .map(|(t, n)| format!("{n} {t:.3} s"))
        .collect();
    format!("{SLOW}: its slowest tests: {}\n", named.join(", "))
}

// A run's watch, ended with the run.
pub(super) struct Watch {
    stop: mpsc::Sender<()>,
    caught: std::thread::JoinHandle<Caught>,
}

impl Watch {
    // The run has ended: the record's path, where the run went past its bound, and the kill's line, where past its ceiling.
    pub(super) fn ended(self) -> Caught {
        drop(self.stop);
        self.caught.join().unwrap_or_default()
    }
}

// The run of `root` killed at its `ceiling`, every process under it read from `proc` first: the red line naming the test threads
// still running, the processes and the `record` (461 T107).
fn killed(
    proc: &Path,
    (root, program, said): Run,
    ceiling: Duration,
    record: Option<&Path>,
) -> String {
    let pids = tree(proc, root);
    let (threads, procs) = running(proc, &pids);
    // the tests by their full names, read before the kill ends the programs that list them (497 T10)
    let tests = unended::unended(proc, &pids, program, said);
    for pid in &pids {
        // the run's own program, or one under it this instant, through `l7r_base::signal`: never pid 0 or 1 (468 T190)
        l7r_base::signal::send(l7r_base::signal::Target::Process(*pid), SIGKILL);
    }
    let none = || "none named".to_owned();
    format!(
        "rust-checks: the test run ran past its ceiling of {} s ({CEILING_KNOB}) and was killed with its {} process(es); still \
         running: tests {}; test threads {} (cut to 15 characters by the kernel); processes {}; its record: {}\n  fix: a test \
         that never ends - find it by these names, bound what it waits on (a child killed and waited, a pipe read with a deadline), \
         run the crate again\n",
        ceiling.as_secs_f64(),
        pids.len(),
        if tests.is_empty() { none() } else { tests.join(", ") },
        if threads.is_empty() { none() } else { threads.join(", ") },
        procs.join("; "),
        record.map_or("none written".to_owned(), |p| p.display().to_string())
    )
}

// The test threads of `pids` read from `proc` - every thread but a process's first, which libtest names after its test - each
// once, and each process as `<pid> <command line>`, cut at 80 characters; each with the kernel wait it stands in, ` in <wchan>`, where
// it stands in one (497 T10).
pub(super) fn running(proc: &Path, pids: &[u32]) -> (Vec<String>, Vec<String>) {
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let waits = |p: &Path| match read(&p.join("wchan")).trim() {
        "" | "0" => String::new(),
        w => format!(" in {w}"),
    };
    let mut threads: Vec<String> = Vec::new();
    let mut procs = Vec::new();
    for pid in pids {
        let at = proc.join(pid.to_string());
        let args: String = read(&at.join("cmdline"))
            .split('\0')
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            // a `sh -c` script's newlines kept would cut the one line that names it (497 T10)
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(80)
            .collect();
        // one gone since the tree was read, or a zombie, has no command line and nothing to say (497 T10)
        if !args.is_empty() {
            procs.push(format!("{pid} {args}{}", waits(&at)));
        }
        for task in entries(&at.join("task")).into_iter().filter(|t| t != pid) {
            let t = at.join("task").join(task.to_string());
            let name = format!("{}{}", read(&t.join("comm")).trim_end(), waits(&t));
            if !threads.contains(&name) {
                threads.push(name);
            }
        }
    }
    (threads, procs)
}

// The directory the records go to: `alive/` beside the event logs.
pub(super) fn dir(world: &World) -> PathBuf {
    let log = log_path_in(&world.root, "", world.root.reader());
    log.parent().unwrap_or(Path::new(".")).join("alive")
}

// The record written, its path; none where it could not be.
fn write(dir: &Path, name: &str, pid: u32, head: &str) -> Option<PathBuf> {
    keep(dir, name, pid, record(Path::new("/proc"), pid, head))
}

// `text` written as a record of `pid` - cut at `CAP`, the directory pruned to `KEEP` - its path; none where it could not be (a
// hung pre-warm build's record, 470 T20, goes here too).
pub(super) fn keep(dir: &Path, name: &str, pid: u32, text: String) -> Option<PathBuf> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = dir.join(format!("{secs}-{name}-{pid}.txt"));
    let text = bounded(text, CAP);
    std::fs::create_dir_all(dir).ok()?;
    std::fs::write(&path, text).ok()?;
    prune(dir, &path, KEEP);
    Some(path)
}

// Drop the oldest files of `dir`, by mtime and then name, until `keep` are left, `kept` (the record just written, never dropped)
// among them; a file another run removes first is skipped (451 T473).
pub(super) fn prune(dir: &Path, kept: &Path, keep: usize) {
    let mut records: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path() != kept)
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    records.sort();
    let over = (records.len() + 1).saturating_sub(keep);
    for (_, path) in records.into_iter().take(over) {
        let _ = std::fs::remove_file(path);
    }
}

// `text` cut to at most `cap` bytes, at a character's edge, with a line saying so.
pub(super) fn bounded(mut text: String, cap: usize) -> String {
    if text.len() > cap {
        let at = (0..=cap)
            .rev()
            .find(|i| text.is_char_boundary(*i))
            .unwrap_or(0);
        let whole = text.len();
        text.truncate(at);
        let _ = writeln!(text, "\n... cut at {at} of {whole} bytes");
    }
    text
}

// libtest's words for its per-test times (451 T470): the pretty format, one `test <name> ... ok <0.367s>` line a test as it ends,
// in place of `-q`'s dots. Not `--format json` (T463's line's words): `answer`, `only::judge` and a red crate's shown output read
// libtest's human stdout, and `split` takes the test lines back out of it. Not `--logfile` beside `-q`: libtest says "`--logfile` is
// deprecated" on stderr on every run (observed 2026-11-27, this crate's built binary). Unstable, so the binary runs under
// `RUSTC_BOOTSTRAP=1`: a built binary only (`side.rs`), never `cargo test`, where that variable in cargo's environment rebuilt
// proc-macro2 and thiserror and all above them, and again on the next run without it (measured 2026-11-27, a scratch crate over
// thiserror 2.0.21, `cargo test --no-run -v`).
pub(super) const TIMES: [&str; 3] = ["-Z", "unstable-options", "--report-time"];

// A binary's stdout without its per-test lines, as `-q` would leave the parts the checks read (the `running` and `test result:`
// lines, a failure's output), and those lines.
pub(super) fn split(stdout: &str) -> (String, Vec<String>) {
    let mut kept = String::new();
    let mut tests = Vec::new();
    for line in stdout.split_inclusive('\n') {
        if line.starts_with("test ") && line.contains(" ... ") {
            tests.push(line.trim_end().to_owned());
        } else {
            kept.push_str(line);
        }
    }
    (kept, tests)
}

// The per-test `lines` (`split`), slowest first (an untimed line, an ignored test, last), put on the end of the record at `at`, cut
// at `CAP`; nothing where the binary printed none (a stand-in, or a binary that never reached its tests).
pub(super) fn times(at: &Path, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let took = |l: &str| -> f64 {
        l.rsplit_once(" <")
            .and_then(|(_, t)| t.strip_suffix("s>")?.parse().ok())
            .unwrap_or(-1.0)
    };
    let mut sorted: Vec<&String> = lines.iter().collect();
    sorted.sort_by(|a, b| took(b).total_cmp(&took(a)));
    let mut out = "=== per-test times, slowest first (libtest --report-time)\n".to_owned();
    for l in sorted {
        let _ = writeln!(out, "{l}");
    }
    let file = std::fs::OpenOptions::new().append(true).open(at);
    let _ = file.and_then(|mut f| std::io::Write::write_all(&mut f, bounded(out, CAP).as_bytes()));
}

// What `root` and every process under it is doing, read from `proc`.
pub(super) fn record(proc: &Path, root: u32, head: &str) -> String {
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let uptime: f64 = read(&proc.join("uptime"))
        .split_whitespace()
        .next()
        .and_then(|u| u.parse().ok())
        .unwrap_or(0.0);
    let loadavg = read(&proc.join("loadavg"));
    let load: Vec<&str> = loadavg.split_whitespace().take(3).collect();
    let mut out = format!("=== {head}: pid {root}, load {}\n", load.join(" "));
    for pid in tree(proc, root) {
        let at = proc.join(pid.to_string());
        let Some((state, ppid, start)) = stat(&read(&at.join("stat"))) else {
            continue;
        };
        let age = uptime - start / TICKS;
        let args: String = read(&at.join("cmdline"))
            .split('\0')
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(ARGS)
            .collect();
        let cwd = std::fs::read_link(at.join("cwd")).unwrap_or_default();
        let signals: Vec<String> = read(&at.join("status"))
            .lines()
            .filter(|l| l.starts_with("SigIgn:") || l.starts_with("SigCgt:"))
            .map(|l| l.replacen(':', "=", 1).split_whitespace().collect())
            .collect();
        let _ = writeln!(
            out,
            "--- pid {pid} ppid {ppid} age {age:.1}s state {state} wchan {}\n    cwd={}\n    args={args}\n    {}",
            read(&at.join("wchan")),
            cwd.display(),
            signals.join(" ")
        );
        for task in entries(&at.join("task")) {
            let t = at.join("task").join(task.to_string());
            let state = stat(&read(&t.join("stat"))).map_or_else(String::new, |s| s.0);
            let _ = writeln!(
                out,
                "    thread {} {state} {}",
                read(&t.join("comm")).trim_end(),
                read(&t.join("wchan"))
            );
        }
    }
    out
}

// The numbered entries of a `/proc` directory, in order.
pub(super) fn entries(dir: &Path) -> Vec<u32> {
    let mut found: Vec<u32> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().parse().ok())
        .collect();
    found.sort_unstable();
    found
}

// `root` and every process under it, `root` first, then by depth.
pub(super) fn tree(proc: &Path, root: u32) -> Vec<u32> {
    let parents: Vec<(u32, u32)> = entries(proc)
        .into_iter()
        .filter_map(|pid| {
            let text = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
            stat(&text).map(|s| (pid, s.1))
        })
        .collect();
    let mut found = vec![root];
    let mut at = 0;
    while let Some(&p) = found.get(at) {
        found.extend(parents.iter().filter(|(_, pp)| *pp == p).map(|(c, _)| *c));
        at += 1;
    }
    found
}

// A `/proc/<pid>/stat` line's state, parent and start time in ticks, read after its name's last `)`: a name holds any character.
pub(super) fn stat(text: &str) -> Option<(String, u32, f64)> {
    let fields: Vec<&str> = text
        .get(text.rfind(')')? + 1..)?
        .split_whitespace()
        .collect();
    let state = (*fields.first()?).to_owned();
    Some((
        state,
        fields.get(1)?.parse().ok()?,
        fields.get(19)?.parse().ok()?,
    ))
}
