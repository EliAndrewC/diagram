// THE CORRECTNESS TIER'S CRATES (feature 461 T188; the GM 2026-11-29: "That feels like something that could come later in develop
// to main unless we have good reason to believe we're likely to have frequent downstream problems based on real precedent").
// `make rust-changed` is `make rust-test RUST_OWN=develop`, `l7r-gate rust test --own develop`: the tests of the crates whose OWN
// inputs changed since the merge base of the revision and HEAD, not of every crate built on them. check-32 (2026-11-29), one change to
// `rust/guard/shared`, built and tested 34 crates (583 s of builds, 359 s of tests summed, 12.6 min wall), and that night's seven
// rust-test reds at the tier were all repository-wide tests reading the tree (reviews' `agent_sync`, checks' `file_scale`), none a
// dependent broken by a crate it builds on. The dependents, and every crate, run at the develop-to-main promotion (`make done`).
//
// A crate's own inputs: a file its directory holds most nearly (the gate's `crates/*` sit inside the binary's), a workspace manifest
// every build reads (`WORKSPACE`; the manifest and the lock only by what changed in them for it, `changed/shift.rs`, 502 T34), a path
// its tests declare they read (`[package.metadata.l7r] reads`, the append-only records left out) - the precedent's reds were all of
// this kind - and a file its own Rust files compile in (`include_str!`). Not a file of a crate it builds from: that is the dependent's
// test the GM put at develop-to-main. A picked crate's run keeps its green as any whole run.
//
// The delta is `git diff --no-renames` against the merge base, the work tree included, and the untracked files: both sides of a rename
// count, and an edit not yet committed counts where the mode is run by hand. `test` and `lint` take it.
//
// THE LANDING TIER'S LINT TAKES IT TOO (feature 462 T581), on a knob: `make static LINT_OWN=<rev>` lints only the crates whose own
// files changed, the crates built on them not linted. Its own inputs are a test's but the declared reads, which no lint key reads.
// WHY: on 2026-11-28 `make land`'s lint was 173.2 min, 828 lines, 0 red, 826 of them compiling a crate. Its kept key already lints
// only a changed crate and the crates built on it (their key reads a dependency by its interface, 449 T113), but 33 of the 35 crates
// build on `rust/guard/shared`, and 16 of the 32 landings from 2026-11-28 00:00Z to 2026-11-29 11:00Z changed its (or `core`'s)
// non-test files, nearly always its `pub` items (a new `pub fn`, a `pub struct`), so nearly every landing linted every crate
// (measured: the landings' gate records' deltas; a lint at T567's landing and again at T126's, whose Rust was the same, kept all 35,
// 0.8 s - the key itself is sound). Every red lint line of the landing tier from 2026-11-20 to 2026-11-29 (15 of 3,537) was a
// changed crate's own finding or one a dependent's clippy repeats from a changed member it lints (`format_push_string` in `task`,
// red again on `gate`, `land` and `lane`): none was a dependent's own. What it costs: a lint a dependency's change raises in a
// dependent's unchanged code (a deprecation, a type that became `Copy`) goes unlinted where the knob is on - none in the record.
// `make land`'s gate turns it on, `LINT_OWN=origin/main` in its make's environment (462 T609: the four red landing lints of
// 2026-11-29, 24 crate lines, each had its error in a changed crate - lane-26's 14 lines were one error in `reviews`).
//
// THE CORRECTNESS TIER LINTS THE SAME WAY (464 T101): `make lint-changed`, `l7r-gate rust lint --own develop`, one of
// `check-tier-checks` (lane-26, -27, -29 and -30 each ended or took a fix-up over one). Since 464 T153 its red is REPORTED, never
// ejected (lane's `snapshot::REPORTED`): the develop-to-main batch's one fix-up mends it, blocking no builder (the GM for 462).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::kept::{declared_reads, git_z, rel_dir, under, Kept};
use super::World;

mod shift;
pub(super) use shift::Shift;

// The command-line flag; its value is the revision whose merge base with HEAD the delta is taken from.
pub(super) const FLAG: &str = "--own";

// The revision the arguments name, none where `--own` is absent (`parse` has refused an empty one).
pub(super) fn of(args: &[String]) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == FLAG)
        .map(|w| w[1].trim().to_owned())
        .filter(|r| !r.is_empty())
}

// The make variable that sets `--own` for `cmd`: `make static LINT_OWN=` for a lint, `make rust-test RUST_OWN=` for a test.
fn knob(cmd: &str) -> &'static str {
    if cmd == "lint" {
        "LINT_OWN"
    } else {
        "RUST_OWN"
    }
}

// The files changed since the merge base of `rev` and HEAD, and what they moved of the workspace; or why there is no base to take
// them from.
pub(super) fn delta(
    root: &Path,
    cmd: &str,
    rev: &str,
) -> Result<(BTreeSet<String>, Shift), String> {
    let base = crate::plan::git_line(root, &["merge-base", rev, "HEAD"]);
    if base.is_empty() {
        let knob = knob(cmd);
        let tier = if cmd == "lint" {
            "the landing tier's is main, the correctness tier's develop"
        } else {
            "the correctness tier's is develop"
        };
        return Err(format!(
            "rust-checks: {cmd} {knob}={rev} has no merge base with HEAD - name a commit or branch of this clone ({tier})\n"
        ));
    }
    let mut files: BTreeSet<String> =
        git_z(root, &["diff", "--name-only", "--no-renames", "-z", &base])
            .into_iter()
            .collect();
    files.extend(git_z(
        root,
        &["ls-files", "-z", "--others", "--exclude-standard"],
    ));
    let shift = Shift::of(root, (&base, None), &files);
    Ok((files, shift))
}

