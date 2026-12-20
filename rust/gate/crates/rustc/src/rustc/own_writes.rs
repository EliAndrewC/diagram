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
    let stood = stood(world);
    let done = rewrite();
    say(world, stood);
    done
}

// [`own`] for a pass over the crates in `dirs` that takes time: said only where nothing but their sources moved while it ran, and,
// where the pass ended red, nothing at all - no later step reads the code again, so that red is the code's it began on.
pub(super) fn own_in(world: &World, dirs: &[String], pass: impl FnOnce() -> Ran) -> Ran {
    let began = Began::of(world, dirs);
    let ran = pass();
    began.end(world, ran.code);
    ran
}

// What [`own_in`] reads before its pass: the crates' sources, the code but them and whole where a stand-in's run asks, and whether
// the code stood. Not generic, so each pass's instance of [`own_in`] holds no reading of its own (one a closure's type).
struct Began {
    sources: String,
    read: Option<(String, String)>,
    stood: Option<bool>,
}

impl Began {
    fn of(world: &World, dirs: &[String]) -> Self {
        let of = |dir: &String| SOURCES.map(|s| format!("{dir}/{s}")).join("\n");
        let sources = dirs.iter().map(of).collect::<Vec<_>>().join("\n");
        let read = world
            .root
            .opt(STATE)
            .map(|_| (state_but(world, &sources), state(world)));
        let stood = stood(world);
        Self {
            sources,
            read,
            stood,
        }
    }

    // The pass ended with `code`: what it did said where it stands.
    fn end(self, world: &World, code: i32) {
        let known = match (self.stood, self.read) {
            (Some(true), Some(began)) => {
                let now = (state_but(world, &self.sources), state(world));
                stands(&began, &now, code)
            }
            _ => self.stood,
        };
        say(world, known);
    }
}

// Whether what a pass that ended with `code` did stands, by the code beside its crate and the whole of it as it `began` and `now`;
// nothing where a reading it turns on could not be made.
fn stands(began: &(String, String), now: &(String, String), code: i32) -> Option<bool> {
    let beside = same(&began.0, &now.0)?;
    if !beside || code == 0 {
        return Some(beside);
    }
    same(&began.1, &now.1)
}

// Whether two readings of the code are one; nothing where either could not be made.
fn same(a: &str, b: &str) -> Option<bool> {
    (!a.is_empty() && !b.is_empty()).then(|| a == b)
}

// Whether the code, before a rewrite, is what the file says of it; nothing where one of the two is not known, or outside a stand-in's run.
fn stood(world: &World) -> Option<bool> {
    let file = world.root.opt(STATE)?;
    let before = std::fs::read_to_string(file).unwrap_or_default();
    match before.trim() {
        "" => Some(false),
        UNREAD => None,
        said => same(&state(world), said),
    }
}

// The code as a rewrite left it said to the file where it is `known` to be the checks' own, nothing where it is known not to be, and
// [`UNREAD`] where neither is known; outside a stand-in's run, no file.
fn say(world: &World, known: Option<bool>) {
    let Some(file) = world.root.opt(STATE) else {
        return;
    };
    let now = match known {
        Some(true) => Some(state(world)).filter(|s| !s.is_empty()),
        Some(false) => Some(String::new()),
        None => None,
    };
    let now = now.unwrap_or_else(|| UNREAD.to_owned());
    let _ = std::fs::write(file, now);
}
