// The Rust crates' checks (`rust/gate/crates/checks/rust-tooling.md`: "lint", "format", "function cap"). Lint is clippy with
// `-D warnings` over each crate alone (`--no-deps`), the crates' `[lints.clippy]` denying `all` and `pedantic`; format is rustfmt;
// test is `cargo test`; cover is 100% of a crate's lines by its own tests, `cargo llvm-cov`. With no crate there is no work.
//
// The build goes outside the tree, into one directory for each tree. Cargo keys a path package's build by its name, so trees that
// shared a directory would share one test binary, and `make rust-test` could pass on another tree's code.

#![expect(
    clippy::format_collect,
    reason = "a listing's lines are short, and the map reads as the text it writes"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::Reply;
use fancy_regex::Regex;
use karo_gate_core::measure::time_kind;

mod across;
mod again;
mod alive;
mod assertline;
mod cache_servers;
mod changed;
mod comments;
mod cover;
mod dead;
mod drain;
mod drive;
mod failed;
mod fill;
mod fmtfile;
mod fn_length;
mod git_starts;
mod given_back;
mod held_crates;
mod kept;
mod left;
mod light;
mod lint;
mod manifests;
mod named;
mod nice;
mod once;
mod only;
mod own_writes;
mod phase;
mod reaching;
mod run;
mod runlock;
mod shared;
mod side;
mod slot;
mod spent;
mod stale;
mod standing;
mod start;
mod target_lock;
mod times;
mod tmpfs;
mod under_load;
mod unwired;
mod words;
use cover::{covered_each, uncovered_each};
use dead::dead_public;
use karo_gate_rustc_base::{crates, rust_sources, rust_text, unit_tests_only};
#[cfg(test)]
use kept::{content_ids, relative, verdict_key};
use kept::{kept_reads, undeclared, undeclared_refusal, Kept, Reads, Told, Verdict};
use manifests::{family, features, features_but, names_itself};
use once::{Built, Part};
use run::{
    cargo, cargo_call, cargo_current, cargo_in, cargo_small, leak_checked, run, run_in, run_seen,
    tested, tests_tmp, Ran,
};
use words::{fix_for, parse, COMMANDS};

// The name each run is recorded under for `make tool-yield` (`usage_log`).
const USAGE_LOG_TOOL: &str = "rust_checks";
fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BUILD_HASH: LazyLock<Regex> = LazyLock::new(|| re(r"Cs[0-9A-Za-z]+_|17h[0-9a-f]{16}E"));

// Where everything runs, read once from the environment.
pub struct World {
    // The tree, and the environment the checks read their variables from: the process's own in a run; in a test the one the test gives,
    // so that nothing a session exports reaches it.
    root: karo_text::env::Rooted,
    target: PathBuf,
    cargo: String,
    path_dir: PathBuf,
    target_override: Option<String>,
    no_reuse: bool,
    hamlet_features: String,
    hamlet_bin: String,
    hamlet_dev: bool,
    hamlet_args: String,
    hamlet_spec: String,
    cover_work: Option<PathBuf>,
    // The run's make target, which each step's phase line names (`phase.rs`).
    make: String,
    // The span from which a step that only reads or waits has a phase line (`phase.rs`'s `UNSAID`).
    unsaid: std::time::Duration,
    // when the program began, for a step whose line spans all it did
    began: std::time::SystemTime,
    // Says a line at once on the run's own output, and not at its end (`again.rs`).
    at_once: Box<dyn Fn(&str) + Send + Sync>,
    // The machine's build slots, one held around each cargo call that compiles (`slot.rs`).
    slots: slot::Slots,
    // The small lane beside them, for a test build of one crate alone (`slot.rs`, `kept/alone.rs`).
    small: slot::Slots,
    // The critical slots beside them, for a build on the critical path alone (`slot/critical.rs`): none for a run not marked
    // `KARO_BUILD_CRITICAL`.
    critical: slot::Slots,
    // A `test` run's filter words (`--only`, `make rust-test ONLY=`, `only.rs`), handed to each test binary. Such a run is kept as no
    // crate's green and its `test` Phase line is marked. Empty for every other run.
    only: Vec<String>,
    // Each crate's own filter words, by manifest, in place of `only` in a `test --reaching` run (`only.rs`'s `only_of`).
    each: BTreeMap<PathBuf, Vec<String>>,
    // The crates a `test --reaching` run only compiles (`check`) beside the ones it tests, in the same wait (`once.rs`).
    beside: Vec<String>,
    // The place kept from one of the run's builds to the next (`slot/stay.rs`).
    stay: slot::stay::Stay,
    // What the run's joined builds named, for a crate's own build after one (`kept/twice.rs`).
    together: kept::twice::Together,
    // A `test` or `lint` run's revision (`--own`, `make rust-test RUST_OWN=`, `make static LINT_OWN=`, `changed.rs`): only the crates
    // whose own files changed since its merge base with HEAD are tested or linted. None for every other run.
    own: Option<String>,
    // Whether a coverage run over the same crates follows a `test` run (`--cover-next`, `kept/part.rs`).
    cover_next: bool,
    // What a `test --reaching` run read of the tree to pick its tests (`reaching.rs`), so that it reads it no second time.
    read: Option<Kept>,
    // Whether the test runs' TMPDIR is a tmpfs in namespaces of their own (`tmpfs.rs`; `KARO_TESTS_TMPFS=0` turns it off).
    tmpfs: tmpfs::Tmpfs,
    // The compiler cache the trees share (`shared.rs`).
    shared: shared::Shared,
}

