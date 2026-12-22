// THE LANE'S BUILDS GET THE CPU FIRST (501 T37): on 2026-12-21, at 8 builders and the pool's tokens, the host ran at load ~44 on 22
// cores; the builders' compiles ran about 2x slower on the same crate sets (a measure-reader), and promotion's ~70-crate checks, which
// every builder's next task waits on, ran 73-88 min against a 27-min median. The token pool bounds how many compilers run at once,
// not whose get the cores: a builder's test runs, its cargo and its tokens' rustc stood level with promotion's under the scheduler.
//
// So a run of `l7r-rust` in a BUILDER'S TREE - one the builders' pool holds for a task (`l7r_base::builder_pool::read`, which leaves
// out the lane's, the correctness tier's, the coordinator's and the tools' trees) - lowers its CPU priority at its start, and
// everything it starts inherits it: its cargo, every rustc on its tokens, its test binaries, its pre-warm. The shell's tool builds of a
// builder's tree ask the same of the launcher through `l7r-rust nice <pid>` ([`STEP`], `build-slot.sh`'s `build_slot_critical_of`). A
// run on the critical path in a builder's tree keeps its priority: one marked `L7R_BUILD_CRITICAL`, or a repair promotion waits for
// (`slot/critical.rs`'s `reader`, 494 T58), the pre-warm excepted as there.
//
// TWO LEVERS, BOTH SET. (1) The process's niceness (`setpriority(2)`). (2) Its SESSION'S AUTOGROUP's niceness (`/proc/<pid>/autogroup`):
// this host runs with `sched_autogroup_enabled` 1 and every Bash call and every detached runner is a session of its own (observed
// 2026-12-21, /proc/<pid>/autogroup and ps' SID), so the scheduler shares the cores between sessions first, and a process's niceness
// weighs only against its own session's (the plan review's note). The group is set only where the session's leader is a shell - a
// Bash call's - never where it is the agent's own process, whose group holds the coordinating session too. Each is set to the knob's
// niceness where it stands below it; unprivileged a niceness only rises, so a run started nicer keeps its own.
//
// THE ARITHMETIC (CFS's table, 1024 at niceness 0, 335 at 5, 110 at 10): the host's processes run at niceness 5 (observed 2026-12-21,
// ps: 200 of 216) and their autogroups at 0. At 10 a builder's group weighs 110 to a lane runner's 1024, so eight builders' groups weigh
// 880 against one runner's; a group takes no more than its runnable threads can use, so an idle lane leaves a builder all it had.

use std::path::Path;

use l7r_base::env::Rooted;

use super::slot::critical;
use crate::Reply;

// The niceness a builder's run takes; `0` is none (the back-out).
pub(in crate::rustc) const KNOB: &str = "L7R_BUILDER_NICE";
// PROCESS: GUESS
// THE NICENESS (UNRESEARCHED, a knob): ten, five past the host's processes' 5 and a builder's group a ninth of a lane runner's by the
// arithmetic above; the measure is a promotion's minutes at 8 builders before and after (T40).
pub(in crate::rustc) const DEFAULT: i32 = 10;
// The most a niceness can be (setpriority(2)).
// PROCESS: NONE
const MOST: i32 = 19;
// `l7r-rust nice <pid> [<command>]`: the launcher of a builder's tool build lowered as a run of `<command>` would be.
pub(in crate::rustc) const STEP: &str = "nice";
// The make a tool build runs as, where the shell names none.
const TOOL_BUILD: &str = "tool-build";
// How often an autogroup write is asked, and how long apart: past the kernel's tenth of a second (GUESS: eight builders' writes at
// once are all taken within the tries).
// PROCESS: GUESS
const TRIES: u32 = 10;
// PROCESS: GUESS
const AGAIN: std::time::Duration = std::time::Duration::from_millis(110);
// The session leaders whose group is lowered: a Bash call's shell.
// PROCESS: NONE
const SHELLS: [&str; 3] = ["bash", "sh", "dash"];

// The niceness a run of `make` in `root` takes: the knob's in a builder's tree off the critical path, none anywhere else or at `0`.
pub(in crate::rustc) fn of(root: &Rooted, make: &str) -> Option<i32> {
    let env = critical::reader(root, make);
    let n = env(KNOB)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(DEFAULT)
        .clamp(0, MOST);
    (n > 0 && !critical::marked(&env) && builders(root.path())).then_some(n)
}

