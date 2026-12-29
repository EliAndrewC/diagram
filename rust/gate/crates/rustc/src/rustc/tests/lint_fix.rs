// `karo-gate rust lint --fix --crate DIR...`, the lane's lint fix: it runs every lint pass of a crate with clippy's `--fix`, formats the
// crate, then lints it strictly, one crate after another. A crate whose fix fails, or that is still red under `-D warnings` after it, is
// red, and the next is still fixed. Where it can, it first fixes a family's crates together in one call a pass, which `lint_joined.rs`
// tests; here each crate is fixed alone.

use std::time::Duration;

use super::fakes::{errs, says, world_of, Call};
use super::slot::{quick, quiet, telling};
use super::{calls, dispatch, parse, two_crates, world_with, Ran};
use crate::rustc::slot::take;

// A fake cargo that fails with `code` and `err` on a call opening with `with` that holds each of `parts`, and passes any other.
fn red_on(
    with: &'static str,
    parts: &'static [&'static str],
    code: i32,
    err: &'static str,
) -> impl Fn(&Call) -> Ran + Send + Sync {
    move |c| {
        if c.is(with, parts) {
            errs(code, err)
        } else {
            says(0, "")
        }
    }
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// The fake cargo's calls past its `--version` asks, each up to its manifest, with the crate it named.
fn asked(world: &crate::rustc::World) -> Vec<String> {
    calls(world)
        .iter()
        .filter(|c| !c.starts_with("--version"))
        .map(|c| {
            let (head, rest) = c.split_once(" --manifest-path ").unwrap_or((c, ""));
            let named = rest.split("/rust/").nth(1).unwrap_or("").split('/').next();
            format!("{head} @{}", named.unwrap_or(""))
        })
        .collect()
}

#[test]
fn a_fix_runs_every_lint_pass_with_clippys_fix_then_formats_then_lints_each_crate_strictly_in_turn()
{
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    let fix = ["lint", "--fix", "--crate", "rust/a rust/b"];
    // `--fix` is a lint's alone, and parsed as the lint of the crates it names
    assert_eq!(
        parse(&words(&fix)),
        Some(("lint", words(&["rust/a", "rust/b"]), false))
    );
    assert_eq!(parse(&words(&["test", "--fix"])), None);
    let done = dispatch(&world, &words(&fix));
    assert_eq!(done.code, 0, "{}", done.stderr);
    let with = "--fix --allow-dirty --allow-staged";
    // a fix pass runs without `--quiet`, which would keep back the names of the files cargo fixed (`lint/undo.rs`)
    let each = |c: &str| {
        [
            format!("clippy --all-targets {with} @{c}"),
            format!("clippy --all-targets --all-features {with} @{c}"),
            format!("fmt @{c}"),
            // the strict lint after it: its exit 0 says the crate is clean, which the lane's head start for a fix-up reads
            format!("clippy --quiet --all-targets --message-format=json-render-diagnostics @{c}"),
            format!("clippy --quiet --all-targets --all-features --message-format=json-render-diagnostics @{c}"),
        ]
    };
    assert_eq!(asked(&world), [each("a"), each("b")].concat());
    assert!(done.stdout.contains(
        "rust-checks: lint --fix on rust/a: clippy's machine fixes applied, then formatted, and the crate lints clean\n"
    ));
    assert!(done
        .stdout
        .contains("rust-checks: lint --fix ran on 2 crate(s)"));
}

#[test]
fn a_crate_clippy_cannot_fix_is_red_and_the_next_crate_is_still_fixed() {
    let (root, ..) = two_crates();
    let red = red_on("clippy", &["/rust/a/"], 101, "error: could not compile\n");
    let world = world_of(&root, red);
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains(
        "rust-checks: lint --fix FAILED on rust/a (clippy exit 101: its build broken, its fixes rolled back, 0 file(s) as the call found them)\nerror: could not compile"
    ));
    // its first pass failed, so neither its second pass nor its format ran; the next crate's every pass did
    let a: Vec<String> = asked(&world)
        .into_iter()
        .filter(|c| c.ends_with("@a"))
        .collect();
    assert_eq!(a.len(), 1);
    assert_eq!(
        asked(&world).iter().filter(|c| c.ends_with("@b")).count(),
        5
    );
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}

