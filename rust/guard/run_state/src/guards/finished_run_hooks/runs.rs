// What runs and who waits: every fact read from `/proc` by pid, never by a pattern over this hook's own command line, which is the
// 2026-07-25 defect (`pgrep -f "make done"` found the searching shell and looped for 10.9 minutes).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use crate::guards::stall_watchdog_hooks::pass::make_targets;
use l7r_base::tool::ask;
pub(crate) use l7r_records::tree::realpath;

static LOOP: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?m:^)(?>.*?\b(until|while)\b).*\bgrep\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});
// A simple assignment, after the text's start, a blank, `;&|(` - or a quote (451 T71): the harness runs every command as
// `eval '<command>'`, so the assignment a command opens with (`B=<dir>; ... | tee -a $B/phases.log`) follows a quote, and unread
// it left `$B` in the target, which then named nothing: T151 part B's call, moved to the background by the harness at 180 s, read
// as no run while it ran (2026-11-18, its agent's wait `bcmk2v816` gone at 207 s quiet; 11 of the 101 traced waits with a background
// writer had that writer's write behind such an assignment, measured 2026-11-21).
static ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r#"(?:^|[\s;&|('"])([A-Za-z_]\w*)=("[^"]*"|'[^']*'|[^\s;&|)]*)"#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});
static VAR: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"\$\{([A-Za-z_]\w*)\}|\$([A-Za-z_]\w*)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});
static WATCHED_PATH: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?:/[\w.-]+)+\.\w+").unwrap_or_else(|e| unreachable!("{e}"))
});

// A redirection or a `tee` into a file, its target the capture (451 T61): `>`, `>>`, `>|`, `&>` and `2>>` all end in the `>` matched
// here; a descriptor's copy (`2>&1`, `>&2`) and a process substitution (`>(...)`) capture nothing; and a run of quotes before the
// target is skipped, since the harness's `eval '...'` writes a quoted path as `'"'"'/a/f'"'"'`.
static INTO: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r#"(?:>>?\|?|\btee\s+(?:-\S+\s+)*)\s*["']*([^\s;&|()<>"']+)"#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A process that only reads - a `tail -f` (the Monitor tool's shape), a `grep` - runs no script: its argument is the file it reads,
// whose text may itself write the file asked about (a run's log echoing its recipe, `... >> sum.txt`), so it is not read as one.
const READERS: &[&str] = &[
    "grep",
    "egrep",
    "fgrep",
    "rg",
    "tail",
    "head",
    "cat",
    "less",
    "more",
    "wc",
    "stat",
    "ls",
    "sleep",
    "inotifywait",
];
// A file larger than this is no script a run was started with (an interpreter's binary, a data file), so it is not read
// (GUESS, a knob: the largest of the repository's own scripts is 48,086 bytes, `scripts/sync-with-main.sh`, measured 2026-11-21
// (`find scripts -name '*.sh' -printf '%s %p\n' | sort -n`), so five times that reads every script a session writes).
const SCRIPT_BYTES: u64 = 256 * 1024;

// Whether a command line, or a script's text, is a waiter: a loop that sleeps on a grep, the shape [`Procs::loops`] counts.
fn waits(text: &str) -> bool {
    text.contains("sleep") && LOOP.is_match(text).unwrap_or(false)
}

// The working tree a path belongs to: its NEAREST enclosing `.git`, so a clone nested under the mirror is its own.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.runs_by_tree`
pub(crate) fn owner(path: &Path) -> Option<PathBuf> {
    let real = realpath(path);
    real.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// What a root run's status is: `tracked`, `builder` and `watched` will wake the session, `unwatched` is the one shape that can go
// unread.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Tracked(String),
    // Held by the harness and started by a builder still running (451 T85): the run wakes the builder, the builder's notice the
    // session. The builder's id, and the run's output.
    Builder(String, String),
    // Held by another session's harness, or launched by another session (451 T171): that session's run, which its own Stop names.
    // The session's id, and the run's output.
    Session(String, String),
    Watched(u32, String),
    Unwatched(String),
}

