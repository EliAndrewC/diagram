// A RUN'S TEST BUILDS JOINED: the test binaries that a `test` run still owes are built by one cargo call a family before any crate is
// asked for its own. Each crate's ask after it finds its binary built (`alone.rs`: nothing to compile, no slot and no token), and its
// tests run and its pass is kept crate by crate.
//
// WHY: a build of its own for each crate would wait for a compiler token each time, and those waits were most of a builder's check
// over several crates. The compile itself is about as long joined as not.
//
// COMPILES: a `check`, which compiles the builder's own crates that no test reaches (`reaching.rs`). Each crate is still asked its own
// `cargo check` after, which compiles nothing, so a crate that passes only beside its family is red by its own name.
//
// NOT A FEW SHORT BUILDS: a joined build stands in the common line, and crates told alone would each have taken the short lane, whose line
// is much the shorter. So where all a run owes is a few of those, nothing is joined (`once.rs`'s `SHORT`).
//
// A FAMILY, NOT EVERY CRATE: outside libraries are held to one feature set within a family alone (`checks`' `outside_sets.rs`), and one
// call over two families would join their features, so that cargo compiled them again for each crate's own ask. The crates the guard and
// the gate share have the same features in both (S1867), so the second family's call finds them built.
//
// A RED JOINED BUILD says nothing of its own: it keeps no key, so each crate's ask builds it alone and the crate that fails to compile
// names itself, as the coverage's does. Those builds follow on the place the joined one took (`slot/stay.rs`), so they wait for nothing. The lane reads it so too: its red `build` line, naming several crates, is no red unit
// (`lane_base`'s `attribute.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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

// Whether a run of `cmd` joins its builds: a run's tests, and the compiles of a builder's own crates no test reaches.
// PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
pub(in crate::rustc) fn joins(cmd: &str) -> bool {
    matches!(cmd, "test" | "check")
}

// A crate whose build has something to compile: its manifest, its package's name and what the build is told.
pub(in crate::rustc) type Owed<'a> = (&'a Path, String, Told);

// The crates of `found` whose test build (`cmd` `test`) or compile (`check`) has something to compile. A fresh run, or one with nowhere
// to keep a key, tells nothing.
pub(in crate::rustc) fn owed<'a>(
    world: &World,
    cmd: &str,
    found: &'a [PathBuf],
    inputs: &Kept,
) -> Vec<Owed<'a>> {
    if world.no_reuse || inputs.git_dir.is_empty() {
        return Vec::new();
    }
    found
        .iter()
        .filter(|m| Verdict::standing(world, cmd, m, Some(inputs)).1 != Some(true))
        .map(|m| {
            let told = Told::of(world, cmd, m, inputs, &words_of(cmd));
            (m.as_path(), package_name(m).unwrap_or_default(), told)
        })
        .filter(|(.., told)| told.compiles())
        .collect()
}

// `owed` built, joined a family. Returns the crates whose own ask still has something to compile: the one of a family with no other to
// build, and every one of a family whose joined build was red.
// PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
pub(in crate::rustc) fn build<'a>(world: &World, cmd: &str, owed: Vec<Owed<'a>>) -> Vec<Owed<'a>> {
    let mut groups: BTreeMap<PathBuf, Vec<Owed<'a>>> = BTreeMap::new();
    for one in owed {
        groups.entry(family(one.0)).or_default().push(one);
    }
    groups
        .into_values()
        .filter(|group| group.len() < 2 || !built(world, cmd, group))
        .flatten()
        .collect()
}

// One family's builds in one cargo call, its `build` line (a compile's `check`) naming every crate of it. Returns whether it passed.
fn built(world: &World, cmd: &str, group: &[Owed<'_>]) -> bool {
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
    world.shared.wrap(world, &words, &mut env);
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::opened(world, step, &crates, began);
    let ran = keeping(&tolds, &mut || {
        run_in(Some(&world.root), &world.cargo, &words, &env)
    });
    drop(slot);
    let count = phase::Compiled::of(&ran);
    phase::wrote_compiled(world, step, &crates, (began, ran.code), &count);
    if ran.code == 0 {
        world.together.built(cmd, &crates, &ran.stdout);
    }
    ran.code == 0
}

// The build `go` runs, every one of `tolds`' keys kept where it passed (`Told::keeping`, one inside the next).
pub(in crate::rustc) fn keeping(tolds: &[&Told], go: &mut dyn FnMut() -> Ran) -> Ran {
    let Some((told, rest)) = tolds.split_first() else {
        return go();
    };
    told.keeping(|| {
        let ran = keeping(rest, go);
        let passed = ran.code == 0;
        (ran, passed)
    })
}

impl Verdict {
    // The crate's kept result as [`Verdict::ask`] reads it before any build: whether it stands, none where only its test binary can
    // say. A fresh run (`KARO_RUST_FRESH`) stands on nothing.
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
            program: None,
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
