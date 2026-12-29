// THE CHECKS' PHASE LINES: without them a `make static` is one span in the event log, its compiling and its tests one figure. Each step
// a check runs writes one `Phase` line at its end, through the writer the hooks use: a test binary's `build` (`kept.rs`'s
// `binary_key`), its `test` run (`side.rs`, or a `cargo test` after its own `--no-run` build, `stepped`), a family's `cover-build` and
// each crate's `cover-run` (`cover.rs`), a compile alone, `check` (`reaching.rs`), and a crate's `lint` and `format`. A kept result
// ran nothing and writes none; `dead`, `hamlet` and `test-times` write none either (no cargo; a stage run; a timing tool of its own).
// The readers book the `build` and `cover-build` spans as compiling.
//
// - `slot-wait`: a cargo call's wait for a build slot (`slot.rs`), booked as waiting, ahead of the step whose span holds it.
// - `link-heal`: a test build whose link was healed (`stale.rs`), its drop and its second build. It lies inside its `build` line's span
//   and is booked to no category, so its seconds stay the build's and its lines are there to count.
// - `slot-tell`: a build's telling (`kept/alone.rs`), a wide one's `wide` field its reasons. Booked to no category.
// - `test-standing`: a red run of a crate's tests on a program that may be old (`standing.rs`), the crate then built and tested. Booked
//   to no category, and charged to no change.
// - `slot-small`: a build that took the small lane (`slot.rs`), its span its wait for the lane, its code 2 where the lane was held and
//   it took a free wide slot instead. Booked to no category.
//
// - `reach-pick` (`reaching.rs`: which tests a change reaches), `lock-wait` (`runlock.rs`: another run's hold of the target directory)
//   `kept-read` (`kept.rs`: every source hashed for the kept keys, which a run that picked its tests did at its pick) and `unwired`
//   (`unwired.rs`: the crates searched for a file that no `mod` line names): what a run
//   does before its first build is told; and at a run's two ends `shared-began` (`given_back.rs`), `times-back` and `times-kept`
//   (`kept/same_code.rs`) and `cache-stop` (`shared.rs`). Each is written only from [`UNSAID`] on, with its processor seconds, `cpu`. Booked to no category, so their seconds stay their run's.
//   They may overlap the lines of the checks that compile nothing, which run beside the pick. WHY: with no line of theirs, a builder's checks
//   showed nothing between `comment-form` and `slot-tell`, a median 10 s and up to 11 minutes.
//
// A slot's wait or use on a scratch slot directory says `"scratch": true`, and its wait is booked to no category. A compiler token's
// wait never says it ([`wrote_wait`]).
//
// WHETHER A COMPILE COMPILED: each `build`, `cover-build`, `check` and `lint` line carries `compiled`, the crates cargo
// built afresh - read from its JSON messages ([`JSON`]: a `compiler-artifact` whose `fresh` is false) - so that `make task-time` tells
// a check with nothing to compile from real work by cargo's word, not by its span. The field is left out where cargo exited non-zero or
// named no artifact (a fake cargo, a spawn that failed); the
// reader goes by the span for those. WHY JSON and not the `Checking` lines: every pass runs `--quiet`, which prints none. The JSON
// build leaves the run after it fresh, and a red pass's diagnostics stay rendered on stderr.
//
// WHAT A STEP USED: the line of a step that ran programs - `build`, `check`, `cover-build`, `cover-run`, `test`, a joined call's
// `lint-joined` - says their processor seconds, `cpu` (`spent.rs`), so that a slow one is told from a waiting one. A `lint` line has none,
// since its passes may have run on other threads, nor has `format`, whose line for a builder's checks is one a run and spans the program
// from its start (`fmtfile.rs`). `shared-build` says its server's own.
//
// WHICH CRATES, AND WHY EACH: the same lines carry `units` (`rustc_base`'s `why.rs`), a red build's too.
//
// PROCESS: GATE_TIME_ATTRIBUTED.suspend_told
// WHETHER THE MACHINE SLEPT: a line whose span holds a suspend says its seconds, `asleep` (`event_log_hooks/asleep.rs`), and the run's
// output says it at the step's end ([`suspended`]).
//
// WHICH LINTS A RED LINT NAMED: a `lint` line whose code is not 0 carries `lints`, the clippy lints its red pass named, each with its
// count (`{"similar_names": 2}`; read from the rendered diagnostics by `lint::named`, which says why and what it misses). It is empty
// where the pass named none (a compile error, a lint of the compiler's own) and left out of a green line, so a reader tells a red with
// no clippy lint from a line without the field.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use std::collections::{BTreeMap, BTreeSet};

