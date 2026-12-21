// THE CRATES BUILT ON A CHANGED CRATE, COMPILED (477 T281; ruling `ask:staging-tip-does-not-compile`, process-fault): `l7r-gate
// rust check --dependents --crate <dirs>`, `make builder-checks`' step after the tests. 477 T265 changed a function of
// `rust/guard/shared` that `rust/gate/crates/task` calls; its builder's checks tested the changed crate alone, so the E0308 reached
// staging and `l7r-gate` stopped building in every tree synced there.
//
// The crates are every crate under `rust/` that builds on a named one by path, directly or through another (`kept.rs`'s `depended`,
// across the families: the guard's and the gate's alike), less those named, which their own tests build, and less those the tests'
// step after it builds ([`untested`], 501 T06). Each is compiled, never
// tested - `cargo check --all-targets`, so a caller in its tests is reached too - its result kept by the run's key of its sources and
// the crates it builds from (`kept_reads`), so only a crate whose own code or a dependency's moved is checked again. None is no
// work: a `--crate` list left empty would name every crate. A family's compiles are joined in one cargo call first (497 T76,
// `kept/joined.rs`), so each crate's own after it compiles nothing and waits for no token.
//
// THEIR TESTS (477 T326): `test --dependents`, the step after, runs the tests of those crates that reach what the named crates'
// delta changed ([`tested`], `kept/reach.rs`): 477 T311's change to the plan crate's tick scope compiled in all ten crates built on
// it while two of `land`'s tests asserted the old scope.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{crates, kept, phase, shown as shown_of, Ran, Told, World};
use crate::Reply;

// The flag naming the crates built on the named ones in their place: a `check` run's, and a `test` run's of their reaching tests
// (477 T326, [`tested`]; `parse`).
pub(super) const FLAG: &str = "--dependents";

// The words of a crate's check (`check`).
pub(super) const WORDS: [&str; 3] = ["check", "--all-targets", "--quiet"];

// One crate's check, its `Phase` line counting the crates it compiled, in the lane its telling gives (489 T47, `kept/alone.rs`): the first crate after
// an edit compiles the edited one too and is wide, each after it itself alone. Until then every one took a wide slot: 1,123 checks in
// pool trees from 2026-12-19 01:35Z to 13:35Z, half under 5 s and 1,007 under 30, waited 283 min.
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

// THE DEPENDENTS THE TESTS' STEP BUILDS ANYWAY (501 T06): `found` split into those `check --dependents` compiles and those it
// leaves to `test --dependents`, which `make builder-checks` asks right after it - a crate with a test reaching the change, or
// every one where the change cannot be followed (`tested` runs them whole). Their test build, `cargo test --no-run`, compiles the
// library, every binary and every test, all a check's `--all-targets` reads (no crate under `rust/` has a bench or an example),
// so a red the check would find is the build's. Measured 2026-12-21 over the pool trees' Phase lines since 12-20: of 875 min of
// `check` lines, 375 were on crates the same run then test-built.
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

// The commit a builder's change is taken from: the tree's own start, else develop's merge base with HEAD (`start::of`, 490 T43),
// HEAD itself where there is neither.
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

// THE DEPENDENTS' TESTS THE CHANGE REACHES (477 T326, `kept/reach.rs`): a `test --dependents` run - each crate built on a named one
// runs, by libtest's name filters, the tests whose functions reach a function or item the delta since the tree's own start (`start::of`) changed
// in a named crate (`part` gives the run's world with those filters), none where no test reaches it; every dependent whole where a
// changed line names no function or item. `then` runs each.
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
    // one run over them, each crate's own filters in it, so the tree is read once and their binaries build together (497 T67)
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
