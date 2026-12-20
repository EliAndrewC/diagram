// THE CHECKS' OWN REWRITES, SAID TO THE KEPT OUTPUT (489 T86, `scripts/gates/last-run.sh`): a builder's slow check keeps its output for
// the code it checked, and a check formats that code first. So where the stand-in make names a file in [`STATE`], a rewrite of the
// checks' own is made inside [`own`]: the code must still be what the file says, and the file then says what the rewrite left. A
// tree anything else moved between, a builder's edit, no longer answers to the file, and that output is not kept.
//
// A REWRITE THAT TAKES TIME VOUCHES FOR ITS OWN CRATE ALONE (494 T72): a clippy `--fix` pass waits for a build slot and compiles, and an
// edit made meanwhile was said to be what the pass left, so r638's builder was given the old red for its mended code (2026-12-19). So
// the pass takes its slot first (`run.rs`, `cargo_fix`), and [`own_in`] asks besides that nothing but the crate's own sources moved
// while it ran. An edit to those sources while the pass compiles is still taken as the pass's: the format, the strict lint and every
// check after it read the file as it then stands, so their answer is that code's. A pass that ends red has none after it, so any
// edit beside it counts.
//
// CODE THAT CANNOT BE READ IS NOT CODE THAT MOVED (497 T15): a git call failing on a busy machine left the file empty, as an edit does,
// and the run was ended for it. The file then says [`UNREAD`], to its run's end: nothing vouches for the run's answer, and nothing ends it.

use std::process::Command;

use super::run::Ran;
use super::World;

// The variable naming the file, set by `last-run.sh` alone.
pub(super) const STATE: &str = "L7R_LAST_RUN_STATE";
// The variable naming the paths, one a line, that `--state` leaves out of the code.
const BESIDE: &str = "L7R_LAST_RUN_BESIDE";
// What the file says once the code could not be read, `last-run.sh`'s word too.
const UNREAD: &str = "unread";
// Where a crate keeps the sources a pass may rewrite; a crate nested beside them is another's.
const SOURCES: [&str; 5] = ["src", "tests", "examples", "benches", "build.rs"];

// What `last-run.sh --state` says of the tree's code, empty where it cannot.
pub(super) fn state(world: &World) -> String {
    state_but(world, "")
}

// [`state`] with the paths `but` left out besides, one a line.
fn state_but(world: &World, but: &str) -> String {
    let script = world.root.join("scripts/gates/last-run.sh");
    let beside = [&world.root.var(BESIDE), but].join("\n");
    let said = Command::new("bash")
        .arg(script)
        .arg("--state")
        .env(BESIDE, beside)
        .current_dir(&*world.root)
        .output();
    said.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// `rewrite`, a rewrite of the tree by the checks themselves, done and said (the module's header); outside a stand-in's run, only done.
pub(super) fn own<T>(world: &World, rewrite: impl FnOnce() -> T) -> T {
    vouched(world, |_| Some(true), rewrite)
}

// [`own`] for a pass over the crate in `dir` that takes time: said only where nothing but that crate's sources moved while it ran, and,
// where the pass ended red, nothing at all - no later step reads the code again, so that red is the code's it began on.
pub(super) fn own_in(world: &World, dir: &str, pass: impl FnOnce() -> Ran) -> Ran {
    let sources = SOURCES.map(|s| format!("{dir}/{s}")).join("\n");
    let read = || (state_but(world, &sources), state(world));
    let began = world.root.opt(STATE).map(|_| read());
    let stands = |ran: &Ran| {
        let (b, (rest, all)) = (began.as_ref()?, read());
        let beside = same(&b.0, &rest)?;
        if !beside || ran.code == 0 {
            return Some(beside);
        }
        same(&b.1, &all)
    };
    vouched(world, stands, pass)
}

// Whether two readings of the code are one; nothing where either could not be made.
fn same(a: &str, b: &str) -> Option<bool> {
    (!a.is_empty() && !b.is_empty()).then(|| a == b)
}

// `rewrite` done and, where the code was the file's before it and what it did `stands`, said; [`UNREAD`] where one of the two is not known.
fn vouched<T>(
    world: &World,
    stands: impl FnOnce(&T) -> Option<bool>,
    rewrite: impl FnOnce() -> T,
) -> T {
    let Some(file) = world.root.opt(STATE) else {
        return rewrite();
    };
    let before = std::fs::read_to_string(&file).unwrap_or_default();
    let stood = match before.trim() {
        "" => Some(false),
        UNREAD => None,
        said => same(&state(world), said),
    };
    let done = rewrite();
    let known = stood.and_then(|s| if s { stands(&done) } else { Some(false) });
    let now = match known {
        Some(true) => Some(state(world)).filter(|s| !s.is_empty()),
        Some(false) => Some(String::new()),
        None => None,
    };
    let now = now.unwrap_or_else(|| UNREAD.to_owned());
    let _ = std::fs::write(&file, now);
    done
}