use karo_event_log::guards::event_log_hooks::{append_row_with, phase_row, steps};
use karo_gate_rustc_base::line::Line;
use serde_json::{json, Value};

use super::{shown, slot, spent, Ran, World};

// The span under which a run's own reading or lock wait ([`stretch`]) writes no line: each check of a run reads, most in well under it.
// PROCESS: GUESS - a fifth of a second: at a whole one, a run of S2751 left stretches of 0.2 to 2.4 s that no line named (S2893)
pub(super) const UNSAID: Duration = Duration::from_millis(200);

// The message format a counted compile asks for: cargo's messages as JSON on stdout, its diagnostics rendered on stderr as ever.
pub(super) const JSON: &str = "--message-format=json-render-diagnostics";

// PROCESS: GATE_TIME_ATTRIBUTED.noop_told
// How many crates a build's JSON says cargo compiled: the packages of its `compiler-artifact` messages not `fresh`; None where it names
// no artifact at all.
pub(super) fn compiled(stdout: &str) -> Option<usize> {
    let mut seen = false;
    let mut built = BTreeSet::new();
    for v in stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-artifact")
    {
        seen = true;
        if v["fresh"] == Value::Bool(false) {
            built.insert(v["package_id"].to_string());
        }
    }
    seen.then_some(built.len())
}

// What a compile's line says it compiled: the crates' count, none where cargo gave none, and each unit (`rustc_base`'s `why.rs`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Compiled {
    pub(super) count: Option<usize>,
    pub(super) units: Vec<Value>,
}

impl Compiled {
    pub(super) fn of(ran: &Ran) -> Self {
        Self {
            count: compiled(&ran.stdout).filter(|_| ran.code == 0),
            units: karo_gate_rustc_base::why::units(&ran.stdout),
        }
    }

    // This compile's and a later one's of the same step: the count summed, none where either gave none.
    pub(super) fn and(mut self, more: Self) -> Self {
        self.count = self.count.zip(more.count).map(|(a, b)| a + b);
        self.units.extend(more.units);
        self
    }

    fn write(&self, row: &mut serde_json::Map<String, Value>) {
        if let Some(n) = self.count {
            row.insert("compiled".into(), json!(n));
        }
        if !self.units.is_empty() {
            row.insert("units".into(), json!(self.units));
        }
    }
}

// A counted compile's answer as its caller shows it: its count, and its stdout with cargo's JSON messages taken out, so a failure
// reads in cargo's own words.
pub(super) fn counted(mut ran: Ran) -> (Ran, Compiled) {
    let count = Compiled::of(&ran);
    ran.stdout = ran
        .stdout
        .lines()
        .filter(|l| serde_json::from_str::<Value>(l).map_or(true, |v| v.get("reason").is_none()))
        .map(|l| format!("{l}\n"))
        .collect();
    (ran, count)
}

// The run's make target: the outermost `make`'s first goal, read from its command line (the run lock's `run_what`) as the event log's
// writer reads a Bash call's; with no `make` above, the gate's own form, `rust-<cmd>`. A word the command line quotes (one holding a
// space, `NOTE="two words"`) is read as an assignment: the reader blanks a quoted string, and a blank ends the goals. A make given no
// goal names none (`.DEFAULT_GOAL`), so the gate's own form stands.
pub(super) fn run_target(run_what: &str, cmd: &str) -> String {
    let words: Vec<&str> = run_what.split('\'').step_by(2).collect();
    karo_base::make::invoked(&words.join("QUOTED=1"))
        .into_iter()
        .next()
        .filter(|t| t != karo_base::make::DEFAULT_GOAL)
        .unwrap_or_else(|| format!("rust-{cmd}"))
}

// The step a check run in `answer`'s loop is, where it is one: a lint, a format, a test run's `cargo test` (its build booked apart
// first, `stepped`), and the `check` of a builder's own crate that no test reaches (`reaching.rs`), whose slot's start mark is step
// `check`, which this line closes for `make holder-peaks`.
pub(super) fn step_of(cmd: &str) -> Option<&'static str> {
    match cmd {
        "lint" => Some("lint"),
        "format" => Some("format"),
        "check" => Some("check"),
        c if c.starts_with("test") => Some("test"),
        _ => None,
    }
}

// The make target whose steps that compile nothing are timed (`asked`): every builder pays for them on every run.
const TIMED: &str = "builder-checks";