#[test]
fn a_crate_still_red_under_deny_warnings_after_its_fixes_is_red_and_named() {
    // clippy's fix passes run without `-D warnings`, so a lint it cannot fix by machine leaves them green; the strict pass after the
    // format is what says the crate is clean
    let (root, ..) = two_crates();
    let long = "error: this function has too many lines\n";
    let world = world_of(&root, red_on("clippy", &["json", "/rust/a/"], 101, long));
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("rust-checks: lint --fix FAILED on rust/a (still red under -D warnings after the fixes: clippy exit 101)\nerror: this function has too many lines"),
        "{}",
        done.stderr
    );
    // its fixes and format ran, then its first strict pass, red, ended it; the next crate was fixed and linted whole
    let a = asked(&world)
        .into_iter()
        .filter(|c| c.ends_with("@a"))
        .count();
    assert_eq!(a, 4);
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}

#[test]
fn a_lint_held_back_is_allowed_in_every_fix_pass() {
    use crate::rustc::lint::fix::allowed;
    assert_eq!(allowed(&[]), Vec::<String>::new());
    assert_eq!(
        allowed(&["similar_names"]),
        words(&["-A", "clippy::similar_names"])
    );
}

#[test]
fn a_crate_whose_format_fails_after_its_fix_is_red_and_named() {
    let (root, ..) = two_crates();
    let world = world_of(
        &root,
        red_on("fmt", &["/rust/a/"], 1, "error: cannot parse\n"),
    );
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains(
            "rust-checks: lint --fix FAILED on rust/a (format exit 1)\nerror: cannot parse"
        ),
        "{}",
        done.stderr
    );
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}

// A fake cargo that answers as `then` where that is red, and whose calls opening with `with` over `rust/a` that hold `part` leave `text` in
// its `lib.rs` and name it as cargo names a file it fixed.
fn leaving(
    root: &std::path::Path,
    (with, part, text): (&'static str, &'static str, &'static str),
    then: impl Fn(&Call) -> Ran + Send + Sync,
) -> impl Fn(&Call) -> Ran + Send + Sync {
    let lib = root.join("rust/a/src/lib.rs");
    move |c| {
        let mut ran = then(c);
        if ran.code == 0 && c.is(with, &[part, "/rust/a/"]) {
            std::fs::write(&lib, text).unwrap();
            ran.stderr.push_str(NAMED);
        }
        ran
    }
}

// What cargo says of a file its fix pass rewrote.
const NAMED: &str = "       Fixed src/lib.rs (1 fix)\n";

// Clippy's fix passes of `rust/a` rewriting it, for `leaving`, and its format doing so.
const FIXED: (&str, &str, &str) = ("clippy", "--fix", "fixed\n");
const FORMATTED: (&str, &str, &str) = ("fmt", "", "formatted\n");

#[test]
fn a_crate_whose_fixes_break_its_build_in_a_later_fix_pass_is_left_as_the_call_found_it() {
    // a pass can take out as unused an import that a test still uses (E0432), which breaks the crate; the call then leaves the crate as
    // it found it, so that no broken fix becomes the builder's head start, and the red goes on as the gate named it
    let (root, ..) = two_crates();
    let second = &["--all-features", "--fix", "/rust/a/"];
    let broken = red_on("", second, 101, "error[E0432]: unresolved import\n");
    let world = world_of(&root, leaving(&root, FIXED, broken));
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains("rust-checks: lint --fix FAILED on rust/a (clippy exit 101: its build broken, its fixes rolled back, 1 file(s) as the call found them)\nerror[E0432]"), "{}", done.stderr);
    assert_eq!(
        std::fs::read_to_string(root.join("rust/a/src/lib.rs")).unwrap(),
        "//! x\n"
    );
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/b:"));
}