fn own(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// Each file's lines that no test ran, and the first line of each function that no test called: the one reader of the coverage floor. A
// closure never called counts though its line runs, as it does in llvm-cov's own `--fail-under-lines` summary.
fn lcov_missed(text: &str) -> BTreeMap<String, Vec<u32>> {
    let mut lines: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let mut calls: BTreeMap<(String, u32, String), u64> = BTreeMap::new();
    let mut path = String::new();
    let mut starts: BTreeMap<String, u32> = BTreeMap::new();
    for line in text.lines() {
        if let Some(p) = line.strip_prefix("SF:") {
            p.clone_into(&mut path);
            starts.clear();
        } else if let Some((at, name)) = line.strip_prefix("FN:").and_then(|r| r.split_once(',')) {
            starts.insert(name.to_owned(), at.parse().unwrap_or(0));
        } else if let Some((n, name)) = line.strip_prefix("FNDA:").and_then(|r| r.split_once(',')) {
            if let Some(at) = starts.get(name) {
                let slot = calls
                    .entry((
                        path.clone(),
                        *at,
                        BUILD_HASH.replace_all(name, "").into_owned(),
                    ))
                    .or_default();
                *slot = (*slot).max(n.parse().unwrap_or(0));
            }
        } else if let Some((at, n)) = line.strip_prefix("DA:").and_then(|r| r.split_once(',')) {
            if n.split(',').next() == Some("0") {
                lines
                    .entry(path.clone())
                    .or_default()
                    .insert(at.parse().unwrap_or(0));
            }
        }
    }
    for ((p, at, _), n) in calls {
        if n == 0 {
            lines.entry(p).or_default().insert(at);
        }
    }
    lines
        .into_iter()
        .map(|(p, v)| (p, v.into_iter().collect()))
        .collect()
}

fn tail(text: &str) -> &str {
    let at = text.char_indices().rev().nth(3999).map_or(0, |(i, _)| i);
    &text[at..]
}

fn check(world: &World, cmd: &str, manifest: &Path, formatting_check: bool) -> Ran {
    match cmd {
        // No content ids here, so each pass counts as a wide compile, though it is held in the small lane all the same. A run's own lint
        // goes through `stepped`, which hands the ids on (`lint.rs`).
        "lint" => lint::linted(world, manifest, None).0,
        "test" | "test-counters" | "test-no-counters" => tested(world, cmd, manifest, false).0,
        "hamlet" => {
            // `HAMLET_BIN` runs another of the crate's binaries, and `HAMLET_DEV` runs it in the dev profile: the work-budget review counts
            // a building map's work with `l7r-building-maps`, whose dev build shares the test builds' dependencies where a release build would
            // start from nothing.
            let mut args = vec!["run"];
            if !world.hamlet_dev {
                args.push("--release");
            }
            args.push("--quiet");
            if !world.hamlet_features.is_empty() {
                args.extend(["--features", world.hamlet_features.as_str()]);
            }
            args.extend(["--bin", world.hamlet_bin.as_str()]);
            let after: Vec<&str> = if world.hamlet_args.is_empty() {
                vec![world.hamlet_spec.as_str()]
            } else {
                world.hamlet_args.split_whitespace().collect()
            };
            cargo(world, &args, manifest, &after)
        }
        "dead" => {
            let dead = dead_public(&world.root, manifest);
            let why: String = dead
                .iter()
                .flat_map(|n| {
                    [
                        "  pub fn ",
                        n.as_str(),
                        ": nothing in Rust calls it - delete it, or call it\n",
                    ]
                })
                .collect();
            Ran {
                code: i32::from(!dead.is_empty()),
                stdout: String::new(),
                stderr: why,
            }
        }
        "cover" => {
            let (mut got, said) = covered_each(world, &[&manifest.to_path_buf()], None);
            eprint!("{said}");
            cover_ran(&got.remove(manifest).unwrap_or_default())
        }
        _ if formatting_check => cargo(world, &["fmt", "--check"], manifest, &[]),
        // a message the pass put on a line of its own is named here, where it is written, and not first by a landing's coverage run
        _ => assertline::format_crate(world, manifest),
    }
}

// The `cargo test` words of a test run: the counting build has every feature, the counting-free one every feature but `counters`. With
// `no_run`, the words of its build alone, which is the same build, so the run then finds it fresh.
fn test_args(cmd: &str, manifest: &Path, no_run: bool) -> Vec<String> {
    let mut args = own(&["test"]);
    if no_run {
        args.push("--no-run".to_owned());
    }
    args.push("--quiet".to_owned());
    match cmd {
        "test-counters" => args.push("--all-features".to_owned()),
        "test-no-counters" => args.extend(features_but(manifest, "counters")),
        _ => {}
    }
    args
}

// A crate's test build in cargo's own words, in the lane it was `told`, its `build` line written.
fn test_built(world: &World, cmd: &str, manifest: &Path, told: &Told) -> Ran {
    let mut words = test_args(cmd, manifest, true);
    // counted (`phase::counted`): its JSON is read and taken out, so a failure still reads as cargo's
    words.extend(own(&[phase::JSON, run::TESTS]));
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::opened(world, "build", &[manifest], began);
    // a link that fails on the mixed state a killed build left is healed and asked once more (`stale.rs`)
    let (built, count) = phase::counted(stale::built(world, &args, manifest, told));
    phase::wrote_compiled(world, "build", &[manifest], (began, built.code), &count);
    built
}

// `check`, with its phase line written where it is a step of its own (`phase::step_of`). The line is written here, in `answer_wide`'s
// loop, and not inside `check`, whose coverage run writes its own lines (`cover.rs`).
//
// A test run's build is timed apart from its tests. The `cargo test` run here is a fresh run's or `test-no-counters`'s, and would
// compile inside its one call. So its build is asked first, `--no-run` with the run's own words, and booked `build`; the run then finds
// it fresh and is booked `test`. A build that fails is the crate's answer, in cargo's own words, and nothing runs after it.
//
// `built` says that the binary key's build ran and passed but named no binary. It wrote the `build` line already, and the run compiles
// nothing, so no build is asked again. Where that build failed, `once.rs` has asked it again already, and this is not reached.
//
// A lint is told its lane pass by pass (`lint.rs`), from the run's content ids (`inputs`), inside the span of its `lint` line.
fn stepped(
    world: &World,
    cmd: &str,
    manifest: &Path,
    formatting_check: bool,
    (built, told): (bool, &Told),
    inputs: Option<&Kept>,
) -> Ran {
    if phase::step_of(cmd) == Some("test") && !built {
        let built = test_built(world, cmd, manifest, told);
        if built.code != 0 {
            return built;
        }
    }
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::step_of(cmd).map(|step| phase::opened(world, step, &[manifest], began));
    if cmd == "lint" {
        let (done, count) = lint::linted(world, manifest, inputs);
        // a red lint names its lints on its line (`lint::named`)
        let lints = (done.code != 0).then(|| lint::named(&done.stderr));
        phase::wrote_lint(world, manifest, (began, done.code), &count, lints.as_ref());
        return done;
    }
    if cmd == "check" {
        return reaching::compiled(world, manifest, inputs);
    }
    let (mut done, caught, starts) = match phase::step_of(cmd) {
        // a test run past its bound is recorded alive, and its record named on its line (`alive.rs`)
        Some("test") => {
            let (done, caught, starts) = tested(world, cmd, manifest, true);
            (done, caught, Some(starts))
        }
        _ => (check(world, cmd, manifest, formatting_check), None, None),
    };
    if let Some(step) = phase::step_of(cmd) {
        // a red test run's output is kept and named (`failed.rs`)
        let failed = (step == "test")
            .then(|| failed::keep(world, manifest, &mut done))
            .flatten();
        phase::wrote_alive(
            world,
            step,
            &[manifest],
            (began, done.code),
            (caught.as_deref(), failed.as_deref(), starts),
        );
    }
    done
}

// PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full
// A crate's coverage verdict: each file with the lines no test reaches, and what its run says: the step a red one failed at
// (`cover/red.rs`), and the `SLOW` line of tests past their bound, green or red (`alive.rs`). Those words are the crate's own output, so they stand under its `FAILED` line wherever the check's output is kept.
fn cover_ran((got, why): &(cover::Missed, String)) -> Ran {
    let listing: String = got
        .iter()
        .map(|(p, v)| {
            format!(
                "{p} - lines no test reaches: {}\n",
                v.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    Ran {
        code: i32::from(!got.is_empty()),
        stdout: listing,
        stderr: why.clone(),
    }
}

// A crate's directory as the checks name it, from the tree's root.
fn shown(world: &World, manifest: &Path) -> String {
    let dir = manifest.parent().unwrap_or(&world.root);
    dir.strip_prefix(&world.root)
        .unwrap_or(Path::new(""))
        .display()
        .to_string()
}

// A green result kept. Only a check's is: `make format` rewrites the files its key was read from. A coverage pass keeps the crate's
// tests' green too, where those are all its `cargo test` runs.
fn keep_green(
    world: &World,
    cmd: &str,
    manifest: &Path,
    verdict: Verdict,
    inputs: Option<&Kept>,
    formatting_check: bool,
) {
    if cmd == "format" && !formatting_check {
        return;
    }
    // a filtered run is a part of the crate's tests: kept as that part's green, never the crate's (`kept/part.rs`)
    if !world.only_of(manifest).is_empty() {
        return verdict.keep_part(world, manifest, inputs);
    }
    verdict.keep();
    if let Some(k) = inputs.filter(|_| cmd == "cover" && unit_tests_only(manifest)) {
        Verdict::keep_tests(world, manifest, k);
    }
}

// The runs of every owed crate that go together rather than a crate at a time: the coverage, the tests (`side.rs`), and the lint: where
// `wide` is not 0, `wide` passes at once in one wide slot (`lint/wide.rs`), else on the critical path, in turn on one place
// (`once.rs`). A counting-free run (`test-no-counters`) keeps no result, and goes a crate at a time.
fn owed_together(
    world: &World,
    cmd: &str,
    asked: &[(&PathBuf, Option<(Verdict, bool)>)],
    (inputs, wide): (Option<&Kept>, usize),
) -> BTreeMap<PathBuf, Ran> {
    match cmd {
        "lint" if wide > 0 => lint::wide::linted_side_by_side(world, &owed_of(asked), wide),
        "lint" if world.critical.count > 0 => once::lints(world, &owed_of(asked), inputs),
        "cover" => owed_coverage(world, asked, inputs)
            .into_iter()
            .map(|(m, got)| (m, cover_ran(&got)))
            .collect(),
        "test" | "test-counters" => side::tests_side_by_side(world, asked),
        _ => BTreeMap::new(),
    }
}

// The coverage of every crate whose kept result does not stand, run together, each kept by its instrumented binary too.
fn owed_coverage(
    world: &World,
    asked: &[(&PathBuf, Option<(Verdict, bool)>)],
    inputs: Option<&Kept>,
) -> BTreeMap<PathBuf, (cover::Missed, String)> {
    let (got, said) = covered_each(world, &owed_of(asked), inputs);
    eprint!("{said}");
    got
}

// The crates whose kept result does not stand.
fn owed_of<'a>(asked: &[(&'a PathBuf, Option<(Verdict, bool)>)]) -> Vec<&'a PathBuf> {
    asked
        .iter()
        .filter(|(_, a)| a.as_ref().is_some_and(|(_, stands)| !stands))
        .map(|(m, _)| *m)
        .collect()
}

