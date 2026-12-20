// THE LANE'S LINT FIX (feature 468 T73): `l7r-gate rust lint --fix --crate DIR...`, `make lint-fix CRATE=<dir>`. The lane runs it in
// a red develop-to-main batch's own tree, a crate a call, before it asks a fix-up builder for that batch's lint or format reds
// (the lane crate's `lane_batch/src/run/fixup/head.rs`), and commits what it changed as that builder's head start. WHY: every batch from
// lane-84 to lane-93 went red on lint at attempt 1, each costing a fix-up builder 30 to 75 minutes, and the GM ruled that builders
// do not lint (specs/462-efficiency-backlog/request.md lines 93 and 108) - so the mechanical part of the fix lives in the lane.
//
// Each crate in turn: every pass the lint runs ([`super::passes`]) with clippy's `--fix` (the machine-applicable suggestions only -
// clippy's own rule), then the format `make format` writes (`assertline::format_crate`), then THE STRICT LINT, the gate's own
// passes under `-D warnings` ([`super::linted`], 468 T93). A step that fails ends that crate's fix (its later steps not run), the
// reply red and naming it, and the next crate is fixed all the same - but a failure that broke the crate's build first puts its
// files back as the call found them (468 T238, [`failed`]). No `-D warnings` in the fix passes: under it a lint is an
// error, and cargo's fix backs out a file whose fixed build still errs - so their exit 0 says nothing of what clippy left, and the
// strict lint after the format is what does: a call's exit 0 says its crates now lint clean and are formatted, which the lane's
// head start reads to take its commit as the batch's fix-up with no builder (the lane crate's `fixup/head.rs`). Every call takes
// the small lane, as a lint pass does (461 T258; one crate alone measured 0.08-0.66 GiB, `docs/records/measurements/2026-11-27/lint-memory/`).
//
// EACH CRATE'S VERDICT ON A PHASE LINE (468 T269): once a crate's verdict is known the call writes one `Phase` line, step
// [`STEP`], its span the crate's whole turn, its code the crate's and its `verdict` `clean`, `red` or `kept` (468 T262's skip of a
// crate whose strict lint stands green, [`verdict`]). `measure fixup-builders` reads it to tell a crate clean inside a red lint-only
// run, and to see a skipped crate at all. WHY: until then it saw only the run's own ending or a `lints clean` line the builder happened
// to show - r273's land at its run 2 (1.7 min) read `first` where 468 T252 read it clean from the log the builder later removed
// (`docs/records/measurements/2026-12-06/468-t266-fixup-lint-unchanged/results.md`). The readers book the step to no category: its seconds
// are its `lint` and `format` lines' already.
//
// A CRATE WHOSE LINT STANDS GREEN IS NOT FIXED AGAIN (468 T262): its plain lint's kept key (`kept.rs`, `Verdict`) - the key
// `make crate-checks`' lint step asks - among its last greens says nothing it reads moved since a clean lint, so it has nothing to
// fix, and the call says so and runs no pass of it, only its format - and where that format moved its files, its strict lint again
// ([`standing`], 468 T274), `clean` where it passes and `red` where not. A crate the call leaves clean keeps its key, read after its fixes and format,
// so the next call and the next plain lint stand on it. WHY: lane-224's fix-up r273 (2026-12-06, 81.6 min) spent 14.4 min of its
// 5 `make lint-fix` runs and its crate-checks' lint re-linting crates unchanged since their last clean lint
// (`docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md`). A fresh run (`FRESH=1`) stands on nothing, as the lint's.
//
// THE RED CRATES FIRST, A FAMILY A CALL (497 T98): in the tree of a repair's builder the crates whose lint its gate found red are fixed
// before the others named (`l7r_lane`'s `red_lints`), each of the two groups' machine fixes, format and strict passes first made in
// one cargo call a family and a pass (`joined.rs`), then each crate judged in its turn as before.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::super::own_writes::own;
use super::super::run::{cargo_fix, Ran};
use super::super::{assertline, crates, shown, Kept, Reads, Verdict, World};
use crate::Reply;

// What clippy is told beside each pass to fix: its file edits taken over a tree an earlier pass or crate already changed.
pub(super) const FIX: [&str; 3] = ["--fix", "--allow-dirty", "--allow-staged"];

