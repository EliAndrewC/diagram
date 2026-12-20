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

use std::process::Command;

use super::run::Ran;
use super::World;

// The variable naming the file, set by `last-run.sh` alone.
pub(super) const STATE: &str = "L7R_LAST_RUN_STATE";
// The variable naming the paths, one a line, that `--state` leaves out of the code.
const BESIDE: &str = "L7R_LAST_RUN_BESIDE";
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
    let stood = stood(world);
    let done = rewrite();
    say(world, stood);
    done
}

// [`own`] for a pass over the crate in `dir` that takes time: said only where nothing but that crate's sources moved while it ran, and,
// where the pass ended red, nothing at all - no later step reads the code again, so that red is the code's it began on.
pub(super) fn own_in(world: &World, dir: &str, pass: impl FnOnce() -> Ran) -> Ran {
    let sources = SOURCES.map(|s| format!("{dir}/{s}")).join("\n");
    let read = || (state_but(world, &sources), state(world));
    let began = world.root.opt(STATE).map(|_| read());
    let stood = stood(world);
    let ran = pass();
    let vouched = stood
        && began.is_some_and(|b| {
            let (rest, all) = read();
            b.0 == rest && (ran.code == 0 || b.1 == all)
        });
    say(world, vouched);
    ran
}

// Whether the code, before a rewrite, is what the file says of it; false outside a stand-in's run.
fn stood(world: &World) -> bool {
    world.root.opt(STATE).is_some_and(|file| {
        let before = std::fs::read_to_string(file).unwrap_or_default();
        !before.trim().is_empty() && state(world) == before.trim()
    })
}

// The code as a rewrite left it said to the file where that is `vouched` for, nothing where not; outside a stand-in's run, no file.
fn say(world: &World, vouched: bool) {
    let Some(file) = world.root.opt(STATE) else {
        return;
    };
    let now = if vouched { state(world) } else { String::new() };
    let _ = std::fs::write(file, now);
}