// A green test run's line for its crate: the first binary's summary, or a filtered run's count. A filter that ran no test is made its
// crate's failure (`only.rs`).
fn test_line(only: &[String], cmd: &str, shown: &str, done: &mut Ran, stdout: &mut String) {
    if done.code != 0 {
        return;
    }
    if !only.is_empty() {
        only::judge(only, shown, done, stdout);
    } else if cmd.starts_with("test") {
        if let Some(summary) = done.stdout.lines().find(|l| l.starts_with("test result:")) {
            let _ = writeln!(stdout, "rust-checks: {cmd} on {shown}: {summary}");
        }
    }
}

// `answer_wide` with no lint in a wide slot: the tests' form.
#[cfg(test)]
fn answer(world: &World, cmd: &str, named: &[String], formatting_check: bool) -> Reply {
    answer_wide(world, cmd, named, formatting_check, 0)
}

// Each crate of a run with its kept result, asked: none where `test-counters` passes over it.
type Asked<'a> = Vec<(&'a PathBuf, Option<(Verdict, bool)>)>;

// The refusal of a test run over a crate that declares a read of `specs/`, whose sources read the tree undeclared, or whose readers are not all named.
fn unread(world: &World, reads: Option<Reads>, found: &[PathBuf]) -> Option<Reply> {
    if reads != Some(Reads::Tests) {
        return None;
    }
    if let Some(refused) = kept::specs::refused(world, found) {
        return Some(refused);
    }
    let blind = undeclared(found);
    if !blind.is_empty() {
        return Some(undeclared_refusal(world, &blind));
    }
    kept::readers_refused(&world.root, found)
}