// THE LINTS HELD BACK (a GUESS knob, 468 T73): clippy lints whose machine fix the lane does not apply, each passed as `-A clippy::<lint>`
// so its suggestion is left to the builder. Empty: every machine-applicable suggestion clippy offers is taken, since a wrong one
// is caught by the batch's next gate like any other edit. What would fill it: a lint whose machine fix a later gate shows wrong.
pub(super) const HELD_BACK: [&str; 0] = [];

// The words after `--` for a fix pass: each lint of `held` allowed.
pub(in crate::rustc) fn allowed(held: &[&str]) -> Vec<String> {
    held.iter()
        .flat_map(|l| ["-A".to_owned(), format!("clippy::{l}")])
        .collect()
}

// The step of a crate's verdict line (468 T269, the module's doc).
pub(in crate::rustc) const STEP: &str = "lint-fix";

// A crate's verdict by its code: `kept` where its fix was skipped (468 T262), else `clean` on 0 and `red` on any other.
pub(in crate::rustc) fn verdict(code: i32, kept: bool) -> &'static str {
    match (kept, code) {
        (true, _) => "kept",
        (false, 0) => "clean",
        (false, _) => "red",
    }
}

// A crate's verdict line (468 T269): its turn from `began`, its code and [`verdict`].
pub(in crate::rustc) fn said(
    world: &World,
    manifest: &Path,
    began: SystemTime,
    code: i32,
    kept: bool,
) {
    let mut fields = serde_json::Map::new();
    fields.insert("crates".into(), serde_json::json!([shown(world, manifest)]));
    fields.insert("verdict".into(), serde_json::json!(verdict(code, kept)));
    super::super::phase::wrote_with(world, STEP, (began, code), fields);
}

// The Rust sources under `dir` (no `target`, no dot directory) with their bytes, as a crate's fix found them (468 T238).
pub(super) fn sources(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name());
        let skip = name == "target" || name.to_string_lossy().starts_with('.');
        if path.is_dir() && !skip {
            out.extend(sources(&path));
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.extend(std::fs::read(&path).ok().map(|b| (path, b)));
        }
    }
    out
}

// THE BUILD-BREAKING FIX ROLLED BACK (468 T238; lane-220's r264, 2026-12-05): `ran`'s words where its step failed, and, where the
// crate's build broke - any fix pass's failure, which no `-D warnings` can cause, or a compiler error (`error[E`) under the strict
// lint - its files put back as `found` held them, so a fix that broke the build is never handed on (the lane's head start commits
// what the call leaves): the red reaches the builder as the gate named it. A lint alone the strict lint names keeps the fixes.
// WHY: lane-220's lib pass took out as unused an import a test still used (E0432), and that broken commit was the builder's head
// start - 470 T134's `tool_moved` against 461 T153's test, which one pass of clippy cannot mend.
fn failed(ran: &Ran, step: &str, broke: bool, found: &[(PathBuf, Vec<u8>)]) -> (i32, String) {
    let broke = broke || format!("{}{}", ran.stdout, ran.stderr).contains("error[E");
    let undone = found
        .iter()
        .filter(|(p, b)| broke && std::fs::read(p).ok().as_ref() != Some(b))
        .filter(|(p, b)| std::fs::write(p, b).is_ok())
        .count();
    let back = if broke {
        format!(
            ": its build broken, its fixes rolled back, {undone} file(s) as the call found them"
        )
    } else {
        String::new()
    };
    (
        ran.code,
        format!(
            "{step}clippy exit {}{back})\n{}{}",
            ran.code, ran.stdout, ran.stderr
        ),
    )
}

// The crate's format, as `make format` writes it: its exit and words where it failed. A crate whose lint stands is formatted all the
// same (468 T262): the lane's head start asks `lint --fix` of a crate red in `format` alone, which a lint key reading code, not
// whitespace, does not see.
pub(super) fn formatted(world: &World, manifest: &Path) -> (i32, String) {
    let ran = assertline::format_crate(world, manifest);
    let why = format!("format exit {})\n{}{}", ran.code, ran.stdout, ran.stderr);
    (ran.code, if ran.code == 0 { String::new() } else { why })
}

