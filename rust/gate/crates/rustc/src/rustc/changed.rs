// The crates whose own files changed (`--own <rev>`). `make rust-changed`, the correctness tier's (`make rust-test RUST_OWN=develop`),
// tests only the crates whose own inputs changed since the merge base of the revision and HEAD, not every crate built on them. A change
// to a crate that most others build on would make the tier build and test nearly all of them, and its reds had come from tests that read
// the whole tree, not from a dependent broken by a crate it builds on. Of the dependents it tests those alone that name a public item
// the change altered (`changed/callers.rs`); the others, and every other crate, run at the develop-to-main promotion (`make done`).
//
// A crate's own inputs are: a file its directory holds most nearly (the gate's `crates/*` stand inside the binary's); a workspace
// manifest that every build reads (`WORKSPACE`; the manifest and the lock only by what changed in them for it, `changed/shift.rs`); a
// path its tests declare they read (`[package.metadata.karo] reads`, the append-only records left out), which is how a test of the
// whole tree is picked; and a file its own Rust files compile in (`include_str!`). A file of a crate it builds from is not one: that is
// a dependent's test. A picked crate's run keeps its green as any whole run does.
//
// For a test, a Rust file of the crate whose change is comments alone (`comment_form::only`, the builders' own rule) is no input: the
// program it compiles to is the same. It stays one for a test that declares it reads the file, or a crate that compiles its text in. On
// 2026-12-23 a day of comment tidying made a promotion build and test 31 of 79 crates. A lint still takes it, since clippy reads comments.
//
// The delta is `git diff --no-renames` against the merge base, with the work tree and the untracked files. So both sides of a rename
// count, and so does an edit not yet committed where the mode is run by hand. `test` and `lint` take it.
//
// The landing's lint takes `--own` too: `make static LINT_OWN=<rev>`, the variable set to `origin/main` by `make land`'s gate. Only the
// crates whose own files changed are linted. Its own inputs are a test's but for the declared reads, which no lint key reads. Without
// it a landing that changes a shared crate lints every crate built on that one, nearly all of them, though the red lints on record were
// each a changed crate's own finding. The cost is that a lint which a dependency's change raises in a dependent's unchanged code (a
// deprecation, a type that became `Copy`) is not seen while this is on.
//
// The correctness tier can lint the same way, `make lint-changed` (`karo-gate rust lint --own develop`), where the knob `check-tier-checks`
// names it; the setting leaves it out. Its red would be reported and eject nothing: the develop-to-main batch's one fix-up mends it.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::kept::{declared_reads, git_z, rel_dir, under, Kept};
use super::World;

mod callers;
mod shift;
pub(super) use shift::{items, member_line, Shift};

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation, CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion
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
    let files = files_since(root, &base);
    let shift = Shift::of(root, (&base, None), &files);
    Ok((files, shift))
}

// The files that differ from the commit `base` in the tree, the untracked ones among them.
pub(super) fn files_since(root: &Path, base: &str) -> BTreeSet<String> {
    let since = karo_base::untracked::since(root, base);
    let mut args = vec!["diff", "--name-only", "--no-renames", "-z"];
    args.extend(since.iter().map(String::as_str));
    let mut files: BTreeSet<String> = git_z(root, &args).into_iter().collect();
    files.extend(karo_base::untracked::under(root, &[]));
    files
}

// Is `path` a directory's `CLAUDE.md`, or a part of one (a `.md` file directly in a `guide/` directory)? These are notes for a session
// on the code beside them and never a crate's own input, so neither a kept key (`kept::inputs`) nor a `--own` pick reads one, except
// where it is compiled in or stands under a declared read. Counted as an input, an edited line of a crate's notes would run all its
// tests again, though they do not read it: the tests that read every CLAUDE.md belong to the tree-wide checks, which declare `.`.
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
    owns_but(
        kept,
        (root, cmd),
        manifest,
        (files, shift),
        &BTreeSet::new(),
    )
}

