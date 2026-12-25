// A check that passed stays passed across its batch's fix-up. A fix-up's commit moves the keys of the crates it touches, so without
// this a batch would run every test again after a fix that can hardly change their answer. The lane tells each attempt's `make land`
// which attempt it is (`L7R_LANE_ATTEMPT=<batch>-<n>`), and a fix-up's attempt what its fix keeps (`L7R_KEPT_ACROSS=<sha>
// <batch>-<red attempt> <check,check>`); which fix keeps which check is the lane's to say (`lane_batch/src/run/fixup/across.rs`,
// `docs/process/audits/fixup-kept-results.md`).
//
// A crate green at an attempt, whether run or standing on its kept key, is marked with that attempt beside its kept keys
// (`rust-checks/<check>-<crate>.attempts`, the last [`KEEP`]). A check the fix-up's attempt is told to keep stands on its red
// attempt's mark: it is not run, its line says `kept across fix-up <sha>`, and no green is kept for the fixed code. The fix moved the
// check's key, so the next landing's gate runs it, and that is the backstop. A fresh run (`L7R_RUST_FRESH`) and a filtered one
// stand on nothing.
//
// The variable's fourth word limits the keep to some crates; with none it holds for all, and any other word keeps nothing:
//
// - [`UNTOUCHED`]: only a crate none of whose own inputs (`changed::owns`) the fix-up's commit changes. The lane asks it of a fix-up
//   that answered a red test or coverage run, since its change can alter what the tests of the crates it touches find.
// - [`REACH`]: only a crate the commit does not reach, which is one whose kept key reads none of the files it changes
//   (`Kept::reads_any`: its own files, the crates it builds from, the workspace's manifests, its declared reads). So the crates the
//   commit touches and those built on them run again (`docs/process/process-decisions.md`, "Validation re-runs only what the
//   fix-up touched").
//
// In both, every crate runs where git cannot read the commit. A check may carry a scope of its own, `<check>:<scope>`, which stands
// over the fourth word; one without takes the fourth word's. The lane gives the one or the other, so with no fourth word a lint fix-up
// can keep the tests everywhere (`test`) and the lint only out of its reach (`lint:reach`).

// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.lint_fix_keeps_tests
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.test_fix_keeps_untouched
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.partial_rerun
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.own_attempt_only
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.no_green_kept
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
// The fourth word of [`ACROSS`] that limits its keep to the crates the fix-up's commit does not touch (the lane's).
const UNTOUCHED: &str = "untouched";
// The fourth word of [`ACROSS`] that limits its keep to the crates the fix-up's commit does not reach (the lane's).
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
// keeps, the crate is marked green at its red attempt and the keep's scope takes the crate in; else none, and the crate's check runs.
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
    // a check's own scope (`<check>:<scope>`) stands over the fourth word's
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
    let mut git = Command::new("git");
    git.arg("-C").arg(root).args([
        "diff-tree",
        "-r",
        "--root",
        "--no-commit-id",
        "--name-only",
        "--no-renames",
        "-z",
        sha,
    ]);
    let done = l7r_base::spawn::output(&mut git)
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
