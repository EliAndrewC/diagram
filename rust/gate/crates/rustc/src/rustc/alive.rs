// A slow test run, caught while it runs, since a slow run seldom repeats when it is looked for afterward. A watched run - a crate's
// test binary run directly (`side.rs`), its `cargo test` (`tested`) or its coverage run's (`cover.rs`) - starts a thread beside its
// `wait`. Once the program has run past `AFTER`, the thread writes once what that program and every process under it is doing, read
// from `/proc`: each process's pid, parent, age, state, wait channel, working directory, command line, and ignored and caught signals
// (`SigIgn`, `SigCgt`, which show a TERM that may never land), and each of its threads' name, state and wait channel. libtest names a
// test's thread after the test, but the kernel cuts the name to 15 characters. The file goes beside the event logs, in `alive/`, and
// the run's `test` Phase line names it (`"alive"`); each record written prunes the directory to its newest `KEEP`. The run is never
// signaled, polled or waited on for the record: a run inside its bound joins a thread that ended when the run did.
//
// The ceiling: a test that never ends would otherwise hold a gate for hours, since the record alone ends nothing. So a run past
// `CEILING` is recorded once more and killed, the program and every process under it, by `SIGKILL`, the tree read from `/proc` at that
// instant. The run is red, and its last stderr line names the ceiling, the tests and test threads still running, the processes and the
// record. The tree is killed, and not a process group of the run's own, because the run shares the gate's group, which
// `make land-stop`'s TERM reaches: in a group of its own, a stopped landing's test binary would run on. A process that left the tree
// before the kill is the leak pin's (`left.rs`), which ends whatever holds the run's `TMPDIR`.

mod unended;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use karo_text::layout::log_path_in;

use super::{shown, World};

// How long a test program runs before it is recorded: a GUESS knob. The honest runs of the crate this was made for took at most about
// 12 seconds and its slow ones a minute or more, so 30 s lies between them; a run caught that late still shows what it waits on. A
// loaded run of a large crate may pass it too, and is recorded as well.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const AFTER: Duration = Duration::from_secs(30);

// The variable that moves `AFTER`, in milliseconds (a test's short bound).
const KNOB: &str = "KARO_RUST_ALIVE_MS";

// How long a test program runs before it is killed and read red: a GUESS knob. The slowest honest run of a crate's tests took about 12.6
// minutes, all its binaries together, so 15 is about 1.2 times the slowest honest crate, and one program's run is shorter still.
// PROCESS: `COMPILER_RUNS_SUPERVISED.overlong_run_killed`
const CEILING: Duration = Duration::from_secs(15 * 60);

// The variable that moves `CEILING`, in milliseconds (a test's short ceiling).
const CEILING_KNOB: &str = "KARO_RUST_CEILING_MS";

// The variable by which a test names a file that a watch's record waits for (test builds only, see `opened`).
#[cfg(test)]
pub(super) const GATE_KNOB: &str = "KARO_RUST_ALIVE_GATE";

// SIGKILL: a run past its ceiling is ended outright.
const SIGKILL: i32 = 9;

// A record's most bytes: a GUESS knob. A test binary's threads are about a line each, so this holds a run of hundreds of processes.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const CAP: usize = 64 * 1024;

// The most records the directory keeps, the one just written among them: a GUESS knob. A record is little more than twice `CAP` at most,
// its per-test times included, so the directory stays under about 7 MiB. On a day of many slow runs the oldest go first, and 50
// can span only hours.
// PROCESS: `COMPILER_RUNS_SUPERVISED.slow_runs_recorded`
const KEEP: usize = 50;

// The most characters of a command line in the record.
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

// Whether a test's gate file is there before its run ends, looked for every 10 ms; with no gate named, it is open. A test that wants the
// record to hold the program's child cannot rely on a clock: the record is written once, at its bound, and on a loaded machine no
// bound is sure to be long enough for the stand-in to have started its child. So the stand-in makes the gate once its child runs, and
// the record is read only then. In test builds only: a real run's record is never held.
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

// The opening of the line that names a run past its bound in the check's own output, written at the bound on the end of the run's
// stderr. `rustc.rs`'s `ended` shows it on a green crate too, since a record in `alive/` alone is seen by nobody who reads the run.
//
// The line names in full the tests still running. It gives each thread's kernel wait channel, beside the processes under the binary,
// each with its own: `pipe_read` waits for a child's output, `do_wait` for a child's end, `futex_wait_queue` for a lock or a channel,
// `hrtimer_nanosleep` is a sleep. A stack would say more, but this container refuses ptrace, and `/proc/<tid>/syscall` and
// `/proc/<pid>/stack` with it. Once a built binary's run has ended, `slowest` adds a second line with its slowest tests.
pub(super) const SLOW: &str = "rust-checks: SLOW";

// The `SLOW` lines of a run's `stderr`, each ended by its newline; none for a run inside its bound.
pub(super) fn slow_lines(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|l| l.starts_with(SLOW))
        .flat_map(|l| [l, "\n"])
        .collect()
}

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

// The run of `root` killed at its `ceiling`, every process under it read from `proc` first: the red line naming the tests and test
// threads still running, the processes and the `record`.
fn killed(
    proc: &Path,
    (root, program, said): Run,
    ceiling: Duration,
    record: Option<&Path>,
) -> String {
    let pids = tree(proc, root);
    let (threads, procs) = running(proc, &pids);
    // the tests by their full names, read before the kill ends the programs that list them
    let tests = unended::unended(proc, &pids, program, said);
    for pid in &pids {
        // the run's own program, or one under it this instant; `karo_os::signal` never sends to pid 0 or 1
        karo_os::signal::send(karo_os::signal::Target::Process(*pid), SIGKILL);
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

// The test threads of `pids` read from `proc`, which are every thread but a process's first (libtest names each after its test), each
// once; and each process as `<pid> <command line>`, cut at 80 characters. Each has the kernel wait it stands in, ` in <wchan>`, where
// it stands in one.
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
            // the newlines of a `sh -c` script, if kept, would cut the one line that names it
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(80)
            .collect();
        // one gone since the tree was read, or a zombie, has no command line and nothing to say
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

// `text` written as a record of `pid`, cut at `CAP`, and the directory pruned to `KEEP`: its path, none where it could not be written.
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

// Drops the oldest files of `dir`, by mtime and then name, until `keep` are left, `kept` (the record just written, never dropped)
// among them. A file that another run removes first is skipped.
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

// libtest's words for its per-test times: the pretty format, one `test <name> ... ok <0.367s>` line a test as it ends, in place of
// `-q`'s dots. It is not `--format json`, because `test_line`, `only::judge` and a red crate's shown output read libtest's human
// stdout, and `split` takes the test lines back out of it. It is not `--logfile` beside `-q`, because libtest says on stderr, on
// every run, that `--logfile` is deprecated.
//
// The words are unstable, so the binary runs under `RUSTC_BOOTSTRAP=1`. That is for a built binary only (`side.rs`), never for
// `cargo test`: in cargo's environment the variable makes it rebuild some outside crates and all above them, and rebuild them
// again on the next run without it.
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