// A step with no world (`light.rs`), `go` run on `tree`: its line written under [`TIMED`] and nowhere else, since a script asks these
// steps too and nobody waits on them there. A usage error (exit 2) ran no step and writes none.
pub(super) fn asked(
    tree: &Path,
    step: &str,
    go: impl FnOnce(&Path) -> crate::Reply,
) -> crate::Reply {
    let goal = karo_base::make::outermost_goal(Path::new("/proc"), std::process::id());
    let root = karo_text::env::Rooted::process(tree.to_path_buf());
    asked_under(&root, goal.as_deref(), step, go)
}

pub(super) fn asked_under(
    root: &karo_text::env::Rooted,
    goal: Option<&str>,
    step: &str,
    go: impl FnOnce(&Path) -> crate::Reply,
) -> crate::Reply {
    let began = karo_event_log::guards::event_log_hooks::began();
    let said = go(root);
    if goal == Some(TIMED) && said.code != 2 {
        let span = (began, SystemTime::now());
        let row = phase_row("rust", step, span, said.code, TIMED, root);
        let _ = append_row_with(root, None, row, root.reader());
    }
    said
}

// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total
// `step` over `manifests`, begun: held until what this gives is dropped, so that a run stopped in it leaves the step's line all the same,
// marked `cut` (`karo_os::steps`). Its own line is written at its end as ever.
pub(super) fn opened<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    began: SystemTime,
) -> karo_os::steps::Held {
    karo_os::steps::open(step, began, stopped(world, step, manifests))
}

// What writes the line of a `step` over `manifests` that a signal stopped: it names its crates as the step's own line would.
pub(super) fn stopped<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
) -> karo_os::steps::Write {
    let crates: Vec<String> = manifests.iter().map(|m| shown(world, m.as_ref())).collect();
    let mut fields = serde_json::Map::from_iter([("crates".to_owned(), json!(crates))]);
    scratched(world, step, &mut fields);
    steps::writer(&world.root, "rust", &world.make, fields)
}

// One step's line, written at its end: its crates by their directories from the tree's root, `began` its start, `code` how it went. Its
// `t` is its end, and it names the run's make target and the clone it ran in, by which the readers tie it to a Bash call. It feeds the
// task time breakdown (`make task-time`).
pub(super) fn wrote<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    began: SystemTime,
    code: i32,
) {
    write(
        world,
        step,
        manifests,
        (began, code),
        (None, None, None),
        &Compiled::default(),
    );
}

// The processor seconds this process and the children it has waited for have used so far; none where the system does not say.
fn used() -> Option<f64> {
    spent::of(Path::new("/proc/self/stat"))
}

// `go`, a stretch of a run over `manifests` that compiles and tests nothing, as the step `step`: a line only where it took as long as the
// world says one from ([`UNSAID`]), with the processor seconds it used (`cpu`), since its time by the clock is mostly how busy the
// machine was. A new `step` is one more that every builder pays for: its name goes in the `logged` of a row of
// `rust/gate/crates/checks/builder-steps.json`, judged by its reader (`docs/process/builder-step-checklist.md`).
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
pub(super) fn stretch<T>(
    world: &World,
    step: &str,
    manifests: &[PathBuf],
    go: impl FnOnce() -> T,
) -> T {
    let (began, before) = (karo_event_log::guards::event_log_hooks::began(), used());
    let held = opened(world, step, manifests, began);
    let got = go();
    drop(held);
    if began.elapsed().unwrap_or_default() >= world.unsaid {
        let crates: Vec<String> = manifests.iter().map(|m| shown(world, m)).collect();
        let mut fields = serde_json::Map::from_iter([("crates".to_owned(), json!(crates))]);
        if let Some((a, b)) = before.zip(used()) {
            fields.insert("cpu".into(), json!(spent::rounded(b - a)));
        }
        wrote_with(world, step, (began, 0), fields);
    }
    got
}

// The drive the run's builds write to, read from the folder itself (`builds_outside::drive`).
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive
fn drive(world: &World) -> String {
    let target = world.target_override.as_ref().map(PathBuf::from);
    karo_lane_facts::builds_outside::drive(target.as_ref().unwrap_or(&world.target))
}

// `wrote`, for a compile: its `compiled` count where cargo gave one, and its `units`.
pub(super) fn wrote_compiled<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    (began, code): (SystemTime, i32),
    compiled: &Compiled,
) {
    write(
        world,
        step,
        manifests,
        (began, code),
        (None, None, None),
        compiled,
    );
}