// What a run has said so far, and its crates red and left to the coverage run after it.
struct Said {
    stdout: String,
    stderr: String,
    bad: usize,
    left: usize,
}

impl Said {
    // A crate whose kept result stands.
    fn stood(
        &mut self,
        world: &World,
        (cmd, manifest, shown): (&str, &Path, &str),
        verdict: &Verdict,
        inputs: Option<&Kept>,
    ) {
        let line = verdict.line(world.only_of(manifest), cmd, shown);
        self.stdout.push_str(&line);
        if verdict.left {
            self.left += 1;
        } else {
            across::mark(world, cmd, manifest, inputs);
        }
    }

    // A crate's run ended: its lines, and its green kept or its red counted.
    fn ended(
        &mut self,
        world: &World,
        (cmd, manifest, shown): (&str, &Path, &str),
        (verdict, mut done): (Verdict, Ran),
        (inputs, formatting_check): (Option<&Kept>, bool),
    ) {
        if cmd == "hamlet" {
            self.stdout.push_str(&done.stdout);
        }
        let only = world.only_of(manifest);
        if only::by_name(only) {
            self.stdout
                .push_str(&only::answered(only, shown, &done.stdout).unwrap_or_default());
        } else {
            test_line(only, cmd, shown, &mut done, &mut self.stdout);
        }
        if done.code == 0 {
            // a run past its bound says what it stood in on a green crate too (`alive.rs`'s `SLOW`)
            self.stdout.push_str(&alive::slow_lines(&done.stderr));
            // a run that left a process holding its pipe is red, and its HELD line shown with the red output below, so a green crate has
            // none to say
            // a pass that only a rerun gave is kept as no green, so the next run that asks for the crate runs the test
            if let Some(line) = again::passed(&done) {
                let _ = writeln!(self.stdout, "{line}");
                return;
            }
            keep_green(world, cmd, manifest, verdict, inputs, formatting_check);
            across::mark(world, cmd, manifest, inputs);
            return;
        }
        kept::after_red(world, cmd, manifest, inputs);
        self.bad += 1;
        let _ = writeln!(
            self.stderr,
            "rust-checks: {cmd} FAILED on {shown}\n{}{}",
            done.stdout, done.stderr
        );
    }
}

