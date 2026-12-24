// A run ends when its program exits. `Command::output` returns only when every holder of the pipes has closed them, so a process that a
// test left behind with the program's stdout would hold the run for as long as it lived. Here each pipe is read on a thread of its own
// while the run waits for the program; once it has exited, the readers get `DRAIN` to reach the pipe's end.
//
// A pipe still open after that is cut only where another process holds it (`holders`, read from `/proc`, and found twice, `AGAIN`
// apart): what was read is taken, and the holders are named on stderr under `HELD`, so that the leak is seen and not waited for. Where
// no process holds it, the only writer has exited and the reader is merely late on a loaded machine, so the run waits for the pipe's
// end: a cut there would lose the output's last lines, a test build's last `executable` lines among them. A test run's leak fails its
// crate, and the processes are ended, by the leak pin (`left.rs`), which also finds one that holds no pipe.

use std::fmt::Write as _;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

// How long, after the program's exit, the readers have to reach the pipes' end before the run asks who still holds them. What is left
// then is at most a pipe's buffer each, so this is slack for a loaded machine's scheduling, and every leak costs a run this and `AGAIN`.
// A GUESS knob: a late reader whose pipe no other process holds is waited for, never cut, so the value loses no output.
// PROCESS: `COMPILER_RUNS_SUPERVISED.pipes_drained`
const DRAIN: Duration = Duration::from_millis(250);

// How long after a pipe's holders are first found they are looked for again; a holder is one found both times. `holders` skips a child
// between its fork and its exec, but the kernel names the child's new program a moment before it drops the descriptors it copied, and
// that moment is far shorter than this. A GUESS knob, paid only where a pipe is still held at `DRAIN`.
// PROCESS: `COMPILER_RUNS_SUPERVISED.pipes_drained`
const AGAIN: Duration = Duration::from_millis(50);

// The opening of the line that names a pipe still held after its program exited.
pub(super) const HELD: &str = "rust-checks: HELD";

// One pipe, read to its end on a thread of its own.
pub(super) struct Reader {
    got: Arc<Mutex<Vec<u8>>>,
    ended: mpsc::Receiver<()>,
    inode: u64,
}

impl Reader {
    pub(super) fn start<P: Read + AsRawFd + Send + 'static>(mut pipe: P) -> Reader {
        let inode =
            std::fs::metadata(format!("/proc/self/fd/{}", pipe.as_raw_fd())).map_or(0, |m| m.ino());
        let got = Arc::new(Mutex::new(Vec::new()));
        let (tell, ended) = mpsc::channel();
        let into = Arc::clone(&got);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 8192];
            while let Ok(n @ 1..) = pipe.read(&mut chunk) {
                into.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .extend_from_slice(&chunk[..n]);
            }
            let _ = tell.send(());
        });
        Reader { got, ended, inode }
    }

    // Has the pipe ended by `deadline` (none: wait for its end)? Asked at most once a pipe after its end, which is told once.
    fn ended_by(&self, deadline: Option<Instant>) -> bool {
        let Some(d) = deadline else {
            let _ = self.ended.recv();
            return true;
        };
        !matches!(
            self.ended
                .recv_timeout(d.saturating_duration_since(Instant::now())),
            Err(mpsc::RecvTimeoutError::Timeout)
        )
    }

    // The pipe's text as it is read, shared: a watch reads what a run has said by its bound (`alive.rs`'s `Seen`).
    pub(super) fn seen(&self) -> Arc<Mutex<Vec<u8>>> {
        Arc::clone(&self.got)
    }

    // What the pipe held when asked.
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.got.lock().unwrap_or_else(PoisonError::into_inner))
            .into_owned()
    }
}

// Who holds a pipe still open, asked by the pipes' inodes.
type Holders<'a> = &'a dyn Fn(&[u64]) -> Vec<String>;

// The two pipes' text once the program has exited, and the `HELD` line naming what still holds either, on the end of stderr.
// PROCESS: `COMPILER_RUNS_SUPERVISED.pipes_drained`
pub(super) fn ended(program: &str, out: &Reader, err: &Reader) -> (String, String) {
    let asked = |inodes: &[u64]| holders(Path::new("/proc"), inodes, std::process::id());
    ended_by(program, (out, err), (DRAIN, AGAIN), &asked)
}

// [`ended`], its two waits and who holds a pipe given.
pub(super) fn ended_by(
    program: &str,
    (out, err): (&Reader, &Reader),
    (drain, again): (Duration, Duration),
    holders: Holders<'_>,
) -> (String, String) {
    let deadline = Some(Instant::now() + drain);
    let open: Vec<&Reader> = [out, err]
        .into_iter()
        .filter(|r| !r.ended_by(deadline))
        .collect();
    let first = if open.is_empty() {
        Vec::new()
    } else {
        holders(&[out.inode, err.inode])
    };
    // a holder is one found twice: a spawn's child, caught as its exec has named the new program but not yet dropped its close-on-exec
    // descriptors, no longer holds them at the second look
    let held: Vec<String> = if first.is_empty() {
        first
    } else {
        std::thread::sleep(again);
        holders(&[out.inode, err.inode])
            .into_iter()
            .filter(|h| first.contains(h))
            .collect()
    };
    if held.is_empty() {
        // nothing else holds a pipe still open: its reader is late, never cut
        for r in open {
            r.ended_by(None);
        }
    }
    let (stdout, mut stderr) = (out.text(), err.text());
    if !held.is_empty() {
        let _ = writeln!(
            stderr,
            "{HELD}: {program} exited, but its output is still held by {} - the run read what was there and went on; fix: kill \
             and wait what the test starts (451 T363)",
            held.join(", ")
        );
    }
    (stdout, stderr)
}

// Each process but this one, `me`, with a descriptor on one of the pipes, as `pid N (its command line)`, read from `proc`. A child of this
// process that still runs this process's program is no holder. It is another thread's spawn between its fork and its exec: it copied
// every descriptor here, the pipes' close-on-exec ends among them, and drops them at its exec. Counted as a holder, it would cut a late
// reader's last lines and be named under `HELD`. The run's own child is reaped before `ended` asks, and this program runs no copy of
// itself, so no real holder is skipped.
pub(super) fn holders(proc: &Path, inodes: &[u64], me: u32) -> Vec<String> {
    let wanted: Vec<String> = inodes.iter().map(|i| format!("pipe:[{i}]")).collect();
    let me = me.to_string();
    let program = std::fs::read_link(proc.join(&me).join("exe")).ok();
    let mut found = Vec::new();
    for entry in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        let pid = entry.file_name().to_string_lossy().into_owned();
        let fds = std::fs::read_dir(entry.path().join("fd"))
            .into_iter()
            .flatten()
            .flatten();
        let forking = || {
            std::fs::read_link(entry.path().join("exe")).ok() == program
                && std::fs::read_to_string(entry.path().join("status"))
                    .is_ok_and(|s| s.lines().any(|l| l == format!("PPid:\t{me}")))
        };
        let holds = pid != me
            && pid.bytes().all(|b| b.is_ascii_digit())
            && !forking()
            && fds
                .filter_map(|fd| std::fs::read_link(fd.path()).ok())
                .any(|l| wanted.iter().any(|w| l.as_os_str() == w.as_str()));
        if holds {
            let line = std::fs::read(entry.path().join("cmdline")).unwrap_or_default();
            let words: Vec<String> = line
                .split(|b| *b == 0)
                .filter(|w| !w.is_empty())
                .map(|w| String::from_utf8_lossy(w).into_owned())
                .collect();
            found.push(format!("pid {pid} ({})", words.join(" ")));
        }
    }
    found.sort();
    found
}
