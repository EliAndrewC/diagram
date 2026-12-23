// A CHANGED CRATE'S OWN TESTS THAT REACH ITS CHANGE: `make builder-checks`' tests, `l7r-gate rust test --reaching --crate <dirs>`.
// Running every test of each changed crate cost over an hour of test time in a day of builders' checks, and a selection by reach was
// modeled to save over a quarter of it and to miss none of the 29 real reds whose tests were found
// (`docs/records/measurements/2026-12-18/489-t70-own-crate-selection/results.md`).
//
// Each named crate runs its tests that reach what changed since the tree's own start, or since develop's merge base where the tree has
// none kept, and the tests it declares read the tree (`readers`). The reach is `kept/reach.rs`'s `own`: the selection `test
// --dependents` makes for the crates built on a changed one, here with the crate's test modules read too. A crate none of whose tests
// is either is compiled, as no other step builds it.
//
// THE CRATE RUNS WHOLE where the scan of its sources cannot follow the change: a file of it that is no Rust source under `src/` (its
// manifest, `build.rs`, `tests/`, a data file), a workspace manifest, or a file it compiles in, whether of it or of a crate it builds
// from; a declared read moved where it names no readers; a test outside its library (`library_tests_only`); a changed line of any crate
// here that no rule names; or where every test is picked, so that its green is kept as the crate's.
//
// WHAT IT MISSES is `kept/reach.rs`'s list - a function passed by name uncalled, one called from a `static`, a trait's function the
// language calls (`Display::fmt`, `Drop::drop`) - so a green here is no crate's green: the correctness tier runs each changed crate
// whole (`make rust-changed`) before develop moves. `make rust-test CRATE=` is the whole run by hand.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::dependents::{self, base_of, first_three, named_of};
use super::kept::{self, declared_readers, depended, rel_dir, Kept};
use super::{changed, crates, named, phase, shown, Ran, Told, World};
use crate::Reply;

// The flag: a `test` run's alone.
pub(super) const FLAG: &str = "--reaching";

// The words of a crate's compile alone (`check`).
pub(super) const WORDS: [&str; 3] = ["check", "--all-targets", "--quiet"];

// One crate's check, its `Phase` line counting the crates it compiled, in the lane its telling gives (`kept/alone.rs`). After a joined
// build (`kept/joined.rs`) it has nothing left to compile. Where none was joined, the first crate after an edit compiles the edited one
// too and is wide, and each after it compiles itself alone and need not wait for a wide slot.
pub(super) fn compiled(world: &World, manifest: &Path, inputs: Option<&Kept>) -> Ran {
    let began = std::time::SystemTime::now();
    let told = inputs
        .filter(|k| !k.git_dir.is_empty())
        .map_or_else(Told::wide, |k| {
            Told::of(world, "check", manifest, k, &WORDS)
        });
    let words = [&WORDS[..], &[phase::JSON]].concat();
    let (done, count) = phase::counted(told.cargo(world, &words, manifest));
    phase::wrote_compiled(world, "check", &[manifest], (began, done.code), count);
    done
}

// The run of the tests a change reaches that `args` ask for: of the crates built on the named ones (`--dependents`), or of the named
// ones themselves. Each `--crate` word is resolved first, as any run's is. None for another run, or where a word names no crate, whose
// refusal is the run's own.
pub(super) fn routed(
    world: &World,
    cmd: &str,
    args: &[String],
    part: &dyn Fn(Vec<String>) -> World,
    then: &dyn Fn(&World, &[String]) -> Reply,
) -> Option<Reply> {
    let asks = |flag: &str| cmd == "test" && args.iter().any(|a| a == flag);
    let step = if asks(dependents::FLAG) {
        dependents::tested
    } else if asks(FLAG) {
        tested
    } else {
        return None;
    };
    let (args, said) = named::resolve(&world.root, args).ok()?;
    let mut reply = step(world, &args, part, then);
    reply.stdout.insert_str(0, &said);
    Some(reply)
}