// The Rust files of `files` whose change since `rev`'s merge base with HEAD is comments alone.
fn comments_alone(root: &Path, rev: &str, files: &BTreeSet<String>) -> BTreeSet<String> {
    let base = crate::plan::git_line(root, &["merge-base", rev, "HEAD"]);
    let rust = || {
        files
            .iter()
            .map(String::as_str)
            .filter(|p| p.ends_with(".rs"))
    };
    let code = karo_gate_comments::comment_form::only::more_than(root, &base, rust());
    rust()
        .filter(|p| !code.iter().any(|c| c == p))
        .map(str::to_owned)
        .collect()
}

// `owns`, the files of `quiet` counted only where a test declares it reads them or a crate compiles their text in.
fn owns_but(
    kept: &Kept,
    (root, cmd): (&Path, &str),
    manifest: &Path,
    (files, shift): (&BTreeSet<String>, &Shift),
    quiet: &BTreeSet<String>,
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
            (is_mine(p) && !notes(p) && !quiet.contains(p))
                || compiled_in.contains(p.as_str())
                || declared.iter().any(|d| under(p, d))
        })
}

// What a `--own` run tests or lints.
#[derive(Default)]
pub(super) struct Picked {
    pub(super) found: Vec<PathBuf>,
    // Those of `found` picked for a file their tests declare they read, no file of their own having moved (`standing.rs`).
    pub(super) reading: Vec<PathBuf>,
    // The line saying which were picked.
    pub(super) line: String,
}

// The crates of `found` that a `--own` run tests or lints; `found` whole where the run names no revision.
pub(super) fn pick(
    world: &World,
    cmd: &str,
    kept: Option<&Kept>,
    found: Vec<PathBuf>,
) -> Result<Picked, String> {
    let Some(rev) = world.own.as_deref() else {
        return Ok(Picked {
            found,
            ..Picked::default()
        });
    };
    let knob = knob(cmd);
    let Some(kept) = kept.filter(|k| !k.ids.is_empty()) else {
        return Err(format!(
            "rust-checks: {cmd} {knob}={rev} needs a repository - outside one no delta can be taken\n"
        ));
    };
    let (files, shift) = delta(&world.root, cmd, rev)?;
    let quiet = if cmd == "test" {
        comments_alone(&world.root, rev, &files)
    } else {
        BTreeSet::new()
    };
    let of = found.len();
    let order = found.clone();
    let (mut picked, mut left): (Vec<PathBuf>, Vec<PathBuf>) = found
        .into_iter()
        .partition(|m| owns_but(kept, (&world.root, cmd), m, (&files, &shift), &quiet));
    // a lint's own inputs are a test's less the declared reads
    let reading = picked
        .iter()
        .filter(|m| !owns_but(kept, (&world.root, "lint"), m, (&files, &shift), &quiet))
        .cloned()
        .collect();
    let shown =
        |of: &[PathBuf]| -> Vec<String> { of.iter().map(|m| super::shown(world, m)).collect() };
    let names = shown(&picked);
    let rest = if cmd == "lint" {
        "are not linted here (462 T581)"
    } else {
        "run at the develop-to-main promotion (461 T188), but those that name what it altered"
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
    if cmd == "test" {
        let base = crate::plan::git_line(&world.root, &["merge-base", rev, "HEAD"]);
        let code = files.difference(&quiet).cloned().collect();
        let callers = callers::of(&world.root, &base, &kept.all, &code, &left);
        if !callers.is_empty() {
            left.retain(|m| callers.contains(m));
            let _ = writeln!(
                line,
                "rust-checks: {cmd} {knob}={rev}: {} crate(s) built on them name a public item the change altered and are tested too (S1991) - {}",
                left.len(),
                shown(&left).join(", ")
            );
            // in the run's own order, which keeps a family's crates together for their joined build
            picked = order
                .into_iter()
                .filter(|m| picked.contains(m) || left.contains(m))
                .collect();
        }
    }
    Ok(Picked {
        found: picked,
        reading,
        line,
    })
}