#[test]
fn a_crate_whose_fixes_break_its_build_under_the_strict_lint_is_left_as_the_call_found_it() {
    let (root, ..) = two_crates();
    let import = "error[E0432]: unresolved import\n";
    let broken = red_on("clippy", &["json", "/rust/a/"], 101, import);
    let world = world_of(&root, leaving(&root, FIXED, broken));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains("(still red under -D warnings after the fixes: clippy exit 101: its build broken, its fixes rolled back, 1 file(s) as the call found them)"), "{}", done.stderr);
    assert_eq!(
        std::fs::read_to_string(root.join("rust/a/src/lib.rs")).unwrap(),
        "//! x\n"
    );
}

// A fake cargo whose first fix pass of `rust/a` adds a line to its lib and names it, and whose second finds the build broken.
fn fixes_then_breaks(
    root: &std::path::Path,
    beside: impl Fn() + Send + Sync,
) -> impl Fn(&Call) -> Ran + Send + Sync {
    let lib = root.join("rust/a/src/lib.rs");
    move |c| {
        if c.is("", &["--all-features", "--fix"]) {
            return errs(101, "error[E0432]: unresolved import\n");
        }
        if c.is("", &["--fix"]) {
            let text = std::fs::read_to_string(&lib).unwrap();
            std::fs::write(&lib, text + "// clippy's\n").unwrap();
            beside();
            return errs(0, NAMED);
        }
        says(0, "")
    }
}

#[test]
fn an_edit_made_while_a_fix_pass_waits_for_its_slot_stands_where_the_fix_is_rolled_back() {
    // the builder edits the file clippy goes on to fix: the fix goes, the edit it was made on stays
    let (root, ..) = two_crates();
    let lib = root.join("rust/a/src/lib.rs");
    let slots = super::scratch("lint-fix-wait");
    let mut world = world_of(&root, fixes_then_breaks(&root, || ()));
    let holder = take(&quick(&slots, 1), "holder\n", &mut quiet).hold;
    assert!(holder.is_some());
    let (patient, waiting) = telling(&slots, 1);
    world.slots = patient;
    world.small.count = 0;
    let code = std::thread::scope(|s| {
        let call =
            s.spawn(|| dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"])).code);
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        std::fs::write(&lib, "// edited\n").unwrap();
        drop(holder);
        call.join().unwrap()
    });
    assert_eq!(code, 1);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), "// edited\n");
}

#[test]
fn an_edit_made_while_a_fix_pass_compiles_stands_where_the_fix_is_rolled_back() {
    // cargo names the files it fixed, so another file that moved meanwhile is the builder's
    let (root, ..) = two_crates();
    let [lib, other] = ["lib.rs", "other.rs"].map(|f| root.join("rust/a/src").join(f));
    std::fs::write(&other, "// other\n").unwrap();
    let edit = {
        let other = other.clone();
        move || std::fs::write(&other, "// edited\n").unwrap()
    };
    let world = world_of(&root, fixes_then_breaks(&root, edit));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 1);
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "// edited\n");
    let said = "1 file(s) as the call found them; left as edited meanwhile: rust/a/src/other.rs)";
    assert!(done.stderr.contains(said), "{}", done.stderr);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), "//! x\n");
}

#[test]
fn an_edit_made_while_the_strict_lint_runs_stands_though_that_lint_finds_the_build_broken() {
    // the edited file no longer holds what the fix left in it, so it is not the call's to put back
    let (root, ..) = two_crates();
    let lib = root.join("rust/a/src/lib.rs");
    let strict = {
        let lib = lib.clone();
        move |c: &Call| {
            if c.is("clippy", &["json", "/rust/a/"]) {
                std::fs::write(&lib, "// edited\n").unwrap();
                return errs(101, "error[E0432]: unresolved import\n");
            }
            says(0, "")
        }
    };
    let world = world_of(&root, leaving(&root, FIXED, strict));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 1);
    let said = "0 file(s) as the call found them; left as edited meanwhile: rust/a/src/lib.rs)";
    assert!(done.stderr.contains(said), "{}", done.stderr);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), "// edited\n");
}

#[test]
fn a_crate_still_red_in_a_lint_alone_keeps_its_fixes() {
    // a lint clippy cannot fix by machine breaks no build: what it did fix stays, the builder's head start
    let (root, ..) = two_crates();
    let long = "error: this function has too many lines\n";
    let red = red_on("clippy", &["json", "/rust/a/"], 101, long);
    let world = world_of(&root, leaving(&root, FIXED, red));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 1);
    assert!(
        done.stderr
            .contains("(still red under -D warnings after the fixes: clippy exit 101)\n"),
        "{}",
        done.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("rust/a/src/lib.rs")).unwrap(),
        "fixed\n"
    );
}