// Is `path` a directory's `CLAUDE.md`, a session's notes on the code beside it: never a crate's own input, so neither a kept key
// (`kept::inputs`) nor a `--own` pick reads it, but where it is compiled in or under a declared read (477 T117, as core's `runs_in`
// since 477 T110). WHY: T110 gave each gate crate its own CLAUDE.md, so a row edit moved that crate's keys: `lane`'s tests, their
// green standing in 0.8 s, ran again in 60.0 s on one appended line; and 245 of the 264 commits that edited `rust/gate/CLAUDE.md`
// (2026-11-20 to T110) touched no other file of the gate crate (`docs/records/measurements/2026-12-07/477-t117-claude-md-keys/record.md`).
// No test of a crate reads its own CLAUDE.md: `checks`' tree-wide tests do, and declare `.`. The parts a CLAUDE.md is split into, a
// `.md` directly in a `guide/` directory, are its notes too (481 T21): 481 T04 moved rust/guard's file-table rows into
// `rust/guard/guide/NN-*.md`, and a row edit there moved rust/guard's keys again.
pub(super) fn notes(path: &str) -> bool {
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let md = std::path::Path::new(name)
        .extension()
        .is_some_and(|e| e == "md");
    name == "CLAUDE.md" || (md && (dir == "guide" || dir.ends_with("/guide")))
}

// Do `files`, which moved `shift` of the workspace, hold one of the crate's own inputs (this module's head) for `cmd`: a lint's leave
// out the declared reads?
pub(super) fn owns(
    kept: &Kept,
    (root, cmd): (&Path, &str),
    manifest: &Path,
    (files, shift): (&BTreeSet<String>, &Shift),
) -> bool {
    let mine = rel_dir(manifest, root);
    let dirs: Vec<String> = kept.all.iter().map(|m| rel_dir(m, root)).collect();
    // a path is the crate's whose directory holds it most nearly, as the kept key reads it (`kept::inputs`)
    let is_mine = |p: &str| {
        dirs.iter()
            .filter(|d| p.starts_with(d.as_str()))
            .max_by_key(|d| d.len())
            .is_some_and(|d| *d == mine)
    };
    let declared = if cmd == "lint" {
        Vec::new()
    } else {
        declared_reads(manifest)
    };
    let compiled_in: BTreeSet<&str> = kept
        .includes
        .iter()
        .filter(|(from, _)| is_mine(from))
        .flat_map(|(_, inc)| inc.iter().map(String::as_str))
        .collect();
    shift.reaches(manifest)
        || files.iter().any(|p| {
            (is_mine(p) && !notes(p))
                || compiled_in.contains(p.as_str())
                || declared.iter().any(|d| under(p, d))
        })
}

// The crates of `found` a `--own` run tests, and its line saying which; `found` whole where the run names no revision.
pub(super) fn pick(
    world: &World,
    cmd: &str,
    kept: Option<&Kept>,
    found: Vec<PathBuf>,
) -> Result<(Vec<PathBuf>, String), String> {
    let Some(rev) = world.own.as_deref() else {
        return Ok((found, String::new()));
    };
    let knob = knob(cmd);
    let Some(kept) = kept.filter(|k| !k.ids.is_empty()) else {
        return Err(format!(
            "rust-checks: {cmd} {knob}={rev} needs a repository - outside one no delta can be taken\n"
        ));
    };
    let (files, shift) = delta(&world.root, cmd, rev)?;
    let of = found.len();
    let (picked, left): (Vec<PathBuf>, Vec<PathBuf>) = found
        .into_iter()
        .partition(|m| owns(kept, (&world.root, cmd), m, (&files, &shift)));
    let shown =
        |of: &[PathBuf]| -> Vec<String> { of.iter().map(|m| super::shown(world, m)).collect() };
    let names = shown(&picked);
    let rest = if cmd == "lint" {
        "are not linted here (462 T581)"
    } else {
        "run at the develop-to-main promotion (461 T188)"
    };
    let mut line = format!(
        "rust-checks: {cmd} {knob}={rev}: {} of {of} crate(s) whose own files changed since its merge base{}{}; the crates built on them {rest}\n",
        picked.len(),
        if names.is_empty() { "" } else { " - " },
        names.join(", ")
    );
    if shift.moved() && !left.is_empty() {
        let _ = writeln!(
            line,
            "rust-checks: {cmd} {knob}={rev}: the workspace's manifest or lock moved, yet not for the {} crate(s) left out, each with no own file changed and its lock entry, the outside packages it reaches and their shared settings the same at both ends (502 T34) - {}",
            left.len(),
            shown(&left).join(", ")
        );
    }
    Ok((picked, line))
}