// Who started a run the harness holds, by its output file (451 T85; read by `super::starter`).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Starter {
    // The session itself, or a call no launch line names yet: the harness wakes the agent in it (feature 246).
    Harness,
    // A builder still running, its id.
    Builder(String),
    // Another session, its id (451 T171).
    Session(String),
    // A builder that has stopped: only a waiter will wake the session for its run.
    Stopped,
}

// A root live make: one none of whose ancestors is a live make.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Root {
    pub pid: u32,
    pub target: String,
    pub status: Status,
}

impl Root {
    // What follows the target on its line: the log, or the waiter and its file.
    pub(crate) fn detail(&self) -> String {
        match &self.status {
            Status::Tracked(d)
            | Status::Unwatched(d)
            | Status::Builder(_, d)
            | Status::Session(_, d) => d.clone(),
            Status::Watched(pid, file) => format!("{pid} {file}"),
        }
    }

    // `judge`'s line.
    pub(crate) fn line(&self) -> String {
        let word = match self.status {
            Status::Tracked(_) => "tracked",
            Status::Builder(..) => "builder",
            Status::Session(..) => "session",
            Status::Watched(..) => "watched",
            Status::Unwatched(_) => "unwatched",
        };
        format!("{} {} {word} {}", self.pid, self.target, self.detail())
    }
}

// The process table: `/proc`, or a test's stand-in, and the pid of this hook.
pub struct Procs {
    pub root: PathBuf,
    pub mine: u32,
}

