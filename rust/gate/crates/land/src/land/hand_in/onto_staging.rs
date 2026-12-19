// A HELD TREE BROUGHT ONTO `staging`'S TIP AND NO FURTHER (494 T56): `make builder-done T= F= ONTO_STAGING=1`. The hand-in's own
// apply and resume (`hand_in.rs`, steps 1 to 5) with the base `staging`'s tip, ended before step 6: the work left uncommitted on
// that tip, the scratch refs gone, the tree still held, nothing committed or handed in, the crates to check named. WHY: the hand-in
// compiles nothing and, where nothing conflicts, commits and moves `staging` at once, so a builder that had to compile its work on
// the tip first - code naming a crate another hand-in split merges with no conflict and breaks `staging` - had no door but the
// hand-in itself (494 T40, brought on in three runs, 2026-12-19).
//
// - No `MSG=` or `GUARD=` is asked: they are the commit's, and none is made.
// - A conflict is left as a hand-in's is; the same command after its resolution ends it here, and a plain hand-in there resumes it.
// - A clean tree is moved to the tip.
// - Refused: a build half, kept off `staging` (`staged.rs`); a batch's fix-up, one commit on its batch (`fixup.rs`); an integrate
//   repair, stood on `staging`'s tip by its handout with a merge or revert in progress, which the apply cannot carry (`integrate.rs`).
// - THE REGISTRY RECORDS THE NEW BASE and the tree stands on its task branch there, as a handout at `staging`'s tip leaves it
//   ([`recorded`]): the hand-in's `built_on` names the commits the tip brought, so it waits where one of them is ejected (470 T36;
//   494 T57's finding on `take-tip.sh`, which moves a pool tree's HEAD alone).
// - THE TREE'S FIRST WORK IS REMEMBERED (477 T49's rule, `late.rs`): the notes filed on `staging` meanwhile are now in the tree, and
//   its builder never saw them, so the first scratch commit is kept in `<key>.brought` beside the hand's files, with the hold's time
//   (another hold's file is no word on this one), for the hand-in that follows.

use std::path::Path;

use l7r_base::builder_pool::{self, Base};
use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::Found;
use l7r_gate_task::builder_tree::{lock, task_branch};
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;

use super::super::branches::short;
use super::super::unfinished::lines;
use super::{fixup, integrate, io, must, none, run_named, said, staged, Hand, Named};

// The variable `make builder-done` passes the ask in.
pub(super) const VAR: &str = "ONTO_STAGING";

// The subject the scratch commit stands under while the work is applied; no hand-in carries it, each writing its own message.
const SUBJECT: &str = "the work brought onto staging, not handed in";

// Whether `args` with the variables `var` ask this form: the binary starts no runner after one, nothing being handed in.
pub fn asked(args: &[String], var: &dyn Fn(&str) -> String) -> bool {
    args.first().is_some_and(|a| a == "--hand-in") && given(var)
}

pub(super) fn given(var: &dyn Fn(&str) -> String) -> bool {
    !var(VAR).trim().is_empty()
}

pub(super) fn run(args: &[String], cwd: &Path, named: Named) -> Reply {
    let words = (SUBJECT, "no commit is made");
    let named = Named {
        bring: true,
        ..named
    };
    run_named(args, cwd, words, named, &Ok(Base::Staged), &none)
}

// The command run again.
pub(super) fn command(f: &Found) -> String {
    let (tasks, feature) = (f.tasks().join(","), f.feature());
    format!("make builder-done T={tasks} F={feature} {VAR}=1")
}

// Why this tree is not brought onto `staging`, none where it may be.
pub(super) fn refused(f: &Found) -> Option<Reply> {
    let what = if fixup::is(f) {
        "a batch's fix-up, which stands on its batch"
    } else if integrate::is(f) {
        "an integrate repair, whose handout stood it on staging's tip already, its merge or revert in progress"
    } else if staged::build_half(f) {
        "a build half, whose commit stays off staging on the base it started at"
    } else {
        return None;
    };
    Some(said(format!("hand-in: refused - nothing done: {VAR}=1 brings a builder's own work onto staging's tip, and {} is held for {what}\n", f.tree().display()), 2))
}

