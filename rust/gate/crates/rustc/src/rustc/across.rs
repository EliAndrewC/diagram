// A CHECK PASSED STAYS PASSED ACROSS ITS FIX-UP (feature 468 T19; the GM 2026-12-01: "if all of our unit tests have passed, but
// there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests ... that
// will be caught during the next landing"). The lane tells each attempt's `make land` its attempt (`L7R_LANE_ATTEMPT=<batch>-<n>`)
// and a fix-up's attempt what its fix keeps (`L7R_KEPT_ACROSS=<sha> <batch>-<red attempt> <check,check>`, the lane's class table,
// `lane_batch/src/run/fixup/across.rs`, `docs/process/audits/fixup-kept-results.md`).
//
// A crate green at an attempt - run green, or its kept key standing - is MARKED with that attempt beside its kept keys
// (`rust-checks/<check>-<crate>.attempts`, the last [`KEEP`]). A check the fix-up's attempt is told to keep STANDS on its red
// attempt's mark: not run, its line `kept across fix-up <sha>`, and no green kept for the fixed code - so its key, moved by the fix,
// runs at the next landing's gate, the backstop the GM named. A fresh run (`L7R_RUST_FRESH`) and a filtered one stand on nothing.
//
// A FOURTH WORD, [`UNTOUCHED`] (468 T23: a fix-up answering a test or coverage red - "a fix-up that changes code to answer a test or
// coverage red re-runs those units in its crates", 468 T19's task line): the keep holds only for a crate none of whose own inputs
// (`changed::owns`, the correctness tier's reading) the fix-up's commit changes; a crate it touches runs as before, and so does every
// crate where git cannot read the commit. Any other fourth word keeps nothing.
//
// THE FOURTH WORD [`REACH`] (468 T203; the GM 2026-12-05, `docs/process/process-decisions.md` "Validation re-runs only what the fix-up
// touched"): at `land-tier-checks` `fixup-partial` the lane keeps every check, whatever its reds' classes, only for a crate the
// fix-up's commit does not reach - none of the inputs its kept key reads (`Kept::reads_any`: its own files, the crates it builds
// from, the workspace's manifests, its declared reads) is a file the commit changes; the crates it touches and those built on
// them run again.
//
// A CHECK'S OWN SCOPE (review f261 of batch lane-214): a check may carry its scope, `<check>:<scope>`, over the fourth word - at
// `fixup-partial` the lane keeps a lint fix-up's tests and coverage everywhere (`test`, bare) and its other checks in `reach`
// (`lint:reach`), what either the class table or the partial re-run keeps.

// PROCESS: COVERAGE_FLOOR_FULL.clean_result_stands
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::changed::{owns, Shift};
use super::kept::{kept_path, Kept};
use super::World;

// The variable naming the attempt a run is part of (the lane's).
const ATTEMPT: &str = "L7R_LANE_ATTEMPT";
// The variable naming what a fix-up's attempt keeps (the lane's).
const ACROSS: &str = "L7R_KEPT_ACROSS";
// The fourth word of [`ACROSS`] limiting its keep to the crates the fix-up's commit does not touch (the lane's).
const UNTOUCHED: &str = "untouched";
// The fourth word of [`ACROSS`] limiting its keep to the crates the fix-up's commit does not reach (the lane's, 468 T203).
const REACH: &str = "reach";
// The attempts a crate's check keeps marked (a GUESS knob: a batch's attempts before its one fix-up are few).
const KEEP: usize = 8;

// Where `cmd`'s attempts of `manifest` are marked, beside its kept keys; none outside a repository.
fn marks(inputs: &Kept, cmd: &str, manifest: &Path) -> Option<PathBuf> {
    kept_path(&inputs.git_dir, cmd, manifest)
        .map(|p| PathBuf::from(format!("{}.attempts", p.display())))
}

fn lines(at: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(at).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

// A green `cmd` of `manifest` marked with the run's attempt, where the lane names one and the run is whole.
pub(super) fn mark(world: &World, cmd: &str, manifest: &Path, inputs: Option<&Kept>) {
    let attempt = world.root.opt(ATTEMPT).filter(|a| !a.trim().is_empty());
    let at = inputs.and_then(|k| marks(k, cmd, manifest));
    let (Some(attempt), Some(at), true) = (attempt, at, world.only_of(manifest).is_empty()) else {
        return;
    };
    let mut kept = lines(&at);
    kept.retain(|l| *l != attempt);
    kept.push(attempt);
    let from = kept.len().saturating_sub(KEEP);
    let _ = std::fs::create_dir_all(at.parent().unwrap_or(&at));
    let _ = std::fs::write(&at, kept[from..].join("\n") + "\n");
}

// The line of a `cmd` of `manifest` (shown `shown`) kept across the fix-up the run is told of: where `cmd` is among the checks it
// keeps and the crate is marked green at its red attempt; else none, and the crate's check runs as before.
pub(super) fn stands(
    world: &World,
    cmd: &str,
    manifest: &Path,
    shown: &str,
    inputs: Option<&Kept>,
) -> Option<String> {
    if world.no_reuse || !world.only_of(manifest).is_empty() {
        return None;
    }
    let told = world.root.opt(ACROSS)?;
    let mut words = told.split_whitespace();
    let (sha, attempt, checks) = (words.next()?, words.next()?, words.next()?);
    let inputs = inputs?;
    let at = marks(inputs, cmd, manifest)?;
    // a check's own scope (`<check>:<scope>`, review f261) over the fourth word's
    let (every, own) = (words.next(), scope_of(checks, cmd)?);
    let kept = lines(&at).iter().any(|l| l == attempt)
        && match Some(own).filter(|o| !o.is_empty()).or(every) {
            None => true,
            Some(UNTOUCHED) => touched(&world.root, sha).is_some_and(|files| {
                let parent = format!("{sha}^");
                let shift = Shift::of(&world.root, (&parent, Some(sha)), &files);
                !owns(inputs, (&world.root, cmd), manifest, (&files, &shift))
            }),
            Some(REACH) => touched(&world.root, sha)
                .is_some_and(|files| !inputs.reads_any(&world.root, cmd, manifest, &files)),
            Some(_) => false,
        };
    kept.then(|| {
        let mut line = String::new();
        let _ = writeln!(
            line,
            "rust-checks: {cmd} kept across fix-up {sha} on {shown} - green at attempt {attempt}, not run again; no green kept for the fixed code, so the next landing's gate runs it"
        );
        line
    })
}

// `cmd`'s entry among `checks` (`<check>[:<scope>],...`): its own scope, empty where it names none; not there, none.
fn scope_of<'a>(checks: &'a str, cmd: &str) -> Option<&'a str> {
    checks.split(',').find_map(|c| {
        let (name, scope) = c.split_once(':').unwrap_or((c, ""));
        (name == cmd).then_some(scope)
    })
}

// The paths commit `sha` changes against its parent (both sides of a rename), none where git cannot read it.
fn touched(root: &Path, sha: &str) -> Option<BTreeSet<String>> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "diff-tree",
            "-r",
            "--root",
            "--no-commit-id",
            "--name-only",
            "--no-renames",
            "-z",
            sha,
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let text = String::from_utf8_lossy(&done.stdout);
    Some(
        text.split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}