// A crate whose lint stands (468 T262): its format, and where the format moved its files, its strict lint again (468 T274) - the
// exit and words of the first that failed, 0 where none did, and whether the skip holds (`kept`: the format left its files as
// `found` held them). WHY: lane-227's tier review (f300) found a standing crate whose format moved it said `kept` with no lint, so
// the lane's head start, which reads a call's exit 0 as every crate linting clean, could take a lint-red crate whole as the fix-up.
fn standing(world: &World, manifest: &Path, found: &[(PathBuf, Vec<u8>)]) -> (i32, String, bool) {
    let (code, why) = own(world, || formatted(world, manifest));
    if code != 0 {
        return (code, why, false);
    }
    if sources(manifest.parent().unwrap_or(&world.root)) == found {
        return (0, String::new(), true);
    }
    let (ran, _) = super::linted(world, manifest, None);
    if ran.code != 0 {
        let step = "still red under -D warnings after its format: ";
        let (code, why) = own(world, || failed(&ran, step, false, found));
        return (code, why, false);
    }
    (0, String::new(), false)
}

// Each file of `pre` put back as it held it (a rewrite undone).
pub(super) fn restored(pre: &[(PathBuf, Vec<u8>)]) {
    for (path, bytes) in pre {
        if std::fs::read(path).ok().as_ref() != Some(bytes) {
            let _ = std::fs::write(path, bytes);
        }
    }
}

// THE CALL'S OWN REWRITES (477 T680, [`super::rewrite`]): where the strict lint `ran` red names a site of `format_push_string` or
// `format_collect` and broke no build, each is rewritten to `write!`, the crate formatted and linted strictly again - the lint to
// judge the crate by and the count rewritten. A rewrite whose format or lint fails to build is put back, and `ran` stands, so a
// rewrite never hands on a red worse than the one it found.
fn rewrites(world: &World, manifest: &Path, ran: Ran) -> (Ran, usize) {
    let at = manifest.parent().unwrap_or(&world.root);
    let found = super::rewrite::sites(&ran.stderr);
    if found.is_empty() || ran.stderr.contains("error[E") {
        return (ran, 0);
    }
    let pre = sources(at);
    let count = own(world, || {
        let count = super::rewrite::rewrite(at, &found);
        if count > 0 && formatted(world, manifest).0 != 0 {
            restored(&pre);
            return 0;
        }
        count
    });
    if count == 0 {
        return (ran, 0);
    }
    let (again, _) = super::linted(world, manifest, None);
    if format!("{}{}", again.stdout, again.stderr).contains("error[E") {
        own(world, || restored(&pre));
        return (ran, 0);
    }
    (again, count)
}

// The fix passes, then the format, the writes a crate's fix opens with: the exit and words of the first that failed, 0 where none did.
// Each write is said on its own, never the waits between them (494 T72, `own_writes.rs`).
fn machine(world: &World, manifest: &Path, found: &[(PathBuf, Vec<u8>)]) -> (i32, String) {
    let after = allowed(&HELD_BACK);
    let after: Vec<&str> = after.iter().map(String::as_str).collect();
    for words in super::passes(manifest) {
        let all = [words, &FIX].concat();
        let ran = cargo_fix(world, &all, manifest, &after);
        if ran.code != 0 {
            return own(world, || failed(&ran, "", true, found));
        }
    }
    own(world, || formatted(world, manifest))
}

// One crate's fix: its passes with `--fix`, then its format, then its strict lint, its own rewrites and the strict lint again where
// that names any ([`rewrites`]); the exit and the words of the first that failed, 0 where none did, and the count rewritten - a
// failure that broke the crate's build leaving its files as the call found them ([`failed`]). `joined`, its family's call made the
// fixes and the format already: the strict lint alone is left, told by the run's inputs what that call compiled.
fn fixed(
    world: &World,
    manifest: &Path,
    found: &[(PathBuf, Vec<u8>)],
    joined: Option<&Kept>,
) -> (i32, String, usize) {
    if joined.is_none() {
        let (code, why) = machine(world, manifest, found);
        if code != 0 {
            return (code, why, 0);
        }
    }
    // the strict lint (468 T93, the module's doc): what the fix passes' exit cannot say
    let (ran, _) = super::linted(world, manifest, joined);
    let (ran, count) = if ran.code == 0 {
        (ran, 0)
    } else {
        rewrites(world, manifest, ran)
    };
    if ran.code != 0 {
        let step = "still red under -D warnings after the fixes: ";
        let (code, why) = own(world, || failed(&ran, step, false, found));
        return (code, why, count);
    }
    (0, String::new(), count)
}