// Whether the builders' pool holds `tree` for a task.
fn builders(tree: &Path) -> bool {
    let same = |p: &Path| std::fs::canonicalize(p).ok();
    let here = same(tree);
    l7r_base::layout::common_dir(tree).is_some_and(|common| {
        l7r_base::builder_pool::read(&common)
            .iter()
            .any(|t| !t.free() && here.is_some() && same(&t.tree) == here)
    })
}

extern "C" {
    fn getpriority(which: i32, who: u32) -> i32;
    fn setpriority(which: i32, who: u32, prio: i32) -> i32;
}
// PROCESS: NONE
const PRIO_PROCESS: i32 = 0;

// The process `pid` (`0` this one) made `n` nice where it stands below that: true where it now stands there or above.
pub(in crate::rustc) fn lower(pid: u32, n: i32) -> bool {
    // SAFETY: getpriority(2) and setpriority(2) read and set a number of the kernel's; no memory is touched
    unsafe { getpriority(PRIO_PROCESS, pid) >= n || setpriority(PRIO_PROCESS, pid, n) == 0 }
}

// What [`at_start`] says, on the gate's stderr.
pub(in crate::rustc) fn to_stderr(said: &str) {
    eprint!("{said}");
}

// `/proc`'s name for `pid`: `self` for `0`.
pub(in crate::rustc) fn proc_of(pid: u32) -> String {
    if pid == 0 {
        "/proc/self".to_owned()
    } else {
        format!("/proc/{pid}")
    }
}

// Whether `pid`'s session leader is a shell: its session id, the stat line's fourth field past the command, names a shell's process.
fn shell_led(pid: u32) -> bool {
    let stat = std::fs::read_to_string(format!("{}/stat", proc_of(pid))).unwrap_or_default();
    let session = stat
        .rfind(')')
        .and_then(|at| stat[at + 1..].split_whitespace().nth(3).map(str::to_owned));
    session
        .and_then(|sid| std::fs::read_to_string(format!("/proc/{sid}/comm")).ok())
        .is_some_and(|comm| SHELLS.contains(&comm.trim()))
}

// The autogroup niceness of `pid`'s session, from `/autogroup-<n> nice <k>`; none where it cannot be read.
pub(in crate::rustc) fn group_nice(pid: u32) -> Option<i32> {
    let line = std::fs::read_to_string(format!("{}/autogroup", proc_of(pid))).ok()?;
    line.split_whitespace().last()?.parse().ok()
}

// `pid`'s session's autogroup made `n` nice where its leader is a shell and it stands below that: false only where that write was
// refused. The kernel takes one such write a tenth of a second machine-wide from an unprivileged caller and answers EAGAIN to the
// rest (`proc_sched_autogroup_set_nice`, Linux 6.8), so a write that met another is asked again, [`TRIES`] in all.
pub(in crate::rustc) fn group(pid: u32, n: i32) -> bool {
    if !shell_led(pid) || group_nice(pid).is_none_or(|k| k >= n) {
        return true;
    }
    let file = format!("{}/autogroup", proc_of(pid));
    (0..TRIES).any(|i| {
        // the first write waits for nothing
        std::thread::sleep(AGAIN * u32::from(i > 0));
        std::fs::write(&file, n.to_string()).is_ok()
    })
}

// `make`'s run in `root`, the process `pid` (`0` this one), lowered as [`of`] says at its start; said where the kernel refused it.
pub(in crate::rustc) fn at_start(root: &Rooted, make: &str, pid: u32, say: &dyn Fn(&str)) {
    let Some(n) = of(root, make) else {
        return;
    };
    for (done, what) in [
        (lower(pid, n), "process"),
        (group(pid, n), "session's group"),
    ] {
        if !done {
            say(&format!("rust-checks: this builder's run kept its CPU priority: its {what}'s niceness {n} refused (501 T37)\n"));
        }
    }
}

// `l7r-rust nice <pid> [<command>]` in `root`: the process lowered, exit 0; 2 where no pid is given.
pub(in crate::rustc) fn answer(root: &Rooted, args: &[String]) -> Reply {
    let Some(pid) = args
        .first()
        .and_then(|p| p.parse().ok())
        .filter(|&p: &u32| p > 1)
    else {
        return Reply {
            stdout: String::new(),
            stderr: "usage: l7r-rust nice <pid> [<command>]\n".to_owned(),
            code: 2,
        };
    };
    let said = std::cell::RefCell::new(String::new());
    let make = args.get(1).map_or(TOOL_BUILD, String::as_str);
    at_start(root, make, pid, &|s| said.borrow_mut().push_str(s));
    Reply {
        stdout: String::new(),
        stderr: said.into_inner(),
        code: 0,
    }
}
