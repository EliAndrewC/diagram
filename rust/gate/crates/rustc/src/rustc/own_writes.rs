// THE CHECKS' OWN REWRITES, SAID TO THE KEPT OUTPUT (`scripts/gates/last-run.sh`): a builder's slow check keeps its output for the code
// it checked, and a check formats that code first. So where the stand-in make names a file in [`STATE`], a rewrite of the checks' own
// is made inside [`own`]: the code must still be what the file says, and the file then says what the rewrite left. Where anything else
// moved the tree in between, such as a builder's edit, the code no longer answers to the file, and that output is not kept.
//
// A REWRITE THAT TAKES TIME VOUCHES FOR ITS OWN CRATE ALONE: a clippy `--fix` pass waits for a build slot and compiles, and an edit
// made meanwhile would be said to be what the pass left, so the builder would be given the old red for the mended code. So the pass
// takes its slot first (`run.rs`, `cargo_fix`), and [`own_in`] asks besides that nothing but the crate's own sources moved while it
// ran. An edit to those sources while the pass compiles is still taken as the pass's: the format, the strict lint and every check after
// it read the file as it then stands, so their answer is that code's. A pass that ends red has none after it, so any edit beside it
// counts.
//
// CODE THAT CANNOT BE READ IS NOT CODE THAT MOVED: a git call can fail on a busy machine. The file then says [`UNREAD`], to its run's
// end: nothing vouches for the run's answer, but nothing ends the run either, as an edit would.

use std::process::Command;
use std::sync::OnceLock;

use super::run::Ran;
use super::World;

// The variable naming the file, set by `last-run.sh` alone.
pub(super) const STATE: &str = "KARO_LAST_RUN_STATE";
// The variable naming the paths, one a line, that `--state` leaves out of the code.
pub(super) const BESIDE: &str = "KARO_LAST_RUN_BESIDE";
// What the file says once the code could not be read, `last-run.sh`'s word too.
const UNREAD: &str = "unread";
// Where a crate keeps the sources a pass may rewrite; a crate nested beside them is another's.
const SOURCES: [&str; 5] = ["src", "tests", "examples", "benches", "build.rs"];

// What `last-run.sh --state` says of the tree's code, empty where it cannot be read.
pub(super) fn state(world: &World) -> String {
    state_but(world, "")
}

// [`state`] with the paths `but` left out besides, one a line.
pub(super) fn state_but(world: &World, but: &str) -> String {
    let script = world.root.join("scripts/gates/last-run.sh");
    let beside = [&world.root.var(BESIDE), but].join("\n");
    let mut asked = Command::new("bash");
    asked
        .arg(script)
        .arg("--state")
        .env(BESIDE, beside)
        .current_dir(&*world.root);
    karo_os::spawn::output(&mut asked)
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
// `rewrite`, a rewrite of the tree by the checks themselves, done and said to the file; outside a stand-in's run, only done.
pub(super) fn own<T>(world: &World, rewrite: impl FnOnce() -> T) -> T {
    let stood = stood(world);
    let done = rewrite();
    say(world, stood);
    done
}

// [`own`] for a rewrite that seldom writes: the code is read before its first write and after its end, and not at all where it wrote
// nothing, since the file then still says the code the run began on. An edit of a builder's is found all the same, by the next rewrite
// or at the run's end.
pub(super) struct Rewrite<'a> {
    world: &'a World,
    stood: OnceLock<Option<bool>>,
}

impl<'a> Rewrite<'a> {
    pub(super) fn of(world: &'a World) -> Self {
        Self {
            world,
            stood: OnceLock::new(),
        }
    }

    // Called before each write, on any thread: the first call reads the code, and the others wait for it.
    pub(super) fn first(&self) {
        self.stood.get_or_init(|| stood(self.world));
    }

    pub(super) fn end(self) {
        if let Some(stood) = self.stood.into_inner() {
            say(self.world, stood);
        }
    }
}

// [`own`] for a pass over the crates in `dirs` that takes time: said only where nothing but their sources moved while it ran. Where the
// pass ended red, any edit at all leaves it unsaid, since no later step reads the code again and that red is of the code the pass began
// on.
pub(super) fn own_in(world: &World, dirs: &[String], pass: impl FnOnce() -> Ran) -> Ran {
    let began = Began::of(world, dirs);
    let ran = pass();
    began.end(world, ran.code);
    ran
}

// What [`own_in`] reads before its pass: the crates' sources, the code without them and the whole of it where a stand-in's run asks,
// and whether the code stood. It is a type of its own and not generic, so that [`own_in`], compiled once for each pass's closure, holds
// none of the reading.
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

    // The pass ended with `code`: what the file is to say of it, said.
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

// Whether what a pass that ended with `code` did stands, from the code beside its crates and the whole of it, as each was when it
// `began` and is `now`; nothing where a reading it turns on could not be made.
pub(super) fn stands(began: &(String, String), now: &(String, String), code: i32) -> Option<bool> {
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

// Writes what a rewrite left to the file: the code where it is `known` to be the checks' own, an empty file where it is known not to
// be, and [`UNREAD`] where neither is known. Outside a stand-in's run there is no file.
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