// The run's answer. A lint's passes go `wide` at once in one wide slot, where `wide` is not 0 (`lint/wide.rs`).
fn answer_wide(
    world: &World,
    cmd: &str,
    named: &[String],
    formatting_check: bool,
    wide: usize,
) -> Reply {
    let (found, mut stdout) = held_crates::kept(&world.root, crates(&world.root, named));
    if found.is_empty() && world.beside.is_empty() {
        return held_crates::nothing(&stdout, cmd);
    }
    let reads = kept_reads(cmd);
    if let Some(refused) = unread(world, reads, &found) {
        return refused;
    }
    // the crates only compiled beside the tests, read with them: a compile's keys read no file for a test's sake
    let (beside, left_out) = if world.beside.is_empty() {
        (Vec::new(), String::new())
    } else {
        held_crates::kept(&world.root, crates(&world.root, &world.beside))
    };
    let inputs = reads.map(|r| {
        if let Some(read) = &world.read {
            return Kept {
                reads: r,
                ..read.clone()
            };
        }
        phase::stretch(world, "kept-read", &found, || {
            Kept::read(world, cmd, r, &[&found[..], &beside[..]].concat())
        })
    });
    let compiles = inputs.as_ref().filter(|_| !beside.is_empty());
    let compiles = compiles.map(|k| Kept {
        reads: Reads::Source,
        ..k.clone()
    });
    let inputs = inputs.as_ref();
    // under `--own`, only the crates whose own files changed, not those built on them (`changed.rs`)
    let found = match changed::pick(world, cmd, inputs, found) {
        Ok(picked) => {
            stdout.push_str(&picked.line);
            // a crate tested only for a file it reads is tried on the program that stands (`standing.rs`)
            let (left, said) = standing::passed(world, picked.found, &picked.reading, inputs);
            stdout.push_str(&said);
            left
        }
        Err(why) => {
            return Reply {
                stdout,
                stderr: why,
                code: 1,
            }
        }
    };
    // before anything is built (`unwired.rs`), and of the crates left to run alone, not of every one the pick was made from
    if let Some(refused) = unwired::refused(world, cmd, found.iter().chain(&beside)) {
        return Reply {
            stdout: stdout + &refused.stdout,
            ..refused
        };
    }
    let tests = Part {
        cmd,
        found: &found,
        inputs,
    };
    let compiled = compiles.as_ref().map(|k| Part {
        cmd: "check",
        found: &beside,
        inputs: Some(k),
    });
    // every crate's kept result is asked first, so that what the rest owe is built together and run side by side
    // (a promotion's a family at a time, `side.rs`)
    let (mut built, compiles_built) = side::family_by_family(world, tests, compiled)
        .unwrap_or_else(|| {
            let parts: Vec<Part> = std::iter::once(tests).chain(compiled).collect();
            let mut each = once::built(world, &parts, None).into_iter();
            let mut built = each.next().unwrap_or_default();
            let ran = owed_together(world, cmd, &built.asked, (inputs, wide));
            built.done.extend(ran);
            (built, each.next())
        });
    let mut reply = finished(world, tests, &mut built, formatting_check, stdout);
    if cmd == "test" && reply.code == 0 {
        reply.stdout.push_str(&fill::filled(world));
    }
    if let Some((part, mut built)) = compiled.zip(compiles_built) {
        let compiled = finished(world, part, &mut built, false, left_out);
        reply.stdout.push_str(&compiled.stdout);
        reply.stderr.push_str(&compiled.stderr);
        reply.code = reply.code.max(compiled.code);
    }
    reply
}

