// The crates built on a changed crate, compiled: `l7r-gate rust check --dependents --crate <dirs>`, a step of `make builder-checks`. A
// builder tests only the crates it changed, so without this a changed function that another crate calls would reach `staging` and stop
// the build in every tree that takes it.
//
// The crates are every crate under `rust/` that builds on a named one by path, directly or through another (`kept.rs`'s `depended`,
// across the families, the guard's and the gate's alike), less those named, which their own tests build, and less those that the tests'
// step after this one builds ([`untested`]). Each is compiled, never tested, with `cargo check --all-targets`, so that a caller in its
// tests is reached too. Its result is kept by the key of its sources and of the crates it builds from (`kept_reads`), so a crate is
// checked again only where its own code or a dependency's moved. Where none is found the run ends there: an empty `--crate` list would
// name every crate. The compiles of a family are joined in one cargo call first (`kept/joined.rs`), so each crate's own, after it,
// compiles nothing and waits for no build slot.
//
// Their tests: `test --dependents`, the step after, runs the tests of those crates that reach what the named crates' delta changed
// ([`tested`], `kept/reach.rs`). A change of what a function does can compile in every crate built on it and still break their tests.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{crates, kept, phase, shown as shown_of, Ran, Told, World};
use crate::Reply;

// The flag that puts the crates built on the named ones in their place: a `check` run's, and a `test` run's of the tests that reach the
// change ([`tested`]; `parse`).
pub(super) const FLAG: &str = "--dependents";

// The words of a crate's check (`check`).
pub(super) const WORDS: [&str; 3] = ["check", "--all-targets", "--quiet"];

// One crate's check, its `Phase` line counting the crates it compiled, in the lane its telling gives (`kept/alone.rs`). After a joined
// build (`kept/joined.rs`) it has nothing left to compile. Where none was joined, the first crate after an edit compiles the edited one
// too and is wide, and each after it compiles itself alone and need not wait for a wide slot.
pub(super) fn compiled(world: &World, manifest: &Path, inputs: Option<&kept::Kept>) -> Ran {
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

// The directories, from the tree's root, of every crate building on one of `named` and not itself named.
pub(super) fn of(root: &Path, named: &[String]) -> Vec<String> {
    let all = crates(root, &[]);
    let changed = crates(root, named);
    all.iter()
        .filter(|m| !changed.contains(m))
        .filter(|m| {
            kept::depended(root, m, &all)
                .iter()
                .any(|d| changed.contains(d))
        })
        .map(|m| kept::rel_dir(m, root).trim_end_matches('/').to_owned())
        .collect()
}

// The crate directories the arguments name, each `--crate` value split on white space.
pub(super) fn named_of(args: &[String]) -> Vec<String> {
    let mut named = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--crate" {
            named.extend(
                words
                    .next()
                    .into_iter()
                    .flat_map(|v| v.split_whitespace())
                    .map(str::to_owned),
            );
        }
    }
    named
}

// A `check --dependents` run: `then` asked with the named crates' dependents in their place, its reply opened by the line naming them;
// none where the flag is not given.
pub(super) fn routed(
    world: &World,
    args: &[String],
    then: fn(&World, &[String]) -> Reply,
) -> Option<Reply> {
    args.iter().any(|a| a == FLAG).then_some(())?;
    // a `test` run's filtered worlds are built by the command line itself (`cli`, [`tested`]): asked here, it is a usage error
    if args[0] == "test" {
        return Some(Reply {
            stdout: String::new(),
            stderr: "rust-checks: test --dependents is l7r-gate rust's own run (477 T326), never a nested one\n"
                .to_owned(),
            code: 2,
        });
    }
    let named = named_of(args);
    let shown = named.join(" ");
    let found = of(&world.root, &named);
    if found.is_empty() {
        return Some(Reply {
            stdout: format!(
                "rust-checks: check - no crate builds on {shown}, nothing to check (477 T281)\n"
            ),
            stderr: String::new(),
            code: 0,
        });
    }
    let (found, built) = untested(&world.root, &named, found);
    let mut said = String::new();
    if !built.is_empty() {
        let _ = writeln!(
            said,
            "rust-checks: check - {} crate(s) whose tests reach the change left to test --dependents, whose test build compiles every target of each (501 T06): {}",
            built.len(),
            first_three(&built)
        );
    }
    if found.is_empty() {
        return Some(Reply {
            stdout: said,
            stderr: String::new(),
            code: 0,
        });
    }
    let _ = writeln!(
        said,
        "rust-checks: check over the {} crate(s) built on {shown} (477 T281): {}",
        found.len(),
        found.join(" ")
    );
    let mut reply = then(
        world,
        &[args[0].clone(), "--crate".to_owned(), found.join(" ")],
    );
    reply.stdout.insert_str(0, &said);
    Some(reply)
}