// A clean tree moved to `hand.base`.
pub(super) fn moved_clean(hand: &Hand) -> Result<Reply, String> {
    must(&hand.tree, &["checkout", "-q", "--detach", &hand.base])?;
    let on = recorded(hand)?;
    let (tree, base) = (hand.tree.display(), short(&hand.base));
    Ok(told(format!("hand-in: {tree} held no work and stands on staging's tip {base} now - nothing handed in, the tree still held\n{on}")))
}

// The work applied and verified on `hand.base`, left there uncommitted and unstaged.
pub(super) fn left(hand: &Hand) -> Result<Reply, String> {
    must(&hand.tree, &["add", "-A"])?;
    let diff = ["diff", "--cached", "--name-only", "HEAD"];
    let paths = lines(&must(&hand.tree, &diff)?);
    let marked =
        |p: &&String| std::fs::read_to_string(hand.tree.join(p)).is_ok_and(|t| has_conflict(&t));
    let (tree, base) = (hand.tree.display(), short(&hand.base));
    if let Some(path) = paths.iter().find(marked) {
        return Ok(said(format!("hand-in: STOPPED - a conflict's markers stand in {path} of {tree}; resolve them, then run it again: {}\n", command(hand.f)), 2));
    }
    must(&hand.tree, &["reset", "-q"])?;
    let crates = crates_of(&hand.tree, paths.iter().map(String::as_str));
    hand.spent()?;
    remember(hand)?;
    let on = recorded(hand)?;
    let check = if crates.is_empty() {
        "it changes no Rust crate".to_owned()
    } else {
        format!("check it there: make builder-checks CRATE=\"{}\" (a crate staging split or renamed leaves code naming the old one with no conflict)", crates.join(" "))
    };
    Ok(told(format!("hand-in: the work stands uncommitted on staging's tip {base} in {tree}, {} file(s) - nothing handed in, the tree still held; {check}\n{on}", paths.len())))
}

// How long the registry's turn is waited for before the wait is said, in tenths of a second (the handout's own,
// `builder_tree/env.rs`).
// PROCESS: NONE
const TURN_TENTHS: u32 = 100;

// The tree's start recorded as `staging` at `hand.base`, and the tree put on its task branch there where the knob `hand-in-ref`
// keeps one: the branch's line. Both or neither where the registry records a start, for a release drops the branch only where it
// stands at that base (477 T13).
fn recorded(hand: &Hand) -> Result<String, String> {
    let (f, common) = (hand.f, hand.f.common());
    if builder_pool::started(common, &hand.tree).is_some() {
        let at = builder_pool::Started {
            start: "staging".to_owned(),
            base: hand.base.clone(),
        };
        let _turn = lock(common, TURN_TENTHS);
        builder_pool::set_started(common, &hand.tree, &at)?;
    }
    Ok(task_branch::made(
        common,
        &hand.tree,
        f.tasks(),
        f.feature(),
        None,
    ))
}

fn told(stdout: String) -> Reply {
    Reply {
        stdout,
        ..said(String::new(), 0)
    }
}

// The nearest package above each of `paths` in `tree`, once each, in their order.
pub fn crates_of<'a>(tree: &Path, paths: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut crates: Vec<String> = Vec::new();
    let package = |dir: &&Path| {
        std::fs::read_to_string(tree.join(dir).join("Cargo.toml"))
            .is_ok_and(|m| m.lines().any(|l| l.trim() == "[package]"))
    };
    for path in paths {
        if let Some(dir) = Path::new(path).ancestors().skip(1).find(package) {
            let name = dir.to_string_lossy().into_owned();
            if !crates.contains(&name) {
                crates.push(name);
            }
        }
    }
    crates
}

// When the tree's hold was taken, as the registry says.
fn since(f: &Found) -> String {
    let trees = builder_pool::read(f.common());
    let own = trees.into_iter().find(|t| t.tree == f.tree());
    own.map(|t| t.since).unwrap_or_default()
}

fn remember(hand: &Hand) -> Result<(), String> {
    io(std::fs::create_dir_all(&hand.files))?;
    let text = format!("{}\n{}\n", hand.held, since(hand.f));
    io(std::fs::write(hand.file("brought"), text))
}

// The first scratch commit an earlier run of this hold kept, "" where none did.
pub(super) fn remembered(hand: &Hand) -> String {
    let text = std::fs::read_to_string(hand.file("brought")).unwrap_or_default();
    let (held, at) = text.split_once('\n').unwrap_or_default();
    if at.trim_end() == since(hand.f) {
        held.to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests;
