// THE LANE'S BUILDS GET THE CPU FIRST. Promotion's checks are what every builder's next task waits on, and with the pool full of
// builders they took about three times as long. The token pool bounds how many compilers run at once, not whose get the cores: without
// this file a builder's test runs, its cargo and its rustc stand level with promotion's under the scheduler.
//
// So a run of `karo-rust` in a BUILDER'S TREE - one the builders' pool holds for a task (`karo_text::builder_pool::read`, which leaves
// out the lane's, the correctness tier's, the coordinator's and the tools' trees) - lowers its CPU priority at its start, and
// everything it starts inherits it: its cargo, every rustc on its tokens, its test binaries. The shell's tool builds of a
// builder's tree ask the same of the launcher through `karo-rust nice <pid>` ([`STEP`], `build-slot.sh`'s `build_slot_critical_of`). A
// run on the critical path in a builder's tree keeps its priority: one marked `KARO_BUILD_CRITICAL`, or one of a repair that promotion
// waits for (`slot/critical.rs`'s `reader`).
//
// THE LEVER is the process's niceness (`setpriority(2)`), set to the knob's where it stands below it. Without privilege a niceness only
// rises, so a run started nicer keeps its own. A session's autogroup niceness (`/proc/<pid>/autogroup`) is left alone: the kernel shares
// the cores by autogroup only among processes of the root control group, and a container's are in a group of its own, so it changes
// nothing here (`docs/process/audits/builder-cpu-priority.md`).
//
// THE ARITHMETIC (the scheduler's weights: 335 at niceness 5, 110 at 10, 36 at 15): the host's processes run at niceness 5, promotion's
// among them, so at 15 a builder's thread weighs about a ninth of promotion's where both want a core. A process takes no more than its
// threads can use, so an idle lane leaves a builder all it had.

use std::path::Path;

use karo_text::env::Rooted;

use super::slot::critical;
use crate::Reply;

// The niceness a builder's run takes; `0` lowers nothing.
pub(in crate::rustc) const KNOB: &str = "KARO_BUILDER_NICE";
// PROCESS: COMPILER_PLACES_SHARED.builders_yield_cpu
// THE NICENESS (a knob, on trial): fifteen gives promotion 9.3 times a builder's share of a core, measured, where ten gave 3. It goes back
// to ten where the builders' builds slow by more than promotion's speed up at like load (the audit page's threshold).
pub(in crate::rustc) const DEFAULT: i32 = 15;
// The most a niceness can be (`setpriority(2)`).
// PROCESS: NONE
const MOST: i32 = 19;
// `karo-rust nice <pid> [<command>]`: the launcher of a builder's tool build lowered as a run of `<command>` would be.
pub(in crate::rustc) const STEP: &str = "nice";

// The niceness a run in `root` takes: the knob's in a builder's tree off the critical path, none anywhere else or at `0`.
pub(in crate::rustc) fn of(root: &Rooted) -> Option<i32> {
    let env = critical::reader(root);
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
    karo_text::layout::common_dir(tree).is_some_and(|common| {
        karo_text::builder_pool::read(&common)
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

// `make`'s run in `root`, the process `pid` (`0` this one), lowered at its start to the niceness [`of`] gives; said where the kernel
// refused it.
pub(in crate::rustc) fn at_start(root: &Rooted, pid: u32, say: &dyn Fn(&str)) {
    let Some(n) = of(root) else {
        return;
    };
    if !lower(pid, n) {
        say(&format!("rust-checks: this builder's run kept its CPU priority: its process's niceness {n} refused (501 T37)\n"));
    }
}

// `karo-rust nice <pid>` in `root`: the process lowered, exit 0; 2 where no pid is given.
pub(in crate::rustc) fn answer(root: &Rooted, args: &[String]) -> Reply {
    let Some(pid) = args
        .first()
        .and_then(|p| p.parse().ok())
        .filter(|&p: &u32| p > 1)
    else {
        return Reply {
            stdout: String::new(),
            stderr: "usage: karo-rust nice <pid>\n".to_owned(),
            code: 2,
        };
    };
    let said = std::cell::RefCell::new(String::new());
    at_start(root, pid, &|s| said.borrow_mut().push_str(s));
    Reply {
        stdout: String::new(),
        stderr: said.into_inner(),
        code: 0,
    }
}