// A crate's `lint` line: `wrote_compiled`, with the lints a red pass named (`lint::named`), none on a green one.
pub(super) fn wrote_lint(
    world: &World,
    manifest: &Path,
    (began, code): (SystemTime, i32),
    compiled: &Compiled,
    lints: Option<&BTreeMap<String, usize>>,
) {
    let mut fields = serde_json::Map::new();
    fields.insert("crates".into(), json!([shown(world, manifest)]));
    compiled.write(&mut fields);
    fields.insert("drive".into(), json!(drive(world)));
    if let Some(lints) = lints {
        fields.insert("lints".into(), json!(lints));
    }
    wrote_with(world, "lint", (began, code), fields);
}

// `wrote`, naming the record of a test run caught past its bound (`alive`, `alive.rs`) and the kept output of a red one (`failed`,
// `failed.rs`) where there is one, and how many real `git` its tests started where they were counted (`git_starts.rs`).
pub(super) fn wrote_alive<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    (began, code): (SystemTime, i32),
    ran: (Option<&Path>, Option<&Path>, Option<usize>),
) {
    write(
        world,
        step,
        manifests,
        (began, code),
        ran,
        &Compiled::default(),
    );
}

// PROCESS: GATE_TIME_ATTRIBUTED.compile_by_crate
// A wait for a first compiler token: its `slot-wait` line, with what `line` says of the line it stood in. It is never marked `scratch`:
// the tokens are the machine's whatever the slot directory (`Slots::of`), so the wait is a real one, booked as any other.
pub(super) fn wrote_wait(world: &World, (began, code): (SystemTime, i32), line: &Line) {
    let mut fields: serde_json::Map<String, Value> = line.fields().into_iter().collect();
    fields.insert("crates".into(), json!([]));
    wrote_with(world, slot::STEP, (began, code), fields);
}

// A wait for a slot of a scratch directory is a measurement's own (`slot.rs`): marked, so the readers leave it out.
fn scratched(world: &World, step: &str, row: &mut serde_json::Map<String, Value>) {
    if world.slots.scratch && (step == slot::STEP || step == slot::USE) {
        row.insert("scratch".into(), json!(true));
    }
}

// What a step's line says of a suspend, said in the run's output too: whoever reads it sees a step of an hour that did no work.
pub(super) fn suspended(step: &str, row: &serde_json::Map<String, Value>) -> Option<String> {
    let slept = row.get("asleep")?.as_u64()?;
    Some(format!("rust-checks: the machine was suspended for {} min {} s of this {step} step - it did not hang, and its work took the rest of its time", slept / 60, slept % 60))
}

// `row` told ([`suspended`]) and written.
fn put(world: &World, step: &str, row: serde_json::Map<String, Value>) {
    suspended(step, &row)
        .iter()
        .for_each(|said| eprintln!("{said}"));
    let _ = append_row_with(&world.root, None, row, world.root.reader());
}

// One step's line with its own fields beside the common ones, such as the runs, red count and loads of `under_load.rs`.
pub(super) fn wrote_with(
    world: &World,
    step: &str,
    (began, code): (SystemTime, i32),
    fields: serde_json::Map<String, Value>,
) {
    let mut row = phase_row(
        "rust",
        step,
        (began, SystemTime::now()),
        code,
        &world.make,
        &world.root,
    );
    row.extend(fields);
    put(world, step, row);
}

fn write<P: AsRef<Path>>(
    world: &World,
    step: &str,
    manifests: &[P],
    (began, code): (SystemTime, i32),
    (alive, failed, git): (Option<&Path>, Option<&Path>, Option<usize>),
    compiled: &Compiled,
) {
    let crates: Vec<String> = manifests.iter().map(|m| shown(world, m.as_ref())).collect();
    let mut row = phase_row(
        "rust",
        step,
        (began, SystemTime::now()),
        code,
        &world.make,
        &world.root,
    );
    row.insert("crates".into(), json!(crates));
    // a filtered test run is a part of its crates' tests, kept as no green (`only.rs`), so its words are said
    let only = manifests
        .first()
        .map_or(&[][..], |m| world.only_of(m.as_ref()));
    if step == "test" && !only.is_empty() {
        row.insert("only".into(), json!(only.join(" ")));
    }
    scratched(world, step, &mut row);
    row.insert("drive".into(), json!(drive(world)));
    if let Some(alive) = alive {
        row.insert("alive".into(), json!(alive.display().to_string()));
    }
    if let Some(failed) = failed {
        row.insert("failed".into(), json!(failed.display().to_string()));
    }
    if let Some(git) = git {
        row.insert("git_starts".into(), json!(git));
    }
    compiled.write(&mut row);
    if let Some(cpu) = spent::since(began) {
        row.insert("cpu".into(), json!(cpu));
    }
    put(world, step, row);
}
