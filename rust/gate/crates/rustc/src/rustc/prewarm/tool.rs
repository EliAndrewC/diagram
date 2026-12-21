// THE GATE TOOL'S BUILD (499 T56): the pre-warm builds the tree's own `l7r-gate` in the tool profile too, after the test builds, so
// a base move is compiled while the builder reads. On 2026-12-20, 69 of 208 builder-tree `l7r-gate` builds found over a quarter
// of the binary to rebuild for commits landed since the tree's last green build - 6,661 s of their cargo seconds that day the base
// move's share (`docs/records/measurements/2026-12-20/499-t50-gate-build-seconds/results.md`) - while the pre-warm warmed the
// test profile alone.
//
// - THE LAUNCHER BUILDS IT, NOT CARGO HERE: `scripts/gates/l7r-gate.sh` keeps the binary's id (`.build.json`), its build start
//   (`.began`), the stale-unit heal and the instrumented-binary check, which a cargo call of the pre-warm's own would leave behind
//   the binary it wrote. It is asked as a print-fresh call (`L7R_GATE_PRINT_FRESH=1`), which builds only where the binary is
//   stale and runs nothing, with `L7R_GATE_PREWARM=1`: that call builds the TREE'S OWN binary, never running develop's shared
//   build or copying the tool store's, which would leave cargo's state here as old as it was - and a binary the store served
//   (`.served`) is built, as its cargo state is older than it says. It writes no `tool-build` Phase line: the pre-warm's own
//   `prewarm` line books it, so `make task-time` puts none of it in a builder's own compile (the module's "booked apart").
// - IT IS ASKED AT EVERY PRE-WARM, MOVED OR NOT: the launcher's freshness look (a walk, 21 ms, then cargo's own list, 78 ms;
//   489 T63) is the count of what moved, so no base of its own is kept and neither base waits on it.
// - IT TAKES THE SLOT A PRE-WARM BUILD TAKES (`spare_slot`), and the launcher, finding `L7R_BUILD_SLOT_HELD`, takes none; it is
//   killed as a test build is (the critical path's wait, the hung bound: `Cut`), and no run of the checks takes it from the
//   pre-warm (`takes`), none of them compiling it. `L7R_PREWARM_TOOL=0` leaves it out.

use std::collections::BTreeMap;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime};

use super::{crowded, phase, slot, Cut, End, Job, Knobs, Spare, World, BY, KILLED, STEP};

// `0` leaves the `l7r-gate` build out.
const KNOB: &str = "L7R_PREWARM_TOOL";
// The launcher that builds it, under the tree's root.
const LAUNCHER: &str = "scripts/gates/l7r-gate.sh";
// The build as a line and the slot's signature name it: the launcher's own cargo words.
pub(super) const WORDS: [&str; 5] = ["build", "--profile", "tool", "-p", "l7r_gate"];
// What the launcher would read from a caller and must not here: develop's tools, a binary named fresh, a build left out, a hook's
// query - each sends a print-fresh call past the tree's own build.
const CLEARED: [&str; 9] = [
    "L7R_GATE_TOOLS",
    "L7R_GATE_FRESH",
    "L7R_GATE_STALE_OK",
    "L7R_GATE_NO_BUILD",
    "L7R_GATE_OWN_BUILD",
    "L7R_GATE_HOOK",
    "L7R_GATE_TREE",
    "L7R_GATE_STARTED",
    "L7R_GATE_IN_LAYOUT",
];

// The manifest the build is named by (`rust/gate`, the binary's crate), where the tree has the launcher and the knob is not `0`.
pub(super) fn asked(world: &World) -> Option<PathBuf> {
    if world.root.opt(KNOB).as_deref() == Some("0") {
        return None;
    }
    world
        .root
        .join(LAUNCHER)
        .is_file()
        .then(|| world.root.join("rust/gate/Cargo.toml"))
}

// The launcher's build of the tree's `l7r-gate`, under `hold`, to its end but for the cuts a test build takes (`Cut`); its `Phase`
// line the pre-warm's.
pub(super) fn build(
    world: &World,
    manifest: &Path,
    knobs: &Knobs,
    (hold, token): Spare,
    until: Instant,
) -> End {
    let mut env = BTreeMap::new();
    env.insert(slot::MARK.to_owned(), "1".to_owned());
    let join = slot::jobs::joined_on(&mut env, &world.slots, token);
    let hold = slot::with_pool(hold, join);
    env.insert(BY.to_owned(), std::process::id().to_string());
    env.insert("L7R_GATE_PRINT_FRESH".to_owned(), "1".to_owned());
    env.insert("L7R_GATE_PREWARM".to_owned(), "1".to_owned());
    let began = SystemTime::now();
    let start = Instant::now();
    let (mut asked, mut cut) = (None, Cut::default());
    let mut call = Command::new("bash");
    call.arg(world.root.join(LAUNCHER))
        .current_dir(&*world.root)
        .envs(&env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    for name in CLEARED {
        call.env_remove(name);
    }
    let code = match call.spawn() {
        Err(_) => 127,
        Ok(mut child) => loop {
            if let Some(status) = child.try_wait().ok().flatten() {
                break status.code().unwrap_or(1);
            }
            // noted, never acted on: no run takes this build, and it keeps its slot to its end (the module's words)
            asked =
                asked.or_else(|| (crowded(world) || Instant::now() >= until).then(Instant::now));
            if cut.now(world, knobs, (manifest, Job::Tool), &mut child, start) {
                break KILLED;
            }
            std::thread::sleep(knobs.poll);
        },
    };
    drop(hold);
    phase::wrote_compiled(world, STEP, &[manifest], (began, code), None);
    End {
        code,
        past: asked.map(|at: Instant| at.elapsed()),
        hung: cut.hung,
        record: cut.record,
        yielded: cut.yielded,
    }
}