// A part of a run once its builds and the tests run together are done (`built`): each crate's line, what is still to run a crate at a
// time, and the closing lines. `stdout` is what the run has said already.
fn finished(
    world: &World,
    part: Part<'_, '_>,
    built: &mut Built<'_>,
    formatting_check: bool,
    stdout: String,
) -> Reply {
    let (cmd, inputs) = (part.cmd, part.inputs);
    let mut said = Said {
        stdout,
        stderr: String::new(),
        bad: 0,
        left: 0,
    };
    for (manifest, ask) in std::mem::take(&mut built.asked) {
        let shown = shown(world, manifest);
        let Some((verdict, stands)) = ask else {
            let _ = writeln!(
                said.stdout,
                "rust-checks: test-counters passes over {shown} - no counters feature, so its counting build is its default one"
            );
            continue;
        };
        let at = (cmd, manifest.as_path(), shown.as_str());
        if let Some(line) = built.across.get(manifest) {
            said.stdout.push_str(line);
            continue;
        }
        if stands {
            said.stood(world, at, &verdict, inputs);
            continue;
        }
        let line = kept::readers_said(world.only_of(manifest), cmd, &shown, &verdict.readers);
        said.stdout.push_str(&line);
        let lane = (verdict.built, &verdict.told);
        let done = built
            .done
            .remove(manifest)
            .unwrap_or_else(|| stepped(world, cmd, manifest, formatting_check, lane, inputs));
        said.ended(world, at, (verdict, done), (inputs, formatting_check));
    }
    let counts = (part.found.len() - said.left, said.bad);
    summed(world, cmd, counts, said.stdout, said.stderr)
}

// The run's closing lines: red with the fix where a crate failed, else the clean count.
fn summed(
    world: &World,
    cmd: &str,
    (found, bad): (usize, usize),
    mut stdout: String,
    mut stderr: String,
) -> Reply {
    if bad > 0 {
        let _ = writeln!(
            stderr,
            "rust-checks: {bad} crate(s) failed {cmd} - {}",
            fix_for(cmd)
        );
        return Reply {
            stdout,
            stderr,
            code: 1,
        };
    }
    let _ = writeln!(stdout, "rust-checks: {cmd} clean on {found} crate(s)");
    stdout.push_str(&only::noted(world));
    Reply {
        stdout,
        stderr,
        code: 0,
    }
}

// `uncovered --crate X`: the crates' unreached lines as JSON, by file.
fn uncovered_json(world: &World, named: &[String]) -> Reply {
    let mut all: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let found = crates(&world.root, named);
    let (got, said) = uncovered_each(world, &found.iter().collect::<Vec<_>>());
    eprint!("{said}");
    all.extend(got.into_values().flatten());
    Reply {
        stdout: serde_json::to_string(&all).unwrap_or_default() + "\n",
        stderr: String::new(),
        code: 0,
    }
}

fn cargo_exe(installed: &Path) -> String {
    if installed.is_file() {
        installed.display().to_string()
    } else {
        "cargo".to_owned()
    }
}

