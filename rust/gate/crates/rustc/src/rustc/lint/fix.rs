// `karo-gate rust lint --fix --crate DIR...`, behind `make lint-fix CRATE=<dir>`. The lane runs it on a red batch, a crate a call,
// before it asks a fix-up builder for that batch's lint or format reds, and commits what it changed as that builder's head start
// (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`). WHY: builders do not lint while they work, so a batch is often red on lint at
// its first attempt, and many of those lints have a fix a machine can apply.
//
// Each crate in turn: every pass the lint runs ([`super::passes`]) with clippy's `--fix` (the machine-applicable suggestions only, by
// clippy's own rule), then the format `make format` writes (`assertline::format_crate`), then THE STRICT LINT, the gate's own passes
// under `-D warnings` ([`super::linted`]). A step that fails ends that crate's fix, its later steps not run, and the reply is red and
// names it; the next crate is fixed all the same. A failure that broke the crate's build first undoes what the call wrote there, and
// no edit a builder made meanwhile ([`failed`], `undo.rs`).
//
// THE FIX PASSES DENY NO WARNING: under `-D warnings` a lint is an error, and cargo's fix backs out a file whose fixed build still
// errs. So their exit 0 says nothing of what clippy left, and the strict lint after the format is what does. A call's exit 0 therefore
// says that its crates lint clean and are formatted, which lets the lane take its commit as the whole fix-up, with no builder. A
// crate's own passes take the small lane, as any lint pass does (`lint.rs` has the memory it was measured at); a family's joined passes
// run under one wide slot (`joined.rs`).
//
// EACH CRATE'S VERDICT ON A PHASE LINE: once a crate's verdict is known the call writes one `Phase` line, step [`STEP`], its span the
// crate's whole turn, its code the crate's and its `verdict` `clean`, `red` or `kept` ([`verdict`]). `measure fixup-builders` reads it
// to tell a crate that came out clean inside a red run, and to see a skipped crate at all. The readers of a task's time book the step
// to no category.
//
// A CRATE WHOSE LINT STANDS GREEN IS NOT FIXED AGAIN: its plain lint's kept key (`kept.rs`, `Verdict`), the one `make crate-checks`'
// lint step asks, says nothing it reads has moved since a clean lint, so there is nothing to fix. The call says so and runs its format
// alone, and its strict lint where that format moved its files ([`standing`]). A crate the call leaves clean keeps its key, read after
// its fixes and format, so the next call and the next plain lint stand on it. A fresh run (`FRESH=1`) stands on nothing, as the lint's
// does.
//
// THE RED CRATES FIRST, A FAMILY A CALL: in the tree of a repair's builder, the crates whose lint the gate found red (`karo_lane`'s
// `red_lints`) are fixed before the others named. Each of the two groups first has its fixes, format and strict passes made in one
// cargo call a family and a pass (`joined.rs`); then each crate is judged in its turn.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::super::own_writes::own;
use super::super::run::{cargo_fix, Ran};
use super::super::{assertline, crates, shown, Kept, Reads, Verdict, World};
use super::undo::{loud, sources, Files, Wrote};
use crate::Reply;

// What clippy is told beside each pass to make it fix: without the last two it refuses to edit a tree that an earlier pass or crate
// already changed.
pub(super) const FIX: [&str; 3] = ["--fix", "--allow-dirty", "--allow-staged"];

// THE LINTS HELD BACK (a knob, its value a guess): clippy lints whose machine fix is not applied, each passed as `-A clippy::<lint>`,
// so that its suggestion is left to the builder. It is empty, so every machine-applicable suggestion is taken: a wrong one is caught by
// the batch's next gate like any other edit. A lint belongs here once a gate shows its machine fix wrong.
pub(super) const HELD_BACK: [&str; 0] = [];

// The words after `--` for a fix pass: each lint of `held` allowed.
pub(in crate::rustc) fn allowed(held: &[&str]) -> Vec<String> {
    held.iter()
        .flat_map(|l| ["-A".to_owned(), format!("clippy::{l}")])
        .collect()
}

// The step of a crate's verdict line (the file's opening comment).
pub(in crate::rustc) const STEP: &str = "lint-fix";

// A crate's verdict: `kept` where its fix was skipped, else by its code, `clean` on 0 and `red` on any other.
pub(in crate::rustc) fn verdict(code: i32, kept: bool) -> &'static str {
    match (kept, code) {
        (true, _) => "kept",
        (false, 0) => "clean",
        (false, _) => "red",
    }
}

// A crate's verdict line: its turn from `began`, its code and its [`verdict`].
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

