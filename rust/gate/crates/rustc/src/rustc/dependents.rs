// The tests of the crates built on a changed crate: `l7r-gate rust test --dependents --crate <dirs>`, asked by
// hand. `make builder-checks` does not ask it: building and running these tests took builders hours a day, and the develop-to-main gate runs
// every crate's (`docs/process/audits/builder-dependents-tests.md`).
//
// The crates are every crate under `rust/` that builds on a named one by path, directly or through another (`kept.rs`'s `depended`,
// across the families, the guard's and the gate's alike), less those named, which their own tests build. Each runs the tests that
// reach what the named crates' delta changed ([`tested`], `kept/reach.rs`): a change of what a function does can compile in every
// crate built on it and still break their tests.
//
// A dependent none of whose tests reaches the change is not compiled here. Compiling each took builders hours a day and found next to
// nothing (`docs/process/audits/builder-steps-taken-out.md`). Where such a caller no longer compiles, the promotion meets it if its own delta
// holds the caller, and otherwise the develop-to-main gate, which builds every crate.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{crates, kept, shown as shown_of, World};
use crate::Reply;

// The flag that puts the crates built on the named ones in their place: a `test` run's, of the tests that reach the change ([`tested`];
// `parse`).
pub(super) const FLAG: &str = "--dependents";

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

// The refusal of a nested `test --dependents`, whose filtered worlds the command line itself builds (`reaching.rs`, [`tested`]).
pub(super) fn nested(args: &[String]) -> Option<Reply> {
    args.iter().any(|a| a == FLAG).then(|| Reply {
        stdout: String::new(),
        stderr: "rust-checks: test --dependents is l7r-gate rust's own run (477 T326), never a nested one\n"
            .to_owned(),
        code: 2,
    })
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