// The run's target directory: the one `CARGO_TARGET_DIR` gives, where it is not empty, else the tree's in the home cache. The run lock
// and its record (`runlock.rs`) and the coverage families' directories are written under it too, so they must stand
// where cargo builds: a run given a scratch target would otherwise write them under the home cache, which it never builds in.
fn target_of(home: &Path, tree: &str, set: Option<&str>) -> PathBuf {
    set.filter(|s| !s.is_empty()).map_or_else(
        || home.join(".cache/l7r-cargo-target").join(tree),
        PathBuf::from,
    )
}

fn world_here(make: String) -> World {
    let began = karo_event_log::guards::event_log_hooks::began();
    let tree = std::env::var_os("KARO_GATE_TREE").map_or_else(crate::top, PathBuf::from);
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let name = tree
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let cargo_bin = home.join(".cargo/bin/cargo");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let root = karo_text::env::Rooted::process(tree.clone());
    nice::at_start(&root, 0, &nice::to_stderr);
    let [slots, small, critical] = slot::critical::sets(&root, &home);
    let set = std::env::var("CARGO_TARGET_DIR").ok();
    let target = target_of(&home, &name, set.as_deref());
    let shared = shared::Shared::of(&tree, &slots.dir, &home, Path::new("/proc"));
    World {
        shared,
        slots,
        small,
        critical,
        target,
        cargo: cargo_exe(&cargo_bin),
        path_dir: home.join(".cargo/bin"),
        target_override: set,
        // Set by the make escape `FRESH=1 REASON="..."`, which records why, and by `make done FULL=1`, which has a logged path of its
        // own. A person asks for a fresh run through one of those, so that reuse is not turned off without a word.
        no_reuse: !var("KARO_RUST_FRESH").is_empty(),
        hamlet_features: var("HAMLET_FEATURES"),
        hamlet_bin: Some(var("HAMLET_BIN"))
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "hamlet".to_owned()),
        hamlet_dev: !var("HAMLET_DEV").is_empty(),
        hamlet_args: var("HAMLET_ARGS"),
        hamlet_spec: var("HAMLET_SPEC"),
        cover_work: std::env::var_os("KARO_RUST_COVER_WORK").map(PathBuf::from),
        make,
        unsaid: phase::UNSAID,
        began,
        at_once: Box::new(again::to_stdout),
        tmpfs: tmpfs::Tmpfs::of(&|k| std::env::var(k).ok()),
        root,
        only: Vec::new(),
        each: BTreeMap::new(),
        beside: Vec::new(),
        stay: slot::stay::Stay::default(),
        together: kept::twice::Together::default(),
        own: None,
        cover_next: false,
        read: None,
    }
}

// Each `--crate` word is resolved first (`named.rs`): a bare name that one crate bears is that crate, and any other miss is refused with
// the `CRATE=` to pass. The lines saying what resolved open the reply.
fn dispatch(world: &World, args: &[String]) -> Reply {
    match named::resolve(&world.root, args) {
        Ok((args, said)) => {
            let mut reply = routed(world, &args);
            reply.stdout.insert_str(0, &said);
            reply
        }
        Err(why) => Reply {
            stdout: String::new(),
            stderr: why,
            code: 2,
        },
    }
}

fn routed(world: &World, args: &[String]) -> Reply {
    // the format a builder's checks begin with: the changed files of the crates named
    if args.iter().any(|a| a == fmtfile::CHANGED) {
        return fmtfile::format_changed(world, args);
    }
    // `make format FILE=<path>` (`fmtfile.rs`): the files named, alone
    if args.iter().any(|a| a == "--file") {
        return fmtfile::format_files(world, args);
    }
    // `test-times` times tests and keeps no result, so it is not one of the checks `parse` reads
    if args.first().map(String::as_str) == Some("test-times") {
        let mut rest = args.to_vec();
        "test".clone_into(&mut rest[0]);
        let git = rest.iter().any(|a| a == git_starts::FLAG);
        rest.retain(|a| a != git_starts::FLAG);
        if let Some((_, named, false)) = parse(&rest).filter(|_| only::of(&rest).is_empty()) {
            if git && !named.is_empty() {
                return git_starts::rows(world, &named);
            }
            let timed = times::test_times(world, &named, times::BAR, times::RUNS);
            return time_kind::headed(args, false, timed);
        }
    }
    let Some((cmd, named, flag)) = parse(args) else {
        return Reply {
            stdout: String::new(),
            stderr: only::uncrated(args).unwrap_or_else(|| format!(
                "usage: karo-gate rust {{{}}} [--crate DIR]... [--check]\n       karo-gate rust lint --fix --crate DIR...\n       karo-gate rust lint [--crate DIR]... [--own REV] --wide\n       karo-gate rust test --crate DIR... --only \"FILTER ...\"\n       karo-gate rust test [--crate DIR]... --own REV\n       karo-gate rust format --file PATH... [--check]\n       karo-gate rust test-times [--git] --crate DIR...\n       karo-gate rust fn-length --base REV | --held | --all\n",
                COMMANDS.join(",")
            )),
            code: 2,
        };
    };
    if cmd == "uncovered" {
        uncovered_json(world, &named)
    } else if args.iter().any(|a| a == "--fix") {
        lint::fix::run(world, &named)
    } else {
        answer_wide(world, cmd, &named, flag, lint::wide::width(world, args))
    }
}

