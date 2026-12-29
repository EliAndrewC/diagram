// The dispatch tests' stand: a repository, the processes the runner starts and the shells it asks, all described in memory, so that a
// test starts no program and waits on no clock.
//
// - The repository is `karo_gate_task_tree::told`'s: git's answers are values.
// - A script (a stub written by [`script`], or the words after `sh -c`) is read by [`sh::Sh`], which knows the few commands these
//   fixtures use and stops the test at any other.
// - An agent `dispatch::start_with` would start is run by the same reader to its first `sleep` or `wait`, its output already in its
//   file when the start returns. One that blocks there stands in a `/proc` of the test's own ([`Stand::proc`]) until it is signalled
//   or [`Stand::end`]s; one that does not has ended.
// - A signal reaches the described processes alone. Their ids are past the kernel's largest (`pid_max`, at most 4,194,304), so none
//   could be a real process's.
//
// A stand answers on the thread that made it, and on one that calls what [`Stand::sharing`] gives. `stand/tests.rs` asks the real `sh`
// the same scripts and compares every answer.

use std::cell::RefCell;
use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use karo_gate_task_tree::told::{self, Told};
use karo_os::signal::{Target, SIGKILL};
use karo_os::spawn::{answering, Answers};
use karo_os::tempdir::TempDir;

pub mod sh;

// The first described process id, past the kernel's largest.
// PROCESS: NONE - a test's fixture
const FIRST: u32 = 4_200_000;
static NEXT: AtomicU32 = AtomicU32::new(FIRST);

// A described process, its files under the stand's `/proc` while it stands here.
struct Process {
    pid: u32,
    parent: u32,
    group: u32,
    // only a KILL ends it
    deaf: bool,
    // it stands only while a process under it does
    waits: bool,
}

// The described processes of one stand.
struct Table {
    dir: TempDir,
    all: Vec<Process>,
}

type Shared = Arc<Mutex<Table>>;

std::thread_local! {
    static IN_FORCE: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

fn held(t: &Shared) -> MutexGuard<'_, Table> {
    t.lock().unwrap_or_else(PoisonError::into_inner)
}

fn in_force() -> Option<Shared> {
    IN_FORCE.with(|s| s.borrow().clone())
}

impl Table {
    fn at(&self, pid: u32) -> PathBuf {
        self.dir.path().join(pid.to_string())
    }

    fn add(&mut self, p: Process, sh: &sh::Sh, argv: &[String]) {
        let at = self.at(p.pid);
        std::fs::create_dir_all(&at).unwrap();
        // the fields after the state: parent, group, session, then up to the 22nd, the start in ticks since the boot
        let ticks = (karo_os::iso::now() - BOOTED) * 100.0;
        let zeros = "0 ".repeat(15);
        let stat = format!(
            "{} (described) S {} {} {} {zeros}{ticks:.0} 0\n",
            p.pid, p.parent, p.group, p.group
        );
        std::fs::write(at.join("stat"), stat).unwrap();
        let env = sh.env.iter().map(|(k, v)| format!("{k}={v}\0"));
        std::fs::write(at.join("environ"), env.collect::<String>()).unwrap();
        let words = argv.iter().map(|a| format!("{a}\0"));
        std::fs::write(at.join("cmdline"), words.collect::<String>()).unwrap();
        std::os::unix::fs::symlink(&sh.cwd, at.join("cwd")).unwrap();
        self.all.push(p);
    }

    // Ends each process `ends` names, then each that waited on one of them.
    fn end(&mut self, ends: &dyn Fn(&Process) -> bool) {
        let gone: Vec<u32> = self.all.iter().filter(|p| ends(p)).map(|p| p.pid).collect();
        if gone.is_empty() {
            return;
        }
        for p in &gone {
            std::fs::remove_dir_all(self.at(*p)).unwrap();
        }
        self.all.retain(|p| !gone.contains(&p.pid));
        let parents: Vec<u32> = self.all.iter().map(|p| p.parent).collect();
        self.end(&|p| p.waits && !parents.contains(&p.pid));
    }
}

// The described host's boot, in epoch seconds: before any test's processes.
// PROCESS: NONE - a test's fixture
const BOOTED: f64 = 1_700_000_000.0;

// The described `/proc` in force on this thread; none where the kernel's is read.
pub fn proc() -> Option<PathBuf> {
    in_force().map(|t| held(&t).dir.path().to_path_buf())
}