// A FIX THAT BROKE THE BUILD IS ROLLED BACK: `ran`'s words where its step failed, with each file the call `wrote` put back where its
// build broke. A build broke where a fix pass failed, which no `-D warnings` can have caused, or where the strict lint names
// a compiler error (`error[E`). WHY: the lane commits what the call leaves as a builder's head start, and clippy can break a build, as
// when its `--lib` pass takes out as unused an import that a test still uses. Rolled back, the red reaches the builder as the gate
// named it. Where the strict lint names lints alone, the fixes stay.
fn failed(world: &World, ran: &Ran, step: &str, broke: bool, wrote: &Wrote) -> (i32, String) {
    let broke = broke || format!("{}{}", ran.stdout, ran.stderr).contains("error[E");
    let back = if broke {
        let (undone, left) = wrote.back(&world.root);
        let sep = if left.is_empty() { "" } else { "; " };
        format!(
            ": its build broken, its fixes rolled back, {undone} file(s) as the call found them{sep}{left}"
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

// The crate's format, as `make format` writes it: its exit, and its words where it failed. A crate whose lint stands is formatted all
// the same, because the lane also asks `lint --fix` of a crate red in `format` alone, and a lint key reads code, not whitespace, so it
// does not see that red.
fn formatted(world: &World, manifest: &Path) -> (i32, String) {
    let ran = assertline::format_crate(world, manifest);
    let why = format!("format exit {})\n{}{}", ran.code, ran.stdout, ran.stderr);
    (ran.code, if ran.code == 0 { String::new() } else { why })
}

// [`formatted`], what it moved noted in `wrote`.
pub(super) fn format_noted(world: &World, manifest: &Path, wrote: &mut Wrote) -> (i32, String) {
    let at = manifest.parent().unwrap_or(&world.root);
    let before = sources(at);
    let done = formatted(world, manifest);
    wrote.rewrite(&before, at);
    done
}

// A crate whose lint stands: its format, then its strict lint where the format moved its files. Returns the exit and words of the first
// that failed, 0 where none did, and whether the skip holds, which is where the format left the files as `found` holds them. WHY THE
// SECOND LINT: the lane reads a call's exit 0 as every crate linting clean, so a crate the format moved cannot be passed on its old
// lint.
fn standing(world: &World, manifest: &Path, found: &Files) -> (i32, String, bool) {
    let mut wrote = Wrote::default();
    let (code, why) = own(world, || format_noted(world, manifest, &mut wrote));
    if code != 0 {
        return (code, why, false);
    }
    if sources(manifest.parent().unwrap_or(&world.root)) == *found {
        return (0, String::new(), true);
    }
    let (ran, _) = super::linted(world, manifest, None);
    if ran.code != 0 {
        let step = "still red under -D warnings after its format: ";
        let (code, why) = own(world, || failed(world, &ran, step, false, &wrote));
        return (code, why, false);
    }
    (0, String::new(), false)
}

// The call's rewrites undone, any file left standing named after `ran`'s words.
fn put_back(world: &World, wrote: &Wrote, ran: &mut Ran) {
    let (_, left) = wrote.back(&world.root);
    if !left.is_empty() {
        let _ = writeln!(ran.stderr, "the call's rewrites put back; {left}");
    }
}

// THE CALL'S OWN REWRITES ([`super::rewrite`]): where the red strict lint `ran` broke no build and names a site of `format_push_string`
// or `format_collect`, each site is rewritten to `write!`, and the crate is formatted and linted strictly again. Returns the lint to
// judge the crate by and the count rewritten. A rewrite whose format fails, or whose lint finds a build error, is put back and `ran`
// stands, so a rewrite never hands on a worse red than the one it found; a file edited meanwhile is left and named after its words.
fn rewrites(world: &World, manifest: &Path, mut ran: Ran) -> (Ran, usize) {
    let at = manifest.parent().unwrap_or(&world.root);
    let found = super::rewrite::sites(&ran.stderr);
    if found.is_empty() || ran.stderr.contains("error[E") {
        return (ran, 0);
    }
    let mut wrote = Wrote::default();
    let count = own(world, || {
        let before = sources(at);
        let count = super::rewrite::rewrite(at, &found);
        wrote.rewrite(&before, at);
        if count > 0 && format_noted(world, manifest, &mut wrote).0 != 0 {
            put_back(world, &wrote, &mut ran);
            return 0;
        }
        count
    });
    if count == 0 {
        return (ran, 0);
    }
    let (again, _) = super::linted(world, manifest, None);
    if format!("{}{}", again.stdout, again.stderr).contains("error[E") {
        own(world, || put_back(world, &wrote, &mut ran));
        return (ran, 0);
    }
    (again, count)
}

// The fix passes, then the format, what each wrote noted in `wrote`: the exit and words of the first that failed, 0 where none did. A
// pass's files are read once it holds its slot, so an edit made while it waited is what it found. Each write is said to the kept output
// on its own, never the waits between them (`own_writes.rs`).
fn machine(world: &World, manifest: &Path, wrote: &mut Wrote) -> (i32, String) {
    let at = manifest.parent().unwrap_or(&world.root);
    let after = allowed(&HELD_BACK);
    let after: Vec<&str> = after.iter().map(String::as_str).collect();
    for words in super::passes(manifest) {
        let all = [loud(words).as_slice(), &FIX].concat();
        let mut before = Files::new();
        let ran = cargo_fix(world, &all, manifest, &after, &mut || before = sources(at));
        wrote.pass(&before, at, &ran);
        if ran.code != 0 {
            return own(world, || failed(world, &ran, "", true, wrote));
        }
    }
    own(world, || format_noted(world, manifest, wrote))
}

// One crate's fix: its passes with `--fix`, its format, then its strict lint, and where that names a site the call can rewrite, the
// rewrite and the strict lint again ([`rewrites`]). Returns the exit and words of the first that failed, 0 where none did, and the
// count rewritten; a failure that broke the build undoes what the call wrote ([`failed`]). Where `joined` is given, the
// family's call has already made the fixes and the format, which `wrote` holds, so only the strict lint is left, and those inputs tell
// it what that call compiled.
fn fixed(
    world: &World,
    manifest: &Path,
    mut wrote: Wrote,
    joined: Option<&Kept>,
) -> (i32, String, usize) {
    if joined.is_none() {
        let (code, why) = machine(world, manifest, &mut wrote);
        if code != 0 {
            return (code, why, 0);
        }
    }
    // the strict lint says what the fix passes' exit cannot (the file's opening comment)
    let (ran, _) = super::linted(world, manifest, joined);
    let (ran, count) = if ran.code == 0 {
        (ran, 0)
    } else {
        rewrites(world, manifest, ran)
    };
    if ran.code != 0 {
        let step = "still red under -D warnings after the fixes: ";
        let (code, why) = own(world, || failed(world, &ran, step, false, &wrote));
        return (code, why, count);
    }
    (0, String::new(), count)
}

// What a crate's fix says it did where it lints clean. `stands`: its lint stood green before its format moved its files. `count`: the
// sites the call rewrote itself.
fn done(stands: bool, count: usize) -> String {
    if stands {
        "lint unchanged before its format, which moved its files; formatted, and the crate lints clean".to_owned()
    } else if count > 0 {
        format!("clippy's machine fixes applied, {count} site(s) of format_push_string or format_collect rewritten to write!, then formatted, and the crate lints clean")
    } else {
        "clippy's machine fixes applied, then formatted, and the crate lints clean".to_owned()
    }
}

// `found` in the order the call takes it: the crates whose lint the gate of the held repair found red, then the others, each group in
// the order named.
fn red_first(world: &World, found: &[PathBuf]) -> [Vec<PathBuf>; 2] {
    let red = karo_text::layout::common_dir(&world.root)
        .map(|common| karo_lane::lane_log::promotion::red_lints(&common, &world.root))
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

// `lint --fix` over the crates `named`, the red ones first, each in its turn once its family's joined call is made.
pub(in crate::rustc) fn run(world: &World, named: &[String]) -> Reply {
    let found = crates(&world.root, named);
    let mut inputs = Kept::read(world, "lint", Reads::Source, &found);
    let mut out = Out::default();
    for group in red_first(world, &found) {
        let mut joined = super::joined::fixed(world, &group, &found, &mut inputs, &mut out.stderr);
        for manifest in &group {
            let pre = joined.remove(manifest);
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

// The crates of the call, and what a crate's family's joined call wrote in it where one fixed it.
type Found<'a> = (&'a [PathBuf], Option<Wrote>);

// One crate's turn: passed over where its lint stands green, else fixed and judged, and its green kept where it is left clean. `pre` is
// what its family's joined call wrote in it, none where no such call fixed it. Where the turn moved the crate's files the
// tree's content ids (`inputs`, of every crate `found`) are read again, so a later crate built on it is asked by what it now reads.
fn turn(world: &World, manifest: &Path, (found, pre): Found<'_>, inputs: &mut Kept, out: &mut Out) {
    let dir = shown(world, manifest);
    let began = karo_event_log::guards::event_log_hooks::began();
    let at = manifest.parent().unwrap_or(&world.root);
    let before = sources(at);
    let stands = pre.is_none() && Verdict::ask(world, "lint", manifest, Some(inputs)).1;
    // a skip reads `kept` only where its format passed and moved nothing: a red format is a red crate, and one the format moved is
    // linted strictly again
    let (code, why, kept, count) = if stands {
        let (code, why, kept) = standing(world, manifest, &before);
        (code, why, kept, 0)
    } else {
        let joined = pre.is_some().then_some(&*inputs);
        let (code, why, count) = fixed(world, manifest, pre.unwrap_or_default(), joined);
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