// What a crate's fix says it did where it lints clean: `stands` its lint's green kept before its format, `count` the sites the call
// rewrote itself (477 T680).
fn done(stands: bool, count: usize) -> String {
    if stands {
        "lint unchanged before its format, which moved its files; formatted, and the crate lints clean".to_owned()
    } else if count > 0 {
        format!("clippy's machine fixes applied, {count} site(s) of format_push_string or format_collect rewritten to write!, then formatted, and the crate lints clean")
    } else {
        "clippy's machine fixes applied, then formatted, and the crate lints clean".to_owned()
    }
}

// `found` in the order the call takes it: the crates whose lint the held repair's gate found red, then the others, each in the order
// named.
fn red_first(world: &World, found: &[PathBuf]) -> [Vec<PathBuf>; 2] {
    let red = l7r_base::layout::common_dir(&world.root)
        .map(|common| l7r_lane::lane_log::promotion::red_lints(&common, &world.root))
        .unwrap_or_default();
    let named = |m: &PathBuf| red.contains(&shown(world, m));
    let (first, rest) = found.iter().cloned().partition(named);
    [first, rest]
}

// What a call says and how many crates it left red.
#[derive(Default)]
struct Out {
    stdout: String,
    stderr: String,
    bad: usize,
}

// `lint --fix` over the crates `named`, the red ones first (the module's doc), each in its turn once its family's joined call is made.
pub(in crate::rustc) fn run(world: &World, named: &[String]) -> Reply {
    let found = crates(&world.root, named);
    let mut inputs = Kept::read(world, "lint", Reads::Source, &found);
    let mut out = Out::default();
    for group in red_first(world, &found) {
        let joined = super::joined::fixed(world, &group, &found, &mut inputs);
        for manifest in &group {
            let pre = joined.get(manifest).map(Vec::as_slice);
            turn(world, manifest, (&found, pre), &mut inputs, &mut out);
        }
    }
    let _ = writeln!(
        out.stdout,
        "rust-checks: lint --fix ran on {} crate(s), {} failed - what clippy cannot fix by machine is left for the builder",
        found.len(),
        out.bad
    );
    Reply {
        stdout: out.stdout,
        stderr: out.stderr,
        code: i32::from(out.bad > 0),
    }
}

// A crate's files as a turn finds them, and as the call found them where its family's joined call fixed it.
type Found<'a> = (&'a [PathBuf], Option<&'a [(PathBuf, Vec<u8>)]>);

// One crate's turn: passed over where its lint stands green, else fixed and judged, its green kept where it is left clean. `pre` is its
// files as the call found them where its family's joined call fixed it, none where not. The tree's content ids (`inputs`, of every
// crate `found`) are read again where the turn moved its files, so a later crate built on it is asked by what it now reads.
fn turn(world: &World, manifest: &Path, (found, pre): Found<'_>, inputs: &mut Kept, out: &mut Out) {
    let dir = shown(world, manifest);
    let began = SystemTime::now();
    let at = manifest.parent().unwrap_or(&world.root);
    let before = sources(at);
    let stands = pre.is_none() && Verdict::ask(world, "lint", manifest, Some(inputs)).1;
    // a skip reads `kept` only where its format passed and moved nothing: a red format is a red crate (468 T262 over T269),
    // a moved one linted strictly again (468 T274)
    let (code, why, kept, count) = if stands {
        let (code, why, kept) = standing(world, manifest, &before);
        (code, why, kept, 0)
    } else {
        let joined = pre.map(|_| &*inputs);
        let (code, why, count) = fixed(world, manifest, pre.unwrap_or(&before), joined);
        (code, why, false, count)
    };
    said(world, manifest, began, code, kept);
    if sources(at) != before {
        *inputs = Kept::read(world, "lint", Reads::Source, found);
    }
    let done = done(stands, count);
    if kept {
        let _ = writeln!(
            out.stdout,
            "rust-checks: lint --fix on {dir}: lint unchanged - its last green result stands, nothing to fix; formatted"
        );
    } else if code == 0 {
        Verdict::ask(world, "lint", manifest, Some(inputs)).0.keep();
        let _ = writeln!(out.stdout, "rust-checks: lint --fix on {dir}: {done}");
    } else {
        out.bad += 1;
        let _ = writeln!(out.stderr, "rust-checks: lint --fix FAILED on {dir} ({why}");
    }
}
