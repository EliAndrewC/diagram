// A FAMILY'S LINT FIX IN ONE CALL A PASS: the crates of a `lint --fix` whose lint does not stand are fixed, formatted and linted
// strictly by one cargo call a pass and a family (a guard crate and a gate crate never in one: `kept/joined.rs` has why), under one
// hold of a slot. Each crate's turn after it (`fix.rs`) asks its own strict lint, which compiles nothing where the joined one passed,
// so a crate is judged and named by its own lint.
//
// WHY: fixed one crate after another, a call over many crates takes most of an hour. Six crates took 552 s joined, each crate's own
// strict lint counted, against 935 s in turn (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t98-joined-lint/results.md`).
//
// A JOINED FIX THAT FAILS has all it wrote in the family's crates undone (`undo.rs`), any file edited meanwhile left and named, and each is then fixed alone, so the one that broke
// its build names itself and is rolled back alone. A JOINED STRICT LINT THAT FAILS goes on past the red crate (`--keep-going`), keeps
// no key and says nothing: each crate's own lint does.
//
// A fresh run, one outside a repository and a family with one crate to fix join nothing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::super::cover::package_name;
use super::super::kept::joined::keeping;
use super::super::own_writes::{own, own_in};
use super::super::{cargo_call, family, phase, run_in, shown, slot};
use super::super::{Kept, Ran, Reads, Told, Verdict, World};
use super::fix::{allowed, format_noted, FIX, HELD_BACK};
use super::undo::{loud, sources, Files, Wrote};
use super::{passes, STRICT};

// The step of a joined call's `Phase` line, which names every crate the call fixed. A crate's own turn is on its `lint-fix` line.
const STEP: &str = "lint-joined";

// A crate to fix: its manifest and its package's name.
type Member<'a> = (&'a Path, String);
// One cargo call under the family's hold: its words, the crates it names, the words after `--`.
type Call<'a> = dyn FnMut(&[&str], &[&Member<'_>], &[&str]) -> Ran + 'a;

// The crates of `group` fixed by their family's joined call, each with what that call wrote in it. Where a call was made,
// `inputs` is read again over every crate `found`, since the fixes moved the sources. `say` takes the words of a fix undone.
// PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
pub(super) fn fixed(
    world: &World,
    group: &[PathBuf],
    found: &[PathBuf],
    inputs: &mut Kept,
    say: &mut String,
) -> BTreeMap<PathBuf, Wrote> {
    let mut made = BTreeMap::new();
    if world.no_reuse || inputs.git_dir.is_empty() {
        return made;
    }
    let mut families: BTreeMap<PathBuf, Vec<Member<'_>>> = BTreeMap::new();
    for m in group {
        let owed = |_: &String| !Verdict::ask(world, "lint", m, Some(inputs)).1;
        if let Some(name) = package_name(m).filter(owed) {
            families.entry(family(m)).or_default().push((m, name));
        }
    }
    for members in families.values().filter(|f| f.len() > 1) {
        made.extend(together(world, members, (found, &mut *say), inputs));
    }
    made
}

// One family's joined fix. Returns what it wrote in each crate, or nothing where a fix or a format failed and its writes were undone.
fn together(
    world: &World,
    members: &[Member<'_>],
    (found, say): (&[PathBuf], &mut String),
    inputs: &mut Kept,
) -> BTreeMap<PathBuf, Wrote> {
    let began = karo_event_log::guards::event_log_hooks::began();
    let crates: Vec<&Path> = members.iter().map(|(m, _)| *m).collect();
    let _held = phase::opened(world, STEP, &crates, began);
    let (words, mut env) = cargo_call(world, &["clippy"], crates[0], &[], None);
    // one hold over every pass, so the family waits once
    let _slot = slot::around_as(world, "lint", &crates, &words, &mut env);
    let mut call = |args: &[&str], of: &[&Member<'_>], after: &[&str]| {
        let named = of.iter().flat_map(|(_, name)| ["-p", name]);
        let all: Vec<&str> = args.iter().copied().chain(named).collect();
        let (words, _) = cargo_call(world, &all, crates[0], after, None);
        run_in(Some(&world.root), &world.cargo, &words, &env)
    };
    let (code, wrote) = machine(world, members, say, &mut call);
    if code != 0 {
        phase::wrote(world, STEP, &crates, began, code);
        return BTreeMap::new();
    }
    *inputs = Kept::read(world, "lint", Reads::Source, found);
    let mut code = 0;
    for (words, of) in asked(members) {
        code = code.max(strict(world, words, &of, inputs, &mut call).code);
    }
    phase::wrote(world, STEP, &crates, began, code);
    wrote
}

// The fix passes, then each crate's format. Returns 0 where every one passed, with what they wrote in each crate; else the code of the
// first that failed, with their writes undone and any file left standing named in `say`.
fn machine(
    world: &World,
    members: &[Member<'_>],
    say: &mut String,
    call: &mut Call<'_>,
) -> (i32, BTreeMap<PathBuf, Wrote>) {
    let dirs: Vec<String> = members.iter().map(|(m, _)| shown(world, m)).collect();
    let after = allowed(&HELD_BACK);
    let after: Vec<&str> = after.iter().map(String::as_str).collect();
    let at = |m: &Path| m.parent().unwrap_or(&world.root).to_path_buf();
    let mut wrote: BTreeMap<PathBuf, Wrote> = members
        .iter()
        .map(|(m, _)| (m.to_path_buf(), Wrote::default()))
        .collect();
    let mut code = 0;
    for (words, of) in asked(members) {
        if code == 0 {
            let args = [loud(words).as_slice(), &FIX].concat();
            let before: Vec<Files> = wrote.keys().map(|m| sources(&at(m))).collect();
            let ran = own_in(world, &dirs, || call(&args, &of, &after));
            for ((m, own), before) in wrote.iter_mut().zip(&before) {
                own.pass(before, &at(m), &ran);
            }
            code = ran.code;
        }
    }
    let code = own(world, || {
        for (m, own) in &mut wrote {
            if code == 0 {
                code = format_noted(world, m, own).0;
            }
        }
        if code != 0 {
            for own in wrote.values() {
                let (_, left) = own.back(&world.root);
                if !left.is_empty() {
                    let _ = writeln!(say, "rust-checks: lint --fix: a joined fix undone; {left}");
                }
            }
        }
        code
    });
    (code, wrote)
}

// One strict pass over the crates `of`, each one's key kept where it passed.
fn strict(
    world: &World,
    words: &[&str],
    of: &[&Member<'_>],
    inputs: &Kept,
    call: &mut Call<'_>,
) -> Ran {
    let told = |m: &&Member<'_>| super::told(world, words, m.0, inputs);
    let tolds: Vec<Told> = of.iter().map(told).collect();
    let args = [words, &["--keep-going", phase::JSON]].concat();
    keeping(&tolds.iter().collect::<Vec<_>>(), &mut || {
        call(&args, of, &STRICT)
    })
}

// A pass's words and the crates that take it.
type Pass<'a> = (&'static [&'static str], Vec<&'a Member<'a>>);

// Each pass the lint runs ([`passes`]) with the crates of `members` that take it. Only a crate that names itself in its
// `[dev-dependencies]` takes the third.
fn asked<'a>(members: &'a [Member<'a>]) -> Vec<Pass<'a>> {
    let mut out: Vec<Pass<'a>> = Vec::new();
    for member in members {
        for (i, words) in passes(member.0).into_iter().enumerate() {
            if i == out.len() {
                out.push((words, Vec::new()));
            }
            out[i].1.push(member);
        }
    }
    out
}