// What one named crate runs.
enum Pick {
    // Every test, and why.
    Whole(&'static str),
    // The filters of its picked tests, and how many tests they are, of how many.
    Part(Vec<String>, usize, usize),
    // None of its tests, of how many: its compile.
    Compiled(usize),
}

// Does the delta `files` hold an input of `manifest`'s crate the scan cannot follow? Its declared reads count where `reads`.
fn beyond(
    root: &Path,
    inputs: &Kept,
    manifest: &Path,
    (files, shift): (&BTreeSet<String>, &changed::Shift),
    reads: bool,
) -> bool {
    let src = format!("{}src/", rel_dir(manifest, root));
    let rest: BTreeSet<String> = files
        .iter()
        .filter(|f| !(f.starts_with(&src) && f.ends_with(".rs")))
        .cloned()
        .collect();
    // a lint's own inputs are a test's but the declared reads (`changed::owns`)
    let cmd = if reads { "test" } else { "lint" };
    changed::owns(inputs, (root, cmd), manifest, (&rest, shift))
}

// The changed names and each of `found`'s pick; `Err` says why every one runs whole.
fn picked(world: &World, found: &[PathBuf]) -> Result<(Vec<String>, Vec<Pick>), String> {
    let root: &Path = &world.root;
    let base = base_of(root);
    let (files, shift) = changed::delta(root, "test", &base)
        .map_err(|_| "no commit to take the change from".to_owned())?;
    let inputs = Kept::read(world, "test", kept::Reads::Tests, found);
    // a crate a named one builds from that the delta changed starts the closure too, named or not
    let mut starts = found.to_vec();
    for up in found.iter().flat_map(|m| depended(root, m, &inputs.all)) {
        let src = format!("{}src/", rel_dir(up, root));
        if !starts.contains(up) && files.iter().any(|f| f.starts_with(&src)) {
            starts.push(up.clone());
        }
    }
    let (names, each) = kept::own_reached(root, &starts, &base).map_err(|at| {
        format!("{at} changed outside every function and item, so what it reaches cannot be told")
    })?;
    let picks = found
        .iter()
        .zip(each)
        .map(|(m, (_, tests))| {
            let readers = declared_readers(m);
            if !kept::library_tests_only(m) {
                return Pick::Whole("it holds tests outside its library's");
            }
            if beyond(root, &inputs, m, (&files, &shift), readers.is_empty())
                || depended(root, m, &inputs.all)
                    .into_iter()
                    .any(|up| beyond(root, &inputs, up, (&files, &shift), false))
            {
                return Pick::Whole("a file of it, or of a crate it builds from, that no test can be followed from changed");
            }
            let all = tests.len();
            let reached: Vec<String> = tests.iter().filter(|t| t.1).map(|t| t.0.clone()).collect();
            let runs = tests
                .iter()
                .filter(|(t, hit)| *hit || kept::reads_the_tree(&readers, t))
                .count();
            if runs == 0 {
                Pick::Compiled(all)
            } else if runs == all {
                Pick::Whole("every test of it reaches the change or reads the tree")
            } else {
                Pick::Part([reached, readers].concat(), runs, all)
            }
        })
        .collect();
    Ok((names, picks))
}

// A `test --reaching` run: the crates that run whole in one run, those with a part in another - filtered to every such crate's picks
// together, so their binaries still build and run side by side; a name two crates share runs in both - and those with none compiled.
// `part` gives the run's world with the filters, `then` runs each.
pub(super) fn tested(
    world: &World,
    args: &[String],
    part: &dyn Fn(Vec<String>) -> World,
    then: &dyn Fn(&World, &[String]) -> Reply,
) -> Reply {
    let found = crates(&world.root, &named_of(args));
    let run = |world: &World, cmd: &str, dirs: &[String]| {
        then(
            world,
            &[cmd.to_owned(), "--crate".to_owned(), dirs.join(" ")],
        )
    };
    let dirs: Vec<String> = found.iter().map(|m| shown(world, m)).collect();
    let (names, picks) = match picked(world, &found) {
        Ok(got) => got,
        Err(why) => {
            let mut whole = run(world, "test", &dirs);
            whole.stdout.insert_str(
                0,
                &format!(
                    "rust-checks: test over the {} crate(s) named, whole (489 T80): {why}\n",
                    dirs.len()
                ),
            );
            return whole;
        }
    };
    let names = if names.is_empty() {
        "nothing a test can see".to_owned()
    } else {
        first_three(&names)
    };
    let mut stdout = format!("rust-checks: test over the {} crate(s) named, their own tests reaching what changed since the tree's own start, else develop's merge base (489 T80, 490 T43): {names}\n", dirs.len());
    let (mut whole, mut some, mut none) = (Vec::new(), Vec::new(), Vec::new());
    let mut filters: BTreeSet<String> = BTreeSet::new();
    for (dir, pick) in dirs.into_iter().zip(picks) {
        let _ = match pick {
            Pick::Whole(why) => {
                whole.push(dir.clone());
                writeln!(stdout, "rust-checks: test on {dir}: whole - {why}")
            }
            Pick::Part(tests, runs, all) => {
                some.push(dir.clone());
                let first = first_three(&tests);
                filters.extend(tests);
                writeln!(stdout, "rust-checks: test on {dir}: {runs} of {all} test(s) reach the change or read the tree - {first}")
            }
            Pick::Compiled(all) => {
                none.push(dir.clone());
                writeln!(stdout, "rust-checks: test on {dir}: none of its {all} test(s) reaches the change, so it is compiled alone")
            }
        };
    }
    let mut reply = Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    };
    let filtered = part(filters.into_iter().collect());
    for (world, cmd, dirs) in [
        (world, "test", whole),
        (&filtered, "test", some),
        (world, "check", none),
    ] {
        if dirs.is_empty() {
            continue;
        }
        let done = run(world, cmd, &dirs);
        reply
            .stdout
            .push_str(&done.stdout.replace(&super::only::noted(world), ""));
        reply.stderr.push_str(&done.stderr);
        reply.code = reply.code.max(done.code);
    }
    reply
}
