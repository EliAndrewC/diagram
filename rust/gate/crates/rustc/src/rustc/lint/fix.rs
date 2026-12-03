//! THE LANE'S LINT FIX (feature 468 T73): `l7r-gate rust lint --fix --crate DIR...`, `make lint-fix CRATE=<dir>`. The lane runs it in
//! a red develop-to-main batch's own tree, a crate a call, before it asks a fix-up builder for that batch's lint or format reds
//! (the lane crate's `runner/run/fixup/head.rs`), and commits what it changed as that builder's head start. WHY: every batch from
//! lane-84 to lane-93 went red on lint at attempt 1, each costing a fix-up builder 30 to 75 minutes, and the GM ruled that builders
//! do not lint (specs/462-efficiency-backlog/request.md lines 93 and 108) - so the mechanical part of the fix lives in the lane.
//!
//! Each crate in turn: every pass the lint runs ([`super::passes`]) with clippy's `--fix` (the machine-applicable suggestions only -
//! clippy's own rule), then the format `make format` writes (`assertline::format_crate`), then THE STRICT LINT, the gate's own
//! passes under `-D warnings` ([`super::linted`], 468 T93). A step that fails ends that crate's fix (its later steps not run), the
//! reply red and naming it, and the next crate is fixed all the same. No `-D warnings` in the fix passes: under it a lint is an
//! error, and cargo's fix backs out a file whose fixed build still errs - so their exit 0 says nothing of what clippy left, and the
//! strict lint after the format is what does: a call's exit 0 says its crates now lint clean and are formatted, which the lane's
//! head start reads to take its commit as the batch's fix-up with no builder (the lane crate's `fixup/head.rs`). Every call takes
//! the small lane, as a lint pass does (461 T258; one crate alone measured 0.08-0.66 GiB, `dev/measurements/2026-11-27/lint-memory/`).

use std::fmt::Write as _;
use std::path::Path;

use super::super::run::cargo_small;
use super::super::{assertline, crates, shown, World};
use crate::Reply;

/// What clippy is told beside each pass to fix: its file edits taken over a tree an earlier pass or crate already changed.
const FIX: [&str; 3] = ["--fix", "--allow-dirty", "--allow-staged"];

/// THE LINTS HELD BACK (a GUESS knob, 468 T73): clippy lints whose machine fix the lane does not apply, each passed as `-A clippy::<lint>`
/// so its suggestion is left to the builder. Empty: every machine-applicable suggestion clippy offers is taken, since a wrong one
/// is caught by the batch's next gate like any other edit. What would fill it: a lint whose machine fix a later gate shows wrong.
const HELD_BACK: [&str; 0] = [];

/// The words after `--` for a fix pass: each lint of `held` allowed.
pub(in crate::rustc) fn allowed(held: &[&str]) -> Vec<String> {
    held.iter()
        .flat_map(|l| ["-A".to_owned(), format!("clippy::{l}")])
        .collect()
}

/// One crate's fix: its passes with `--fix`, then its format, then its strict lint; the exit and the words of the first that failed,
/// 0 where none did.
fn fixed(world: &World, manifest: &Path) -> (i32, String) {
    let after = allowed(&HELD_BACK);
    let after: Vec<&str> = after.iter().map(String::as_str).collect();
    for words in super::passes(manifest) {
        let all = [words, &FIX].concat();
        let ran = cargo_small(world, &all, manifest, &after);
        if ran.code != 0 {
            return (
                ran.code,
                format!("clippy exit {})\n{}{}", ran.code, ran.stdout, ran.stderr),
            );
        }
    }
    let ran = assertline::format_crate(world, manifest);
    if ran.code != 0 {
        return (
            ran.code,
            format!("format exit {})\n{}{}", ran.code, ran.stdout, ran.stderr),
        );
    }
    // the strict lint (468 T93, the module's doc): what the fix passes' exit cannot say
    let (ran, _) = super::linted(world, manifest, None);
    if ran.code != 0 {
        return (
            ran.code,
            format!(
                "still red under -D warnings after the fixes: clippy exit {})\n{}{}",
                ran.code, ran.stdout, ran.stderr
            ),
        );
    }
    (0, String::new())
}

/// `lint --fix` over the crates `named`, one after another (the module's doc).
pub(in crate::rustc) fn run(world: &World, named: &[String]) -> Reply {
    let found = crates(&world.root, named);
    let (mut stdout, mut stderr, mut bad) = (String::new(), String::new(), 0);
    for manifest in &found {
        let dir = shown(world, manifest);
        let (code, why) = fixed(world, manifest);
        if code == 0 {
            let _ = writeln!(
                stdout,
                "rust-checks: lint --fix on {dir}: clippy's machine fixes applied, then formatted, and the crate lints clean"
            );
        } else {
            bad += 1;
            let _ = writeln!(stderr, "rust-checks: lint --fix FAILED on {dir} ({why}");
        }
    }
    let _ = writeln!(
        stdout,
        "rust-checks: lint --fix ran on {} crate(s), {bad} failed - what clippy cannot fix by machine is left for the builder",
        found.len()
    );
    Reply {
        stdout,
        stderr,
        code: i32::from(bad > 0),
    }
}