impl Procs {
    pub(crate) fn pids(&self) -> Vec<u32> {
        let mut out: Vec<u32> = std::fs::read_dir(&self.root)
            .map(|d| {
                d.filter_map(Result::ok)
                    .filter_map(|e| e.file_name().to_string_lossy().parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        out.sort_unstable();
        out
    }

    pub(crate) fn read(&self, pid: u32, name: &str) -> String {
        std::fs::read(self.root.join(pid.to_string()).join(name)).map_or_else(
            |_| String::new(),
            |b| String::from_utf8_lossy(&b).into_owned(),
        )
    }

    pub(crate) fn link(&self, pid: u32, name: &str) -> Option<PathBuf> {
        std::fs::read_link(self.root.join(pid.to_string()).join(name)).ok()
    }

    fn comm(&self, pid: u32) -> String {
        self.read(pid, "comm").trim().to_owned()
    }

    // Whether a process is the harness: named `claude`, or started as `claude ...` (451 T85). A background session's process is
    // named by its executable, `.../claude/versions/2.1.325`, and sets its first argument to `claude bg-spare` (measured
    // 2026-11-21 on this session's own, `/proc/<pid>/comm` and `cmdline`): read by its name alone, no harness was found, and every
    // run its background calls held read as detached - 10 of the session's 24 run-still-going refusals of 00:00-08:00 that day.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.tracked_passes`
    fn harness(&self, pid: u32) -> bool {
        self.comm(pid) == "claude"
            || self
                .read(pid, "cmdline")
                .split(['\0', ' '])
                .next()
                .is_some_and(|a| Path::new(a).file_name().is_some_and(|n| n == "claude"))
    }

    // A RUN THAT ENDED WHILE IT WAS READ IS NO RUN (451 T171): its `stat` gone, or a zombie's (`Z`). Asked after its status, since a
    // run gone before its ancestors are read has none, reads as a root with no output and was refused as unwatched - `make quick` and
    // its `make _quick`, both listed `output in (no file)` at 05:45:17 on 2026-11-23, 3 s after quick's Phase line ended (05:45:14.5).
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.runs_by_tree`
    fn gone(&self, pid: u32) -> bool {
        let stat = self.read(pid, "stat");
        stat.rsplit_once(") ")
            .is_none_or(|(_, rest)| rest.starts_with('Z'))
    }

    fn ppid(&self, pid: u32) -> u32 {
        let stat = self.read(pid, "stat");
        stat.rsplit_once(") ")
            .and_then(|(_, r)| r.split_whitespace().nth(1))
            .and_then(|p| p.parse().ok())
            .unwrap_or(0)
    }

    // A process's parent, grandparent, ... up to init.
    fn ancestors(&self, pid: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let mut q = self.ppid(pid);
        while q > 1 {
            out.push(q);
            q = self.ppid(q);
        }
        out
    }

    fn stdout_of(&self, pid: u32) -> String {
        self.link(pid, "fd/1")
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    fn cwd_of(&self, pid: u32) -> PathBuf {
        self.link(pid, "cwd").unwrap_or_else(|| PathBuf::from("/"))
    }

    fn cmdline(&self, pid: u32) -> String {
        self.read(pid, "cmdline").replace('\0', " ")
    }

    // Whether a live make's cwd lies in this clone, by its NEAREST enclosing tree.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.runs_by_tree`
    fn belongs(&self, pid: u32, clone: &Path) -> bool {
        self.link(pid, "cwd")
            .is_some_and(|c| owner(&c).as_deref() == Some(clone))
    }

    // Each live make run whose cwd is inside the clone: its pid and its target, the first bare word after the make binary.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.runs_by_tree`
    pub(crate) fn live_runs(&self, clone: &Path) -> BTreeMap<u32, String> {
        let clone = realpath(clone);
        self.pids()
            .into_iter()
            .filter(|p| {
                matches!(self.comm(*p).as_str(), "make" | "gmake") && self.belongs(*p, &clone)
            })
            .map(|p| {
                // its first target past its flags and a valued flag's value (470 T29: `make -C <clone> -s lane-wait` read as `<clone>`)
                let argv: Vec<String> = self
                    .read(p, "cmdline")
                    .split('\0')
                    .skip(1)
                    .map(str::to_owned)
                    .collect();
                let target = make_targets(&argv)
                    .first()
                    .copied()
                    .unwrap_or("make")
                    .to_owned();
                (p, target)
            })
            .collect()
    }

    // Every file-watching loop outside this hook's own tree, and the files it names.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.watched_passes`
    fn loops(&self) -> Vec<(u32, BTreeSet<PathBuf>)> {
        let mut tree = self.ancestors(self.mine);
        tree.push(self.mine);
        self.pids()
            .into_iter()
            .filter(|p| !tree.contains(p))
            .filter_map(|p| {
                let cmd = self.cmdline(p);
                (cmd.contains("sleep") && LOOP.is_match(&cmd).unwrap_or(false))
                    .then(|| (p, files_named(&cmd, &self.cwd_of(p))))
            })
            .collect()
    }

    // One [`Root`] per root live make, answered from the kernel by pid (feature 246): an ancestor that is the harness wakes the
    // session at exit; a loop naming the file the make writes is a waiter; neither is the run that can go unread. Every run the
    // harness holds is its own: the command line's `judge` has no transcript to read a builder in.
    pub(crate) fn judge_runs(&self, clone: &Path) -> Vec<Root> {
        self.judge_runs_by(clone, &|_| Starter::Harness)
    }

    // [`Self::judge_runs`], a run the harness holds asked of `starter` by its output file (451 T85): a run a still-running builder
    // started waits on the builder, and one a stopped builder started is judged as a detached run - watched or unwatched.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.once_per_root`
    pub(crate) fn judge_runs_by(
        &self,
        clone: &Path,
        starter: &dyn Fn(&str) -> Starter,
    ) -> Vec<Root> {
        let live = self.live_runs(clone);
        let loops = self.loops();
        let mut out = Vec::new();
        for (&pid, target) in &live {
            let anc = self.ancestors(pid);
            if anc.iter().any(|a| live.contains_key(a)) {
                continue; // a phase child: its root speaks for it
            }
            if self.runners(&anc) {
                continue; // the lane runner's own run (477 T461)
            }
            let status = self.status(pid, &anc, &loops, starter);
            if self.gone(pid) {
                continue;
            }
            out.push(Root {
                pid,
                target: target.clone(),
                status,
            });
        }
        out
    }

    // THE LANE RUNNER'S RUN IS NOT THE SESSION'S (477 T461): whether a make's ancestry `anc`, read up to its nearest harness, holds
    // a lane runner (`l7r-gate lane --work`, the lane's or the correctness tier's). The runner, detached to init, runs `make
    // builder-brief` in the coordinator's tree for each run-list task (477 T416); with no harness above it that make read as the
    // session's unwatched run and refused the coordinator's Stop at each brief (2026-12-13, pids 3825500, 3441702). A harness
    // nearer than the runner - a headless builder the runner started - holds its own runs, judged as before.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.runner_set_aside`
    fn runners(&self, anc: &[u32]) -> bool {
        anc.iter()
            .copied()
            .take_while(|a| !self.harness(*a))
            .any(|a| {
                let line = self.read(a, "cmdline");
                let argv: Vec<&str> = line.split('\0').filter(|w| !w.is_empty()).collect();
                crate::guards::builder_pool_hooks::runner::is_runner(&argv)
            })
    }

    // PROCESS: `LIVE_RUN_NOT_ABANDONED.tracked_passes`
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.watched_passes`
    fn status(
        &self,
        pid: u32,
        anc: &[u32],
        loops: &[(u32, BTreeSet<PathBuf>)],
        starter: &dyn Fn(&str) -> Starter,
    ) -> Status {
        let harness = anc.iter().copied().find(|a| self.harness(*a));
        let held = harness.map_or_else(
            || self.task_shell(anc),
            |tracked| {
                let shell = anc.iter().copied().find(|a| self.ppid(*a) == tracked);
                Some(shell.map_or_else(|| "the harness".to_owned(), |s| self.stdout_of(s)))
            },
        );
        if let Some(out) = held {
            match starter(&out) {
                Starter::Harness => return Status::Tracked(out),
                Starter::Builder(agent) => return Status::Builder(agent, out),
                Starter::Session(sid) => return Status::Session(sid, out),
                Starter::Stopped => {} // nothing wakes the session for it but a waiter
            }
        }
        let log = self.stdout_of(pid);
        let mut files = BTreeSet::new();
        add_file(&mut files, &log);
        for a in anc.iter().copied().take_while(|a| Some(*a) != harness) {
            add_file(&mut files, &self.stdout_of(a));
            files.extend(files_named(&self.cmdline(a), &self.cwd_of(a)));
        }
        for (waiter, named) in loops {
            if let Some(hit) = files.intersection(named).next() {
                return Status::Watched(*waiter, hit.to_string_lossy().into_owned());
            }
        }
        Status::Unwatched(if log.is_empty() {
            "(no file)".to_owned()
        } else {
            log
        })
    }

    // A BACKGROUND TASK'S SHELL HANDED TO INIT IS STILL THE HARNESS'S (499 T64): the output of the outermost ancestor in `anc` whose
    // standard output is a harness task's (`<session>/tasks/<id>.output`), or None. The harness daemon's background shell is its own
    // session leader with init for its parent (measured 2026-12-20 on the coordinator's stand-in dispatcher: `bash -c` pid 1284277,
    // ppid 1, fd 1 `.../dee7e504-.../tasks/bbpb61m07.output`, running `key-dispatch.sh`), so no `claude` stood above the `make
    // builder-brief` it ran every 120 s, and each read as an unwatched run: 17 run-still-going refusals of `make builder-brief` from
    // 22:14Z that day to 00:54Z the next (the guard log). Its end still wakes the session, so its runs are asked of their starter as a
    // held shell's are.
    // PROCESS: `LIVE_RUN_NOT_ABANDONED.tracked_passes`
    fn task_shell(&self, anc: &[u32]) -> Option<String> {
        anc.iter()
            .rev()
            .map(|a| self.stdout_of(*a))
            .find(|out| super::task_id(out).is_some())
    }

    // WHO RUNS A QUIET FILE (feature 451 T61): the first live process outside this one's own ancestry that WRITES `file` - a
    // redirection or a `tee` into it on its command line, or in the text of a script it was started with - as `<pid> <how>`, or
    // None. A run that appends a line between its steps (`for c in a b; do make $c > $c.log; echo "$c rc=$?" >> sum.txt; done`)
    // holds the summary open only for each echo, so nothing holds it between steps and it ages unwritten while the run goes on:
    // `writer-alive.sh` called it gone (2026-11-21, T55's builder: `until grep -q ^total seq.times` ended at 55 s, exit 3, while its
    // run ran; 8 of the 11 firings whose wait's output was still on disk were followed by a write to the file). The run's process is
    // what it asks, never the file's growth. A waiter, with its children (its `grep`), names the file and is set aside; a reader -
    // the Monitor tool's `tail -f f | grep`, a file-test wait `until [ -s f ]` - names it too, inside the harness's `bash -c` wrapper,
    // so naming is no proof: counted, each held a dead run's wait to its 90-minute ceiling. Only a write is.
    // PROCESS: `WAIT_BOUNDED_BY_PRODUCER.writer_alive`
    pub(crate) fn runner_of(&self, file: &Path) -> Option<String> {
        let file = realpath(file);
        let mut skip: BTreeSet<u32> = self.ancestors(self.mine).into_iter().collect();
        skip.insert(self.mine);
        let pids = self.pids();
        let parent: HashMap<u32, u32> = pids.iter().map(|p| (*p, self.ppid(*p))).collect();
        let waiter: BTreeSet<u32> = pids
            .iter()
            .copied()
            .filter(|p| waits(&self.cmdline(*p)))
            .collect();
        let under_a_waiter = |p: u32| {
            let mut q = p;
            // bounded: a stand-in table can loop where the kernel's cannot
            for _ in 0..64 {
                if waiter.contains(&q) {
                    return true;
                }
                match parent.get(&q) {
                    Some(&up) if up > 1 => q = up,
                    _ => return false,
                }
            }
            false
        };
        for p in pids {
            if skip.contains(&p) || under_a_waiter(p) || READERS.contains(&self.comm(p).as_str()) {
                continue;
            }
            let cwd = self.cwd_of(p);
            if written(&self.cmdline(p), &cwd).contains(&file) {
                return Some(format!("{p} writes it"));
            }
            for arg in self.read(p, "cmdline").split('\0').skip(1) {
                let script = realpath(&cwd.join(arg));
                if !std::fs::metadata(&script).is_ok_and(|m| m.is_file() && m.len() <= SCRIPT_BYTES)
                {
                    continue;
                }
                let text = std::fs::read_to_string(&script).unwrap_or_default();
                if !waits(&text) && written(&text, &cwd).contains(&file) {
                    return Some(format!("{p} runs {} which writes it", script.display()));
                }
            }
        }
        None
    }

    // THE SHELL WRITING A BACKGROUND TASK'S OUTPUT (464 T83): the live process whose standard output or error is `file` and whose
    // parent's is not - the harness's `bash -c` that a background Bash call runs in, its children (`make`, `cargo`) writing the same
    // file under it - or None once every writer has ended. The harness holds no such descriptor itself (measured 2026-11-29 on a
    // session's own background call: its shell, `timeout` and `tail` held fd 1 and 2, the `claude` process none).
    #[must_use]
    pub fn output_writer(&self, file: &Path) -> Option<u32> {
        let holds_file = |p: u32| {
            ["fd/1", "fd/2"]
                .iter()
                .any(|fd| self.link(p, fd).as_deref() == Some(file))
        };
        let writers: BTreeSet<u32> = self
            .pids()
            .into_iter()
            .filter(|p| holds_file(*p) && !self.gone(*p))
            .collect();
        writers
            .iter()
            .copied()
            .find(|p| !writers.contains(&self.ppid(*p)))
    }

    // `pid` and every live process under it, children before parents: what ends a run whole (489 T78).
    #[must_use]
    pub fn tree(&self, pid: u32) -> Vec<u32> {
        let all: Vec<(u32, u32)> = self
            .pids()
            .into_iter()
            .filter(|p| !self.gone(*p))
            .map(|p| (p, self.ppid(p)))
            .collect();
        let mut out = vec![pid];
        let mut i = 0;
        while let Some(&at) = out.get(i) {
            out.extend(all.iter().filter(|(_, up)| *up == at).map(|(p, _)| *p));
            i += 1;
        }
        out.reverse();
        out
    }

    // The live processes, not this one nor its ancestors, whose command line holds `fragment` (451 T193: a Monitor told by its
    // command, its stream a pipe).
    pub(crate) fn running(&self, fragment: &str) -> Vec<u32> {
        let mut skip = self.ancestors(self.mine);
        skip.push(self.mine);
        self.pids()
            .into_iter()
            .filter(|p| !skip.contains(p) && !self.gone(*p) && self.cmdline(*p).contains(fragment))
            .collect()
    }

    // `<pid> <file>` per waiter loop whose producer is dead, this clone's alone when one is named. A waiter is a loop watching a file;
    // when the thing writing that file dies, the loop spins for ever (the GM found three in their status line, eight hours old).
    // PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
    pub(crate) fn stale_waiters(&self, tree: &Path, clone: Option<&Path>) -> Vec<String> {
        let clone = clone.map(realpath);
        let mut ancestry = self.ancestors(self.mine);
        ancestry.push(self.mine);
        let alive = tree.join("scripts/hooks/lib/writer-alive.sh");
        let mut out = Vec::new();
        for p in self.pids().into_iter().filter(|p| !ancestry.contains(p)) {
            let cmd = self.cmdline(p);
            if !(cmd.contains("sleep") && LOOP.is_match(&cmd).unwrap_or(false))
                || clone.as_ref().is_some_and(|c| !self.belongs(p, c))
            {
                continue;
            }
            let mut seen = BTreeSet::new();
            for found in WATCHED_PATH
                .find_iter(&cmd)
                .map_while(Result::ok)
                .map(|m| m.as_str().to_owned())
            {
                let f = Path::new(&found);
                if !seen.insert(found.clone())
                    || !f.exists()
                    || found.contains("/shell-snapshots/")
                    || runnable(f)
                {
                    continue; // the harness's snapshot is first on every Bash line, and a script is run, never watched
                }
                if !ask(
                    Path::new("/"),
                    "bash",
                    &[&alive.to_string_lossy(), &found],
                    "",
                )
                .ok()
                {
                    out.push(format!("{p} {found}"));
                    break;
                }
            }
        }
        out
    }
}

fn runnable(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn add_file(files: &mut BTreeSet<PathBuf>, path: &str) {
    if path.starts_with('/') && Path::new(path).is_file() {
        files.insert(realpath(Path::new(path)));
    }
}

// `$X`/`${X}` replaced by what `env` holds, an unknown left as it is.
fn expand(text: &str, env: &HashMap<String, String>) -> String {
    VAR.replace_all(text, |c: &Captures| {
        let name = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
        env.get(name).cloned().unwrap_or_else(|| c[0].to_owned())
    })
    .into_owned()
}

// A command line's text with its simple assignments (`S=/a; L=$S/b.log`) expanded into their uses, three rounds deep, so an
// assignment built from another resolves; an unknown is left as it is.
fn expanded(cmd: &str) -> String {
    let mut env: HashMap<String, String> = ASSIGN
        .captures_iter(cmd)
        .map_while(Result::ok)
        .map(|c| {
            (
                c[1].to_owned(),
                c[2].trim_matches(|q| q == '"' || q == '\'').to_owned(),
            )
        })
        .collect();
    let mut text = cmd.to_owned();
    for _ in 0..3 {
        text = expand(&text, &env);
        env = env
            .iter()
            .map(|(k, v)| (k.clone(), expand(v, &env)))
            .collect();
    }
    text
}

// WHAT A COMMAND LINE NAMES, AS FILES (feature 295 item 1): its simple assignments expanded into their uses, a relative path resolved
// against the process's cwd, only files counted - a log, written or yet to be, never a directory or an executable. A bare name with
// no `/` (495 T49: `until grep -q done gate.log`) is read from the cwd too, where [`bare_file`] takes it for a file.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.watched_passes`
pub(crate) fn files_named(cmd: &str, base: &Path) -> BTreeSet<PathBuf> {
    let text = expanded(cmd);
    let placed = in_file_position(&text);
    let mut out = BTreeSet::new();
    let split = |c: char| c.is_whitespace() || ";&|()<>\"'=".contains(c);
    for tok in text
        .split(split)
        .filter(|t| !t.is_empty() && !t.contains('$'))
    {
        let path = realpath(&base.join(tok));
        let named = tok.contains('/') || placed.contains(tok) || bare_file(tok, &path);
        if named && !path.is_dir() && !runnable(&path) && path.parent().is_some_and(Path::is_dir) {
            out.insert(path);
        }
    }
    out
}

// Whether a bare word of a command line (no `/`) names a file at `path`, its cwd's, wherever it stands: one there already, or a
// dotted name with a letter (`gate.log`) that may be written yet. A loop's own words (`until`, `done`), a flag (`-q`) and a number
// (`0.5`) name none; an undotted name not yet written counts by its place alone ([`in_file_position`]).
fn bare_file(tok: &str, path: &Path) -> bool {
    !tok.starts_with('-')
        && (path.is_file() || (tok.contains('.') && tok.chars().any(|c| c.is_ascii_alphabetic())))
}

// The commands whose words past their flags are files read (a grep's after its pattern), for [`in_file_position`].
const FILE_READERS: &[&str] = &[
    "grep", "egrep", "fgrep", "tail", "head", "cat", "less", "more", "wc",
];
// The words that may stand before a command in a loop or the harness's wrapping, skipped to reach it.
const LEADERS: &[&str] = &[
    "eval", "until", "while", "do", "then", "else", "if", "!", "time",
];

// The words of an expanded command line that stand where a file does (495 T49), written yet or not: each redirection's and `tee`'s
// target ([`INTO`]) and each [`FILE_READERS`] command's file arguments - `out` in `until grep -q x out` or `make gate > out`.
fn in_file_position(text: &str) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = INTO
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    for segment in text.split(|c: char| c == '\n' || ";&|()<>".contains(c)) {
        out.extend(read_by(segment));
    }
    out
}

// The files one simple command reads, where its command is one of [`FILE_READERS`]: its words past the [`LEADERS`], less flags and
// numbers (a `-n 3`'s count), and a grep's first such word, its pattern - a quoted pattern taken whole across its blanks.
fn read_by(segment: &str) -> Vec<String> {
    let unquoted = |w: &str| w.trim_matches(|c| c == '"' || c == '\'').to_owned();
    let mut words = segment
        .split_whitespace()
        .skip_while(|w| LEADERS.contains(&unquoted(w).as_str()));
    let Some(command) = words.next().map(unquoted) else {
        return Vec::new();
    };
    let name = command.rsplit('/').next().unwrap_or_default();
    if !FILE_READERS.contains(&name) {
        return Vec::new();
    }
    let args: Vec<String> = quoted_whole(words)
        .into_iter()
        .filter(|w| !w.starts_with('-') && !w.chars().all(|c| c.is_ascii_digit()))
        .collect();
    let pattern = usize::from(name.ends_with("grep"));
    args.into_iter()
        .skip(pattern)
        .map(|w| unquoted(&w))
        .collect()
}

// A command's words with a quoted one that holds blanks (`"pointers rc="`) joined back into one.
fn quoted_whole<'a>(words: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open: Option<char> = None;
    for w in words {
        match (open, out.last_mut()) {
            (Some(q), Some(last)) => {
                last.push(' ');
                last.push_str(w);
                if w.ends_with(q) {
                    open = None;
                }
            }
            _ => {
                let first = w.chars().next().filter(|c| *c == '"' || *c == '\'');
                open = first.filter(|q| w.len() == 1 || !w.ends_with(*q));
                out.push(w.to_owned());
            }
        }
    }
    out
}

// WHAT A COMMAND LINE, OR A SCRIPT'S TEXT, WRITES (451 T61): the target of each redirection or `tee` ([`INTO`]), its simple
// assignments expanded first, a relative target resolved against `base`; a target still holding a `$` (a loop's variable, a
// substitution) names no file.
pub(crate) fn written(text: &str, base: &Path) -> BTreeSet<PathBuf> {
    INTO.captures_iter(&expanded(text))
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .filter(|t| !t.contains('$'))
        .map(|t| realpath(&base.join(t)))
        .collect()
}

#[cfg(test)]
mod tests;