// Whether a stand is in force and so took the signal `sig` for its own processes among `targets`.
pub fn signalled(targets: &[Target], sig: i32) -> bool {
    let Some(t) = in_force() else { return false };
    held(&t).end(&|p| {
        let named = targets.iter().any(|t| match t {
            Target::Group(g) => *g == p.group,
            Target::Process(one) => *one == p.pid,
        });
        named && (sig == SIGKILL || !p.deaf)
    });
    true
}

// The agent `command`, its output file `out` and its prompt already made, begun in the stand in force: its process id, or the error of
// a program or a directory that is not there; none where no stand is in force and it is to be started.
pub fn launched(command: &Command, out: &Path) -> Option<io::Result<u32>> {
    let table = in_force()?;
    let input = std::fs::read_to_string(super::prompt_of(out)).unwrap_or_default();
    Some(begun(&table, command, input).map(|(pid, sh)| {
        std::fs::write(out, &sh.out).unwrap();
        std::fs::write(super::stderr_of(out), &sh.err).unwrap();
        pid
    }))
}

// `command`, `input` its standard input, run in `table` to its end or its first wait, a group of its own; its id and its reader.
fn begun(table: &Shared, command: &Command, input: String) -> io::Result<(u32, sh::Sh)> {
    let mut sh = sh::Sh::of(command)?;
    sh.input = input;
    sh.agent = true;
    sh.run_program();
    Ok((stands(table, &sh), sh))
}

// The process id of what `sh` ran: standing in `table` with its children where it is blocked, ended where not.
fn stands(table: &Shared, sh: &sh::Sh) -> u32 {
    let pid = NEXT.fetch_add(1, Ordering::Relaxed);
    let Some(argv) = &sh.blocked else { return pid };
    let mut t = held(table);
    let process = |one, parent, waits| Process {
        pid: one,
        parent,
        group: pid,
        deaf: sh.deaf,
        waits,
    };
    t.add(process(pid, 1, !sh.children.is_empty()), sh, argv);
    for argv in &sh.children {
        let child = NEXT.fetch_add(1, Ordering::Relaxed);
        t.add(process(child, pid, false), sh, argv);
    }
    pid
}

// The stand in force on this thread, its scratch directory with it; dropped, programs are started again.
pub struct Stand {
    table: Shared,
    was: Was,
    told: Told,
}

impl std::ops::Deref for Stand {
    type Target = Told;
    fn deref(&self) -> &Told {
        &self.told
    }
}

impl Drop for Stand {
    fn drop(&mut self) {
        let (table, answers) = std::mem::take(&mut self.was);
        IN_FORCE.with(|s| s.replace(table));
        answering(answers);
    }
}

// The answers of the scripts and shells, then `inner`'s, the repository's.
fn answers(inner: Option<Rc<Answers>>) -> Rc<Answers> {
    Rc::new(move |cmd: &Command, input: &str| {
        let shell = ["sh", "bash"].iter().any(|s| cmd.get_program() == *s);
        if !shell && !cmd.get_program().to_string_lossy().starts_with('/') {
            return inner.as_ref().and_then(|a| a(cmd, input));
        }
        // a program that is not there is started all the same, for the system's own error
        let mut sh = sh::Sh::of(cmd).ok()?;
        input.clone_into(&mut sh.input);
        sh.run_program();
        Some(Output {
            status: ExitStatus::from_raw(sh.status << 8),
            stdout: sh.out.into_bytes(),
            stderr: sh.err.into_bytes(),
        })
    })
}

// What `program args` run in `dir` answers in the stand in force; none where none is in force and it is to be started.
pub fn asked(dir: &Path, program: &str, args: &[&str]) -> Option<karo_os::tool::Said> {
    in_force()?;
    let mut sh = sh::Sh::of(Command::new(program).args(args).current_dir(dir)).unwrap();
    sh.run_program();
    let text = |t: &str| t.trim_end_matches('\n').to_owned();
    Some(karo_os::tool::Said {
        code: sh.status,
        out: text(&sh.out),
        err: text(&sh.err),
    })
}

impl Stand {
    // The described `/proc`.
    pub fn proc(&self) -> PathBuf {
        held(&self.table).dir.path().to_path_buf()
    }