// The dependents that the tests' step builds anyway: `found` split into those `check --dependents` compiles and those it leaves to
// `test --dependents`, which `make builder-checks` asks right after it. Left are a crate with a test that reaches the change, or every
// one where the change cannot be followed (`tested` runs them whole). Their test build, `cargo test --no-run`, compiles the library,
// every binary and every test, which is all that a check's `--all-targets` reads (no crate under `rust/` has a bench or an example), so
// a red the check would find is the build's, and a check first would compile them twice.
fn untested(root: &Path, named: &[String], found: Vec<String>) -> (Vec<String>, Vec<String>) {
    let reached = kept::reached(
        root,
        &crates(root, named),
        &crates(root, &found),
        &base_of(root),
    );
    let Ok(reached) = reached else {
        return (Vec::new(), found);
    };
    let (built, left): (Vec<_>, Vec<_>) = found
        .into_iter()
        .zip(reached.each)
        .partition(|(_, (_, tests))| !tests.is_empty());
    let dirs = |v: Vec<(String, _)>| v.into_iter().map(|(d, _)| d).collect();
    (dirs(left), dirs(built))
}

// The commit a builder's change is taken from: the tree's own start, else develop's merge base with HEAD (`start::of`), or HEAD itself
// where there is neither.
pub(super) fn base_of(root: &Path) -> String {
    super::start::of(root).unwrap_or_else(|| "HEAD".to_owned())
}

// Names on a run's line: the first three, and how many more.
pub(super) fn first_three(names: &[String]) -> String {
    let more = names.len().saturating_sub(3);
    let first = names.iter().take(3).cloned().collect::<Vec<_>>().join(" ");
    if more > 0 {
        format!("{first} and {more} more")
    } else {
        first
    }
}

// The dependents' tests that the change reaches (`kept/reach.rs`): a `test --dependents` run. Each crate built on a named one runs, by
// libtest's name filters, the tests whose functions reach a function or item that the delta since the tree's own start (`start::of`)
// changed in a named crate, and none where no test reaches it. Every dependent runs whole where a changed line names no function or
// item. `part` gives the run's world, and `then` runs it.
pub(super) fn tested(
    world: &World,
    args: &[String],
    part: &dyn Fn(Vec<String>) -> World,
    then: &dyn Fn(&World, &[String]) -> Reply,
) -> Reply {
    let named = named_of(args);
    let shown = named.join(" ");
    let found = of(&world.root, &named);
    let mut reply = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    if found.is_empty() {
        reply.stdout = format!(
            "rust-checks: test - no crate builds on {shown}, no other crate's test to run (477 T326)\n"
        );
        return reply;
    }
    let base = base_of(&world.root);
    let reached = kept::reached(
        &world.root,
        &crates(&world.root, &named),
        &crates(&world.root, &found),
        &base,
    );
    // one run over them, each crate's own filters in it, so the tree is read once and their binaries are built together
    let run = |each: BTreeMap<PathBuf, Vec<String>>| {
        let dirs: Vec<String> = each.keys().map(|m| shown_of(world, m)).collect();
        let args = [args[0].clone(), "--crate".to_owned(), dirs.join(" ")];
        let world = World {
            each,
            ..part(Vec::new())
        };
        then(&world, &args)
    };
    let reached = match reached {
        Ok(reached) => reached,
        Err(at) => {
            let all = crates(&world.root, &found);
            let mut whole = run(all.into_iter().map(|m| (m, Vec::new())).collect());
            whole.stdout.insert_str(0, &format!("rust-checks: test over the {} crate(s) built on {shown}, whole (477 T326): {at} changed outside every function and item, so what it reaches cannot be told\n", found.len()));
            return whole;
        }
    };
    let changed = if reached.changed.is_empty() {
        "nothing a test can see".to_owned()
    } else {
        first_three(&reached.changed)
    };
    let _ = writeln!(
        reply.stdout,
        "rust-checks: test over the {} crate(s) built on {shown}, their tests reaching what changed since the tree's own start, else develop's merge base (477 T326, 490 T43): {changed}",
        found.len()
    );
    let mut each = BTreeMap::new();
    for (dir, (manifest, tests)) in found.iter().zip(reached.each) {
        if tests.is_empty() {
            let _ = writeln!(
                reply.stdout,
                "rust-checks: test on {dir}: none of its tests reaches the change"
            );
            continue;
        }
        let _ = writeln!(
            reply.stdout,
            "rust-checks: test on {dir}: {} test(s) reach the change - {}",
            tests.len(),
            first_three(&tests)
        );
        each.insert(manifest, tests);
    }
    if !each.is_empty() {
        let done = run(each);
        reply.stdout.push_str(&done.stdout);
        reply.stderr.push_str(&done.stderr);
        reply.code = done.code;
    }
    reply
}