// The run's lock (`rustc/runlock.rs`): a check holds every directory it writes for its whole length. The checks of its own run (the
// outermost `make`) share it, and another run's wait for it.
fn locked_dispatch(world: &World, args: &[String], taker: &runlock::Taker) -> Reply {
    let mut words = args.to_vec();
    if let Some(first) = words.first_mut().filter(|w| *w == "test-times") {
        "test".clone_into(first);
        words.retain(|a| a != git_starts::FLAG);
    }
    // a usage error writes nothing, and nor does a one-file format (`--file`, which `parse` does not read): neither takes the lock
    if parse(&words).is_none() {
        return dispatch(world, args);
    }
    let held = phase::stretch(world, "lock-wait", &[], || {
        runlock::take(&runlock::dirs_of(world), taker, &args[0], &mut |line| {
            eprint!("{line}");
        })
    });
    match held {
        Ok(_held) => {
            phase::stretch(world, "shared-began", &[], || world.shared.began(world));
            let reply = kept::same_code::around(world, &args[0], &|| dispatch(world, args));
            world.shared.ended(world);
            reply
        }
        Err(why) => Reply {
            stdout: String::new(),
            stderr: why,
            code: 1,
        },
    }
}

// `karo-gate rust <cmd> [--crate DIR]... [--check]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let cmd = args.first().map_or("", String::as_str);
    let tree = || std::env::var_os("KARO_GATE_TREE").map_or_else(crate::top, PathBuf::from);
    // the steps that compile nothing, and a light builder's tree, which compiles nothing (`light.rs`): no lock, no world
    if let Some(said) = light::unbuilt(&tree, cmd, args.get(1..).unwrap_or_default()) {
        return said;
    }
    let taker = runlock::Taker::here();
    // a load run (`under_load.rs`) joins no run's lock: its copies' own checks are runs of its make
    if cmd == under_load::STEP {
        let world = world_here(phase::run_target(&taker.run_what, cmd));
        let warden = std::env::var_os(under_load::WARDEN).is_some();
        let knobs = under_load::Knobs::here();
        return under_load::entry(
            &world,
            &args[1..],
            &knobs,
            warden,
            Box::new(std::io::stdin()),
        );
    }
    // a launcher's own cargo call, which its builder's run may stand beside: no lock
    if cmd == shared::TOOL {
        let mut world = world_here(phase::run_target(&taker.run_what, cmd));
        let shared = std::mem::take(&mut world.shared);
        return shared::tool(&world, shared, &args[1..]);
    }
    let run = || {
        checks(
            args,
            cmd,
            &|| world_here(phase::run_target(&taker.run_what, cmd)),
            &taker,
        )
    };
    drive::run(&world_here(String::new()).target, &run, &|line| {
        eprint!("{line}");
    })
}

// A run of the checks over the world `here` reads (`cli`'s, from the environment; a test's, a scratch tree).
fn checks(args: &[String], cmd: &str, here: &dyn Fn() -> World, taker: &runlock::Taker) -> Reply {
    // the filter is read from the arguments alone, never from the environment: make exports `ONLY=` to every recipe, and only
    // `make rust-test` hands it on
    let world = World {
        only: only::of(args),
        own: changed::of(args),
        cover_next: args.iter().any(|a| a == kept::part::FLAG),
        ..here()
    };
    // a run filtered to the tests a change reaches (`reaching.rs`) runs in a world made here, with its own filters and no revision
    let part = |only: Vec<String>| World {
        only,
        own: None,
        ..here()
    };
    let then = |w: &World, a: &[String]| locked_dispatch(w, a, taker);
    let reply = reaching::routed(&world, cmd, args, &part, &then)
        .unwrap_or_else(|| locked_dispatch(&world, args, taker));
    crate::stamp::record_for(
        &world.root,
        USAGE_LOG_TOOL,
        if reply.code == 0 { "passed" } else { "refused" },
    );
    reply
}

#[cfg(test)]
mod tests;
