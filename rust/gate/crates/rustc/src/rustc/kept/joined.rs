// THE DEPENDENTS' TEST BUILDS JOINED: a `test --dependents` run (`dependents.rs`'s `tested`) is one run over every crate it reaches, and
// the test binaries that run still owes are built by one cargo call a family before any crate is asked for its own. Each crate's ask
// after it finds its binary built (`alone.rs`: nothing to compile, no slot and no token), and its tests run and its pass is kept crate
// by crate.
//
// WHY: a run of its own for each crate would read the tree's files and code views again each time, and a build of its own would wait
// for a compiler token each time. One run, and one build a family, save those; the compile itself is about as long joined as not.
//
// COMPILES TOO: a `check`, which compiles the builder's own crates that no test reaches (`reaching.rs`), joins its `cargo check` the
// same way and for the same reason (`docs/records/measurements/2026-12-20/497-t76-dependents-check/results.md`). Each crate is still
// asked its own `cargo check` after, which compiles nothing, so a crate that passes only beside its family is red by its own name.
//
// A CRITICAL RUN'S TEST BUILDS TOO: a `test` run on the critical path (`slot/critical.rs`: the correctness tier's, a repair or a fix-up
// promotion waits for) would otherwise take and give back its compile place once a crate. A builder's plain `rust-test` over several
// crates is not joined: its crates told alone take the short lane, which a joined build would lose; a critical run has no lane to lose.
//
// A FAMILY, NOT EVERY CRATE: the guard's dev-dependencies turn on features of the shared crates (`test-env`) that one call would give
// the gate's crates too, and cargo would compile them again for each crate's own ask (`cover.rs`'s `JOINED` says the same).
//
// A RED JOINED BUILD says nothing of its own: it keeps no key, so each crate's ask builds it alone and the crate that fails to compile
// names itself, as the coverage's does. The lane reads it so too: its red `build` line, naming several crates, is no red unit
// (`lane_base`'s `attribute.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::super::cover::package_name;
use super::super::run::{cargo_call, run_in};
use super::super::{family, phase, reaching, slot, Ran};
use super::{
    binary_args, kept_lines, kept_path, line_of, part, readers, time_of, verdict_key_with, Kept,
    Told, Verdict, World,
};

// The words of a crate's own ask, which its telling is keyed by.
fn words_of(cmd: &str) -> Vec<&'static str> {
    if cmd == "check" {
        reaching::WORDS.to_vec()
    } else {
        binary_args("test")
    }
}

// Whether a run of `cmd` joins its builds: the compiles of a builder's own crates no test reaches, the
// dependents' tests, and any `test` on the critical path.
pub(in crate::rustc) fn joins(world: &World, cmd: &str) -> bool {
    cmd == "check" || !world.each.is_empty() || (cmd == "test" && world.critical.count > 0)
}

// The test builds (`cmd` `test`) or the compiles (`check`) `found` owes, joined a family; a family with one to build is left to that
// crate's own ask, in the lane it is told. A fresh run, or one with nowhere to keep a key, joins nothing.
pub(in crate::rustc) fn build(world: &World, cmd: &str, found: &[PathBuf], inputs: &Kept) {
    if world.no_reuse || inputs.git_dir.is_empty() {
        return;
    }
    let mut groups: BTreeMap<PathBuf, Vec<(&Path, String, Told)>> = BTreeMap::new();
    for manifest in found {
        let owes = Verdict::standing(world, cmd, manifest, Some(inputs)).1;
        let Some(name) = package_name(manifest).filter(|_| owes != Some(true)) else {
            continue;
        };
        let told = Told::of(world, cmd, manifest, inputs, &words_of(cmd));
        if told.compiles() {
            let group = groups.entry(family(manifest)).or_default();
            group.push((manifest, name, told));
        }
    }
    for group in groups.values().filter(|g| g.len() > 1) {
        built(world, cmd, group);
    }
}

// One family's builds in one cargo call, its `build` line (a compile's `check`) naming every crate of it.
fn built(world: &World, cmd: &str, group: &[(&Path, String, Told)]) {
    let crates: Vec<&Path> = group.iter().map(|(m, ..)| *m).collect();
    let tolds: Vec<&Told> = group.iter().map(|(.., told)| told).collect();
    let mut args = words_of(cmd);
    let step = if cmd == "check" {
        args.push(phase::JSON);
        "check"
    } else {
        "build"
    };
    args.extend(group.iter().flat_map(|(_, name, _)| ["-p", name]));
    let (words, mut env) = cargo_call(world, &args, crates[0], &[], None);
    let slot = slot::around_as(world, step, &crates, &words, &mut env);
    let began = SystemTime::now();
    let ran = keeping(&tolds, &mut || {
        run_in(Some(&world.root), &world.cargo, &words, &env)
    });
    drop(slot);
    let count = phase::compiled(&ran.stdout).filter(|_| ran.code == 0);
    phase::wrote_compiled(world, step, &crates, (began, ran.code), count);
}

// The build `go` runs, every one of `tolds`' keys kept where it passed (`Told::keeping`, one inside the next).
pub(in crate::rustc) fn keeping(tolds: &[&Told], go: &mut dyn FnMut() -> Ran) -> Ran {
    let Some((told, rest)) = tolds.split_first() else {
        return go();
    };
    told.keeping("new", || {
        let ran = keeping(rest, go);
        let passed = ran.code == 0;
        (ran, passed)
    })
}

impl Verdict {
    // The crate's kept result as [`Verdict::ask`] reads it before any build: whether it stands, none where only its test binary can
    // say. A fresh run (`L7R_RUST_FRESH`) stands on nothing.
    pub(super) fn standing(
        world: &World,
        cmd: &str,
        manifest: &Path,
        inputs: Option<&Kept>,
    ) -> (Self, Option<bool>) {
        let at = inputs.and_then(|k| kept_path(&k.git_dir, cmd, manifest));
        let k = inputs.filter(|_| at.is_some());
        let key = k.map(|k| {
            verdict_key_with(
                &world.root,
                manifest,
                cmd,
                k.reads,
                &k.all,
                &k.ids,
                &k.compiler,
                Some((&k.code, &k.interface, &k.includes, &k.tests))
                    .filter(|_| !(cmd == "lint" && k.comment_lints)),
            )
        });
        let mut verdict = Verdict {
            kept: kept_lines(at.as_deref()),
            at,
            key,
            binary: None,
            passed_at: None,
            passed: Vec::new(),
            exes: Vec::new(),
            built: false,
            told: Told::wide(),
            stood: None,
            part: false,
            left: false,
            whole: readers::Whole::default(),
            readers: Vec::new(),
        };
        let (Some(k), Some(key), false) = (k, verdict.key.as_deref(), world.no_reuse) else {
            return (verdict, Some(false));
        };
        if let Some(line) = line_of(&verdict.kept, key) {
            verdict.stood = time_of(line);
            return (verdict, Some(true));
        }
        if cmd == "test" {
            if let Some(line) = part::stands(world, manifest, k, key) {
                let whole = world.only_of(manifest).is_empty();
                verdict.stood = time_of(&line);
                (verdict.part, verdict.left) = (!whole, whole);
                return (verdict, Some(true));
            }
        }
        let owes = cmd.starts_with("test");
        (verdict, (!owes).then_some(false))
    }
}