#[test]
fn each_crate_s_verdict_is_written_on_a_phase_line_of_its_own() {
    // `measure fixup-builders` reads from this line, not from the builder's output, which crates came clean inside a red lint-only run;
    // the line's code is the failed step's own, clippy's 101
    let (root, ..) = two_crates();
    let world = world_of(&root, red_on("clippy", &["/rust/a/"], 101, ""));
    let done = dispatch(
        &world,
        &words(&["lint", "--fix", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(done.code, 1);
    let said: Vec<(String, String, i64)> = super::phases::phases(&root)
        .iter()
        .filter(|l| l["step"] == "lint-fix")
        .map(|l| {
            let krate = l["crates"][0].as_str().unwrap_or_default().to_owned();
            let verdict = l["verdict"].as_str().unwrap_or_default().to_owned();
            (krate, verdict, l["code"].as_i64().unwrap_or(-1))
        })
        .collect();
    let want = [("rust/a", "red", 101), ("rust/b", "clean", 0)];
    let want: Vec<(String, String, i64)> = want
        .iter()
        .map(|(k, v, c)| ((*k).to_owned(), (*v).to_owned(), *c))
        .collect();
    assert_eq!(said, want);
}

#[test]
fn a_verdict_is_clean_red_or_kept() {
    use crate::rustc::lint::fix::verdict;
    assert_eq!(verdict(0, false), "clean");
    assert_eq!(verdict(101, false), "red");
    // a crate whose strict lint stands green is skipped: kept, whatever code it was asked with
    assert_eq!(verdict(0, true), "kept");
}

// The fake cargo's clippy calls so far.
fn clippies(world: &crate::rustc::World) -> usize {
    calls(world)
        .iter()
        .filter(|c| c.starts_with("clippy"))
        .count()
}

// Each crate's `lint-fix` verdict line so far, in order.
fn verdicts(root: &std::path::Path) -> Vec<String> {
    let lines = super::phases::phases(root);
    let fixes = lines.iter().filter(|l| l["step"] == "lint-fix");
    fixes
        .map(|l| l["verdict"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn a_crate_whose_strict_lint_stands_green_on_its_kept_key_is_not_fixed_again() {
    // linting again the crates unchanged since their last clean lint took a third of one fix-up's `make lint-fix` time
    let (root, ..) = super::kept_crates();
    let world = world_with(&root, "exit 0");
    let fix = words(&["lint", "--fix", "--crate", "rust/a rust/b"]);
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 8);
    let again = dispatch(&world, &fix);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(clippies(&world), 8, "both crates' greens stand");
    // the verdict line of a crate skipped so reads `kept`
    assert_eq!(verdicts(&root), ["clean", "clean", "kept", "kept"]);
    assert!(again.stdout.contains("rust-checks: lint --fix on rust/a: lint unchanged - its last green result stands, nothing to fix; formatted\n"), "{}", again.stdout);
    // a standing crate is formatted all the same: the lane's head start asks a fix of a crate red in format alone
    let fmts = calls(&world)
        .iter()
        .filter(|c| c.starts_with("fmt"))
        .count();
    assert_eq!(fmts, 4);
    assert!(again
        .stdout
        .contains("rust-checks: lint --fix ran on 2 crate(s), 0 failed"));
    // the green a fix reaches is the plain lint's too, and one crate moved is the one fixed again
    let named = words(&["rust/a", "rust/b"]);
    let plain = super::super::answer(&world, "lint", &named, false);
    assert!(
        plain.stdout.contains("lint unchanged on rust/a"),
        "{}",
        plain.stdout
    );
    std::fs::write(root.join("rust/b/src/lib.rs"), "//! moved\n").unwrap();
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 12, "b alone fixed again");
}

#[test]
fn a_plain_lints_green_stands_for_a_fix_and_a_fresh_run_stands_on_nothing() {
    let (root, ..) = super::kept_crates();
    let world = world_with(&root, "exit 0");
    let named = words(&["rust/a"]);
    assert_eq!(super::super::answer(&world, "lint", &named, false).code, 0);
    assert_eq!(clippies(&world), 2);
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 2);
    let mut fresh = world_with(&root, "exit 0");
    fresh.no_reuse = true;
    assert_eq!(dispatch(&fresh, &fix).code, 0);
    assert_eq!(clippies(&fresh), 4);
}

#[test]
fn a_fix_that_rewrites_its_crate_keeps_the_green_of_what_it_left() {
    // the key kept is read after the fix and its format: the files the strict lint passed, not those the call found
    let (root, ..) = super::kept_crates();
    let world = world_of(&root, leaving(&root, FIXED, |_| says(0, "")));
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 4);
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 4);
    let plain = super::super::answer(&world, "lint", &words(&["rust/a"]), false);
    assert!(
        plain.stdout.contains("lint unchanged on rust/a"),
        "{}",
        plain.stdout
    );
}

#[test]
fn a_crate_still_red_after_its_fix_keeps_no_green() {
    let (root, ..) = super::kept_crates();
    let long = "error: too many lines\n";
    let world = world_of(&root, red_on("clippy", &["json", "/rust/a/"], 101, long));
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world, &fix).code, 1);
    assert_eq!(clippies(&world), 3);
    assert_eq!(dispatch(&world, &fix).code, 1);
    assert_eq!(clippies(&world), 6);
}