    // The same stand given to the threads the test, or the code it runs, starts: for each of them to call.
    pub fn sharing(&self) -> impl Fn() + Send + Sync {
        let table = Arc::clone(&self.table);
        let repository = self.told.sharing();
        move || {
            repository();
            stood(Arc::clone(&table));
        }
    }
}

// What was in force before a stand: another's processes, where a test holds two, and the answers.
type Was = (Option<Shared>, Option<Rc<Answers>>);

// Puts `table` in force on this thread, over the repository's answers; what was in force.
fn stood(table: Shared) -> Was {
    let inner = answering(None);
    answering(Some(answers(inner.clone())));
    (IN_FORCE.with(|s| s.replace(Some(table))), inner)
}

// A stand over `told`, with no process yet.
pub fn over(told: Told) -> Stand {
    let dir = TempDir::new("stand-proc");
    std::fs::write(dir.path().join("stat"), format!("btime {BOOTED:.0}\n")).unwrap();
    let all = Vec::new();
    let table = Arc::new(Mutex::new(Table { dir, all }));
    let was = stood(Arc::clone(&table));
    Stand { table, was, told }
}

// Every unread owed line under `common`, those that owe nothing too, which no wake says: a test of a line's words reads it here.
pub fn unread(common: &Path) -> Vec<String> {
    let all = karo_lane::lane_wake::take_unread_split(common);
    all.into_iter().map(|(line, _)| line).collect()
}

// A stand whose repository is a scratch directory with one commit on `main`; its common directory.
pub fn repo(tag: &str) -> (Stand, PathBuf) {
    let stand = dir(tag);
    let root = stand.path().to_path_buf();
    git(&root, &["commit", "-q", "--allow-empty", "-m", "base"]);
    (stand, root.join(".git"))
}

// A stand whose repository is a scratch directory with no commit yet.
pub fn dir(tag: &str) -> Stand {
    let dir = TempDir::new(tag);
    let root = dir.path().to_path_buf();
    over(told::empty(dir, &root))
}

// What the described git prints for `args` asked in `dir`, trimmed.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(dir).args(args);
    let o = karo_gate_core::spawn::output(&mut c).unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

// `command` begun as an agent is ([`launched`]); its process id.
pub fn begin(command: &Command) -> u32 {
    let table = in_force().expect("a stand in force");
    begun(&table, command, String::new()).unwrap().0
}

// The process `pid` ends by itself, and every one of its group with it.
pub fn end(pid: u32) {
    assert!(signalled(&[Target::Group(pid)], SIGKILL));
}

// The processes `all`, by their words, standing in `tree` with the agent's marker `mark`: the first a group's leader that waits on the
// rest, each its child. The leader's process id.
pub fn standing(all: &[&[&str]], mark: &str, tree: &Path) -> u32 {
    let words = |one: &&[&str]| one.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    let (first, below) = all.split_first().unwrap();
    let mut sh = sh::Sh::default();
    let marker = (karo_lane_facts::agent::ENV, mark);
    sh.env.insert(marker.0.to_owned(), marker.1.to_owned());
    sh.cwd = tree.to_path_buf();
    sh.blocked = Some(words(first));
    sh.children = below.iter().map(words).collect();
    stands(&in_force().expect("a stand in force"), &sh)
}

// An agent with marker `mark` as a `claude -p` that a Stop hook's waiter holds open after its report: `sleep 300 & wait`, a group of its
// own. Its process id.
pub fn lingering(mark: &str) -> u32 {
    standing(
        &[&["claude", "-p"], &["sleep", "300"]],
        mark,
        Path::new("/"),
    )
}

// Whether the process `pid` stands with the agent's marker `mark`.
pub fn lives(pid: u32, mark: &str) -> bool {
    karo_lane_facts::agent::lives(&super::proc(), u64::from(pid), mark)
}

// A shell on `text` with the agent's marker `mark`, begun in `tree` ([`begin`]); its process id.
pub fn shell(text: &str, mark: &str, tree: &Path) -> u32 {
    let mut c = Command::new("sh");
    c.args(["-c", text]).current_dir(tree);
    begin(c.env(karo_lane_facts::agent::ENV, mark))
}

// The script `text` at `path`, for the stand to read. It is no executable file, so nothing can start it.
pub fn script(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
}

#[cfg(test)]
mod tests;