#[test]
fn a_crate_whose_lint_stands_but_whose_format_fails_is_red() {
    let (root, ..) = super::kept_crates();
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world_with(&root, "exit 0"), &fix).code, 0);
    let world = world_of(
        &root,
        red_on("fmt", &["/rust/a/"], 1, "error: cannot parse\n"),
    );
    let done = dispatch(&world, &fix);
    assert_eq!(done.code, 1);
    assert_eq!(clippies(&world), 0);
    // a skip whose format failed is red on its line, never `kept`
    assert_eq!(verdicts(&root), ["clean", "red"]);
    assert!(
        done.stderr.contains(
            "rust-checks: lint --fix FAILED on rust/a (format exit 1)\nerror: cannot parse"
        ),
        "{}",
        done.stderr
    );
}

#[test]
fn a_standing_crate_its_format_moved_is_linted_strictly_and_red_where_that_fails() {
    // a standing crate whose format moved its files is linted again: said `kept` with no lint, a lint-red crate could be taken whole as
    // the fix-up by the lane's head start
    let (root, ..) = super::kept_crates();
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world_with(&root, "exit 0"), &fix).code, 0);
    let long = "error: too many lines\n";
    let red = red_on("clippy", &["json", "/rust/a/"], 101, long);
    let world = world_of(&root, leaving(&root, FORMATTED, red));
    let done = dispatch(&world, &fix);
    assert_eq!(done.code, 1, "{}", done.stdout);
    assert_eq!(clippies(&world), 1);
    assert_eq!(verdicts(&root), ["clean", "red"]);
    assert!(done.stderr.contains("rust-checks: lint --fix FAILED on rust/a (still red under -D warnings after its format: clippy exit 101)\nerror: too many lines"), "{}", done.stderr);
}

#[test]
fn a_standing_crate_its_format_moved_and_that_lints_clean_is_clean_and_keeps_its_key() {
    let (root, ..) = super::kept_crates();
    let fix = words(&["lint", "--fix", "--crate", "rust/a"]);
    assert_eq!(dispatch(&world_with(&root, "exit 0"), &fix).code, 0);
    let world = world_of(&root, leaving(&root, FORMATTED, |_| says(0, "")));
    let done = dispatch(&world, &fix);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(clippies(&world), 2, "the strict lint alone, no fix pass");
    assert!(done.stdout.contains("rust-checks: lint --fix on rust/a: lint unchanged before its format, which moved its files; formatted, and the crate lints clean\n"), "{}", done.stdout);
    // the key kept is the formatted files': the next call stands on it
    assert_eq!(dispatch(&world, &fix).code, 0);
    assert_eq!(clippies(&world), 2);
    assert_eq!(verdicts(&root), ["clean", "clean", "kept"]);
}
