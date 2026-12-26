// The coverage run's build: what instruments which crate, and the builds a family's owed crates share.

use std::collections::BTreeMap;

use super::super::cover::{uncovered_each, workspace_only};
use super::fakes::{self, errs, lcov_cargo, says, world_of, Call};
use super::{answer, calls, check, nested_crates, scratch, two_crates, world_with, Ran};

mod e2e;

// Coverage instruments the workspace's crates only: the coverage flags leave RUSTFLAGS, the rest stays for every crate, and a
// wrapper cargo calls for the workspace's crates alone adds them; written once, and left be while its text is the same; no RUSTFLAGS,
// nothing done.
#[test]
fn coverage_instruments_the_workspace_s_crates_only() {
    let dir = scratch("rustc-cover-wrapper");
    let script = dir.join("instrument.sh");
    let lld = "-C link-arg=-fuse-ld=lld";
    let shown = || {
        BTreeMap::from([(
            "RUSTFLAGS".to_owned(),
            format!("{lld} -C instrument-coverage --cfg=coverage --cfg=trybuild_no_target"),
        )])
    };
    let mut env = shown();
    workspace_only(&mut env, &script);
    assert_eq!(env["RUSTFLAGS"], lld);
    assert_eq!(env["RUSTC_WORKSPACE_WRAPPER"], script.display().to_string());
    let text = std::fs::read_to_string(&script).unwrap();
    assert_eq!(
        text,
        "#!/bin/sh\nexec \"$@\" -C instrument-coverage --cfg=coverage --cfg=trybuild_no_target\n"
    );
    assert!(
        std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&script).unwrap().permissions())
            & 0o111
            != 0
    );
    let before = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    let file = std::fs::File::options().write(true).open(&script).unwrap();
    file.set_modified(before).unwrap();
    workspace_only(&mut shown(), &script);
    let after = std::fs::metadata(&script).unwrap().modified().unwrap();
    assert_eq!(after, before, "not written again");
    let mut none = BTreeMap::new();
    workspace_only(&mut none, &script);
    assert!(none.is_empty());
}

// The coverage builds together: a family's owed crates in one cargo call, each named by its package, a family of one by its
// manifest alone; a failed build of several asked again a crate at a time, and a crate with no binary named failing by name.
#[test]
fn a_family_s_owed_coverage_builds_go_together_and_a_failed_one_crate_by_crate() {
    let (root, g, mid, low) = nested_crates();
    let builds = |world: &super::World| -> Vec<String> {
        calls(world)
            .into_iter()
            .filter(|c| c.starts_with("test --no-run --lib"))
            .collect()
    };
    let world = world_with(&root, "exit 0");
    let (got, said) = uncovered_each(&world, &[&g, &mid, &low]);
    let together = builds(&world);
    assert_eq!(together.len(), 1);
    assert!(
        together[0].ends_with("-p g -p g_mid -p g_low"),
        "{}",
        together[0]
    );
    assert!(
        said.contains("cover build of 3 crate(s)")
            && said.contains("of 3 crate(s), ")
            && said.contains(" at a time")
    );
    let failed = BTreeMap::from([(
        root.join("rust/g/crates/low").display().to_string(),
        vec![0],
    )]);
    assert_eq!(got[&low], failed);
    let broke = world_of(&root, |c| says(i32::from(c.words[1] == "--no-run"), ""));
    let (got, said) = uncovered_each(&broke, &[&g, &mid, &low]);
    assert_eq!(builds(&broke).len(), 4);
    assert!(said.contains("cover build of 1 crate(s)"));
    assert_eq!((got.len(), &got[&low]), (3, &failed));
    let (other, a, _) = two_crates();
    let alone = world_with(&other, "exit 0");
    let _ = uncovered_each(&alone, &[&a]);
    assert!(builds(&alone).iter().all(|c| !c.contains(" -p ")));
    assert_eq!(builds(&alone).len(), 1);
}

// TWO CRATES OF ONE DIRECTORY NAME in one family (as `rust/gate/crates/lane` and `rust/gate/programs/lane`) keep their profiles and
// their red logs apart: each run's report directory and log are named by the crate's path. Under the bare name the two, run side by
// side, would clear each other's profiles, and one's report would be read as the other's.
#[test]
fn two_crates_of_one_directory_name_share_no_report_directory() {
    let (root, _, _, low) = nested_crates();
    let twin = root.join("rust/g/programs/low/Cargo.toml");
    std::fs::create_dir_all(twin.parent().unwrap().join("src")).unwrap();
    std::fs::write(&twin, "[package]\nname = \"g_program_low\"\n").unwrap();
    std::fs::write(twin.parent().unwrap().join("src/lib.rs"), "").unwrap();
    let both = [&low, &twin].map(|m| m.display().to_string());
    let world = world_of(&root, move |c| {
        if !c.opens("test --no-run") {
            return says(0, "");
        }
        let exe = std::path::Path::new(c.var("CARGO_TARGET_DIR")).join("debug/deps/x-keep");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "# a test binary\n").unwrap();
        let cargo = c.beside.to_path_buf();
        fakes::give(&exe, move |b| {
            fakes::noted(&cargo, "profiles", b.var("LLVM_PROFILE_FILE"));
            says(1, "")
        });
        let exe = exe.display();
        let named = |m| format!("{{\"executable\":\"{exe}\",\"manifest_path\":\"{m}\"}}\n");
        says(0, &both.each_ref().map(named).concat())
    });
    let (got, _) = uncovered_each(&world, &[&low, &twin]);
    assert_eq!(got.len(), 2);
    let work = super::super::cover::cover_dir(&world, &low);
    let profiles = std::fs::read_to_string(world.target.join("profiles")).unwrap();
    let mut profiles: Vec<&str> = profiles.lines().collect();
    profiles.sort_unstable();
    let names = ["g-crates-low", "g-programs-low"];
    let at = |n: &str| work.join("view").join(n).join("rust-%p-%22m.profraw");
    assert_eq!(profiles, names.map(|n| at(n).display().to_string()));
    for name in names {
        assert!(work.join(format!("red-{name}.log")).is_file(), "{name}");
    }
}

// A COVERAGE BUILD'S LINK ON A MIXED SESSION, healed once, as the test build's is (`stale.rs`): the family's build directory holds
// a crate's sessions and fingerprints the linker names; they are dropped and the group asked once more, a `link-heal` line beside
// its `cover-build` line. Where that build fails too, the crate-by-crate builds heal nothing again, though cargo wrote the crate's
// sessions anew.
#[test]
fn a_coverage_build_s_link_on_a_mixed_session_is_healed_once() {
    use super::stale::{cache, link_error};
    let (root, g, mid, low) = nested_crates();
    let fails = |n: usize| {
        move |c: &Call| {
            if !c.opens("test --no-run --lib") {
                return says(0, "");
            }
            std::fs::create_dir_all(c.text("sessions")).unwrap();
            if c.nth("test --no-run --lib") <= n {
                return errs(101, &c.text("link-error"));
            }
            says(0, "")
        }
    };
    let heals = |root: &std::path::Path| -> Vec<i64> {
        super::phases::phases(root)
            .iter()
            .filter(|l| l["step"] == "link-heal")
            .map(|l| l["code"].as_i64().unwrap())
            .collect()
    };
    let builds = |world: &super::World| {
        calls(world)
            .iter()
            .filter(|c| c.starts_with("test --no-run --lib"))
            .count()
    };
    for (n, built, healed) in [(1, 2, &[0][..]), (99, 5, &[0, 101][..])] {
        let world = world_of(&root, fails(n));
        let profile = super::super::cover::cover_dir(&world, &g).join("target/debug");
        cache(&profile);
        std::fs::write(world.target.join("link-error"), link_error(&profile)).unwrap();
        let session = profile.join("incremental/k-aaa").display().to_string();
        std::fs::write(world.target.join("sessions"), session).unwrap();
        let _ = uncovered_each(&world, &[&g, &mid, &low]);
        assert_eq!(builds(&world), built);
        assert!(!profile.join(".fingerprint/k-0123456789abcdef").exists());
        assert!(profile.join(".fingerprint/other-1111111111111111").exists());
        assert_eq!(heals(&root), healed);
    }
}

// A fake cargo whose report fails while `report-error` stands beside it and its report calls number at most `report-fails`: the
// error is its stderr.
fn report_failing(c: &Call) -> Ran {
    let report = "llvm-cov report";
    if c.opens(report) && c.told("report-error") {
        let fails: usize = c.text("report-fails").parse().unwrap();
        if c.nth(report) <= fails {
            return errs(1, &c.text("report-error"));
        }
    }
    lcov_cargo(c)
}

// A real red report's words: profiles cut short, then the merge refused.
const CUT: &str = "warning: cover-browser/view/browser/rust-3077229-17576447610726479430_1.profraw: invalid instrumentation profile data (file header is corrupt)\nwarning: cover-browser/view/browser/rust-3077195-17576447610726479430_11.profraw: invalid instrumentation profile data (file header is corrupt)\nwarning: rust-863020-17576447610726479430_4.profraw: empty raw profile file\nerror: no profile can be merged\nerror: failed to merge profile data: process didn't exit successfully: `llvm-profdata merge` (exit status: 1)\n";
const CUT_NAMES: &str = "rust-3077229-17576447610726479430_1.profraw, rust-3077195-17576447610726479430_11.profraw, rust-863020-17576447610726479430_4.profraw";

fn count(world: &super::World, call: &str) -> usize {
    let calls = calls(world);
    calls.iter().filter(|c| c.starts_with(call)).count()
}

// The file a red coverage run of the fixture's crate `a` is kept in, and its line naming it.
fn kept(world: &super::World) -> (std::path::PathBuf, String) {
    let at = world.target.join("cover-a/red-a.log");
    let line = format!("  the red run's whole output: {}\n", at.display());
    (at, line)
}

// A REPORT THAT FAILS ON CUT PROFILES, every test green: the crate's coverage is run again once, tests and
// report, and said so on the timing lines; green the second time, the crate passes. Red again, the line says REPORT, that every
// test passed, the report's own errors, the profiles refused, why no report over the rest, and the fix - beside the two lines the
// landing lane reads, unchanged - and the whole output is kept where the line says, until the crate's next green run.
// Asserts COVERAGE_FLOOR_FULL.cut_profile_rerun.
#[test]
fn a_report_that_refuses_a_cut_profile_is_run_again_once_and_says_report() {
    let (root, a, _) = two_crates();
    let world = world_of(&root, report_failing);
    let write = |name: &str, text: &str| std::fs::write(world.target.join(name), text).unwrap();
    write("lcov", "");
    write("report-error", CUT);
    write("report-fails", "1");
    let (got, said) = uncovered_each(&world, &[&a]);
    assert!(got[&a].is_empty());
    let again = format!("rust-checks: cover report a failed with every test green: it refused 3 profile(s) cut short or empty ({CUT_NAMES}) - the crate's coverage, tests and report, is run again once (462 T584)\n");
    assert!(said.contains(&again), "{said}");
    assert_eq!(count(&world, "llvm-cov report"), 2);
    let runs = || std::fs::read_to_string(world.target.join("runs")).unwrap();
    assert_eq!(runs().lines().count(), 2);
    let (at, line) = kept(&world);
    assert!(!at.exists());
    // one `cover-run` line for the two runs, green: a red one beside a green crate would be a red unit the lane places
    let runs_recorded: Vec<i64> = super::phases::phases(&root)
        .iter()
        .filter(|l| l["step"] == "cover-run")
        .map(|l| l["code"].as_i64().unwrap())
        .collect();
    assert_eq!(runs_recorded, [0]);

    write("report-fails", "99");
    let done = answer(&world, "cover", &["rust/a".to_owned()], false);
    assert_eq!(count(&world, "llvm-cov report"), 4);
    assert_eq!(runs().lines().count(), 4);
    let dir = root.join("rust/a").display().to_string();
    let wanted = format!(
        "rust-checks: cover FAILED on rust/a\n\
         {dir} - lines no test reaches: 0\n\
         rust-checks: the coverage REPORT failed on a - every test passed; `cargo llvm-cov report` itself failed, so no line is judged and no test is to fix:\n\
         error: no profile can be merged\n\
         error: failed to merge profile data: process didn't exit successfully: `llvm-profdata merge` (exit status: 1)\n  \
         it refused 3 profile(s) cut short or empty: {CUT_NAMES}\n  \
         the crate's coverage was run again once before this line, tests and report, and the report failed the same way (a report over the profiles left would list lines a test reaches as unreached: a cut profile loses its process's counts)\n  \
         fix: a process the tests start is killed, or ends, before its profile is written - wait for its exit where a clock kills it (462 T575, rust/browser/src/cdp.rs `close`); where the tests start none, ask again\n\
         {line}\n\
         rust-checks: 1 crate(s) failed cover - test the lines llvm-cov names, from the crate's tests; a crate whose build, tests or report failed says its own fix on its line above\n"
    );
    assert_eq!(done.stderr, wanted);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), CUT);

    std::fs::remove_file(world.target.join("report-error")).unwrap();
    assert_eq!(check(&world, "cover", &a, false).code, 0);
    assert!(!at.exists());
}

// A report that fails on anything else is not run again, and says its own error; more than five profiles are counted past the
// fifth; a report that exits 0 and writes nothing says so.
// Asserts COVERAGE_FLOOR_FULL.cut_profile_rerun.
#[test]
fn a_report_s_other_failures_say_report_and_are_not_run_again() {
    let (root, a, _) = two_crates();
    let world = world_of(&root, report_failing);
    let write = |name: &str, text: &str| std::fs::write(world.target.join(name), text).unwrap();
    write("lcov", "");
    write("report-fails", "99");
    write("report-error", "note: one\nthe tool is missing\n");
    let (_, line) = kept(&world);
    let head = "rust-checks: the coverage REPORT failed on a - every test passed; `cargo llvm-cov report` itself failed, so no line is judged and no test is to fix:\n";
    let done = check(&world, "cover", &a, false);
    assert_eq!(count(&world, "llvm-cov report"), 1);
    let own = "  fix: what `cargo llvm-cov report` names above - its own failure, not a test's - then ask again\n";
    assert_eq!(
        done.stderr,
        format!("{head}note: one\nthe tool is missing\n{own}{line}")
    );
    let many: String = (0..7)
        .map(|n| format!("warning: view/p{n}.profraw: empty raw profile file\n"))
        .collect();
    write("report-error", &many);
    let done = check(&world, "cover", &a, false);
    let named = "it refused 7 profile(s) cut short or empty: p0.profraw, p1.profraw, p2.profraw, p3.profraw, p4.profraw (+2 more)\n";
    assert!(done.stderr.contains(named), "{}", done.stderr);
    assert!(done
        .stderr
        .contains("p6.profraw: empty raw profile file\n  it refused"));
    assert!(!done.stderr.contains("p1.profraw: empty raw profile file"));

    let silent = world_of(&root, |c| {
        if c.opens("llvm-cov report") {
            return says(0, "");
        }
        lcov_cargo(c)
    });
    let done = check(&silent, "cover", &a, false);
    let (_, line) = kept(&silent);
    let none = "  it exited 0 and wrote no report this check can read\n  fix: run it by hand for its own words - `cargo llvm-cov report --lcov`, in the crate's directory - then ask again\n";
    assert_eq!((done.code, done.stderr), (1, format!("{head}{none}{line}")));
}

// A COVERAGE RUN WHOSE TESTS RAN PAST THEIR BOUND SAYS SO, as a test run does: its `SLOW` line, and no other line of the tests' stderr,
// is in the check's output where the crate is green, where it has a line no test reaches, where its report failed, and for both runs of
// one run again for a cut profile. It would catch the line dropped at any of these, which leaves the run named in `alive/` alone.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_coverage_run_past_its_bound_says_so_green_or_red() {
    const SLOW: &str = "rust-checks: SLOW: a test program still ran past its bound\n";
    let (root, a, _) = two_crates();
    let world = world_of(&root, report_failing);
    let write = |name: &str, text: &str| std::fs::write(world.target.join(name), text).unwrap();
    write("slow", &format!("a test's own word\n{SLOW}"));
    write("lcov", "");
    let cover = || answer(&world, "cover", &["rust/a".to_owned()], false);
    let said = |text: &str| (text.matches(SLOW).count(), text.contains("own word"));

    // one line no test reaches: red, the line beside the listing
    let at = a.with_file_name("src").join("lib.rs");
    write(
        "lcov",
        &format!("SF:{}\nDA:1,0\nend_of_record\n", at.display()),
    );
    let done = cover();
    assert!(
        done.stderr.contains("lines no test reaches: 1\n"),
        "{}",
        done.stderr
    );
    assert_eq!(said(&done.stderr), (1, false), "{}", done.stderr);

    // a report that failed with no `error` line of its own, whose words are then all it wrote
    write("lcov", "");
    write("report-error", "it broke\n");
    write("report-fails", "2");
    let done = cover();
    assert!(
        done.stderr.contains("REPORT failed on a"),
        "{}",
        done.stderr
    );
    assert!(done.stderr.contains(":\nit broke\n"), "{}", done.stderr);
    assert_eq!(said(&done.stderr), (1, false), "{}", done.stderr);

    // run again for a cut profile, then green: each run's line
    write("report-error", CUT);
    write("report-fails", "3");
    let done = cover();
    assert_eq!(
        (done.code, said(&done.stdout)),
        (0, (2, false)),
        "{}",
        done.stdout
    );
}

// Green at its first run, asked alone: its line once.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_green_coverage_run_past_its_bound_shows_its_line() {
    let (root, _, _) = two_crates();
    let world = world_of(&root, lcov_cargo);
    let line = "rust-checks: SLOW: a test program still ran past its bound\n";
    std::fs::write(world.target.join("slow"), line).unwrap();
    std::fs::write(world.target.join("lcov"), "").unwrap();
    let done = answer(&world, "cover", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(done.stdout.matches(line).count(), 1, "{}", done.stdout);
}

// A run whose TESTS fail says tests and names them, cargo's own lines kept below; one that names none says so; a failed BUILD says
// build; and a run green but for what its tests left says that - none of them the report's line, and no report asked of red tests.
// Asserts COMPILER_RUNS_SUPERVISED.leaks_named.
// Asserts COVERAGE_FLOOR_FULL.cut_profile_rerun.
#[test]
fn a_red_coverage_run_says_whether_its_build_its_tests_or_what_they_left_failed() {
    let (root, a, _) = two_crates();
    let world = world_of(&root, lcov_cargo);
    let fail = |text: &str| std::fs::write(world.target.join("failtest"), text).unwrap();
    let (at, line) = kept(&world);
    fail("---- x::one stdout ----\nthread 'x::one' panicked at a/src/lib.rs:3:5:\n---- y::two stdout ----\n");
    let done = check(&world, "cover", &a, false);
    let out = std::fs::read_to_string(&at).unwrap();
    assert_eq!(
        done.stderr,
        format!("rust-checks: the coverage run's TESTS failed on a - failing: x::one, y::two - fix what fails there (`make rust-test CRATE=rust/a ONLY=<test>` runs one alone), then ask again:\n{out}{line}")
    );
    assert!(
        out.contains("thread 'x::one' panicked at a/src/lib.rs:3:5:\n") && out.ends_with("boom\n")
    );
    fail("");
    let done = check(&world, "cover", &a, false);
    assert_eq!(
        done.stderr,
        format!("rust-checks: the coverage run's TESTS failed on a and names no failing test (a run killed at its ceiling, or one that crashed) - read its last output below, fix that, then ask again:\nboom\n{line}")
    );
    assert_eq!(count(&world, "llvm-cov report"), 0);

    let broke = world_of(&root, |c| {
        if c.words[1] == "--no-run" {
            return errs(1, "error[E0425]: x\n");
        }
        says(0, "")
    });
    let done = check(&broke, "cover", &a, false);
    let (_, line) = kept(&broke);
    assert_eq!(
        done.stderr,
        format!("rust-checks: the coverage BUILD failed on a - no test ran and no line is judged; fix what the compiler names, then ask again:\nerror[E0425]: x\nrust-checks: the coverage build named no test binary for {}\n{line}", a.display())
    );

    let left = world_of(&root, |c| {
        if c.opens("llvm-cov report") {
            let tmp = std::path::Path::new(c.var("TMPDIR"));
            assert!(tmp.is_absolute());
            std::fs::write(tmp.join("l7r-cover"), "").unwrap();
        }
        lcov_cargo(c)
    });
    std::fs::write(left.target.join("lcov"), "").unwrap();
    let done = check(&left, "cover", &a, false);
    let (_, line) = kept(&left);
    let head = "rust-checks: the coverage run on a passed its tests and wrote its report, then failed on what the tests left behind - the fix is in its lines:\nrust-checks: the tests left 1 entry in their TMPDIR, which they must remove: l7r-cover\n  fix: hold the directory";
    assert!(done.stderr.starts_with(head), "{}", done.stderr);
    assert!(done.stderr.ends_with(&line));
}

// A COVERAGE RUN KEPT BY ITS INSTRUMENTED BINARY: a crate whose key moved - a source of its own or of a crate it builds
// from - but whose instrumented test binary and every input of its run but its Rust sources already passed coverage clean runs no
// test and no report, and is clean; a new binary, a moved input that is no Rust source, a run that was not clean and a fresh run
// each run it.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn an_instrumented_binary_that_passed_coverage_clean_runs_no_test() {
    let (root, a, _) = super::kept_crates();
    let world = world_of(&root, lcov_cargo);
    let write = |name: &str, text: &str| std::fs::write(world.target.join(name), text).unwrap();
    write("lcov", "");
    let runs = || {
        let text = std::fs::read_to_string(world.target.join("runs")).unwrap_or_default();
        text.lines().count()
    };
    assert_eq!(answer(&world, "cover", &[], false).code, 0);
    assert_eq!(runs(), 2);
    // a source moved, the binary did not: built, not run
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! moved\nfn f() {}\n").unwrap();
    let kept = answer(&world, "cover", &[], false);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(
        kept.stdout.contains("cover clean on 2 crate(s)"),
        "{}",
        kept.stdout
    );
    assert_eq!(runs(), 2, "no test ran");
    assert_eq!(count(&world, "llvm-cov report"), 2, "no report ran");
    // a new binary runs
    write("version", "# two\n");
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "//! moved again\nfn g() {}\n",
    )
    .unwrap();
    assert_eq!(answer(&world, "cover", &[], false).code, 0);
    assert_eq!(runs(), 3);
    // an input no Rust source - the crate's manifest - runs it
    std::fs::write(&a, "[package]\nlinks = \"a\"\n").unwrap();
    assert_eq!(
        answer(&world, "cover", &["rust/a".to_owned()], false).code,
        0
    );
    assert_eq!(runs(), 4);
    // a run with a line no test reaches keeps nothing: asked again, it runs again
    write("version", "# three\n");
    let source = std::fs::canonicalize(root.join("rust/a/src/lib.rs")).unwrap();
    write(
        "lcov",
        &format!("SF:{}\nDA:2,0\nend_of_record\n", source.display()),
    );
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! red\nfn h() {}\n").unwrap();
    assert_eq!(
        answer(&world, "cover", &["rust/a".to_owned()], false).code,
        1
    );
    assert_eq!(
        answer(&world, "cover", &["rust/a".to_owned()], false).code,
        1
    );
    assert_eq!(runs(), 6);
    // a fresh run stands on nothing
    write("lcov", "");
    assert_eq!(
        answer(&world, "cover", &["rust/a".to_owned()], false).code,
        0
    );
    assert_eq!(runs(), 7);
    let fresh = world.map(|w| super::World {
        no_reuse: true,
        ..w
    });
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! fresh\nfn i() {}\n").unwrap();
    assert_eq!(
        answer(&fresh, "cover", &["rust/a".to_owned()], false).code,
        0
    );
    assert_eq!(
        std::fs::read_to_string(fresh.target.join("runs"))
            .unwrap()
            .lines()
            .count(),
        8
    );
}

// A WORKSPACE COVERAGE BUILD HOLDS ONE WIDE SLOT: a group of `L7R_COVER_WIDE_CRATES` crates or more runs in one wide slot, as any
// build - every counted wide slot only under `L7R_COVER_EVERY_SLOT=1` - joined to the token pool (`slot/pool.rs`), a `-j` in its
// words only where `L7R_COVER_JOBS` asks one; a smaller group holds one joined too; `0` turns either count knob off.
#[test]
fn a_workspace_coverage_build_holds_one_wide_slot_at_its_own_jobs() {
    use super::super::cover::{EVERY_SLOT, JOBS, WIDE_CRATES};
    use super::pool::pooled;
    use l7r_os::os_lock::{asked, LOCK_EX, LOCK_NB};
    use std::time::Duration;
    let (root, g, mid, low) = nested_crates();
    // each world's slot files are its own, never opened before: a slot this test binary just let go can read held a moment (a fork
    // elsewhere in it holds a copy of the file until it execs), so on shared files the narrow build, which takes the FIRST free
    // slot, could sign slot 1 under load
    let dirs: Vec<_> = (0..6)
        .map(|i| super::scratch(&format!("rustc-cover-wide-{i}")))
        .collect();
    let with = |dir: &std::path::Path, held: &'static [usize], vars: &[(&str, &str)]| {
        // the fake cargo notes, at the coverage build, which slots stand free: one look at a slot this case holds, and up to 5 s for one it
        // leaves, which may read held a moment while another thread's child starts
        let at = dir.to_path_buf();
        let cargo = move |c: &Call| {
            if c.words[1] != "--no-run" {
                return says(0, "");
            }
            for slot in 0..2 {
                let mut open = std::fs::File::options();
                let file = open.create(true).append(true);
                let file = file.open(at.join(format!("slot-{slot}"))).unwrap();
                let secs = if held.contains(&slot) { 0 } else { 5 };
                let (most, step) = (Duration::from_secs(secs), Duration::from_millis(1));
                if l7r_base::poll::until(most, step, || asked(&file, LOCK_EX | LOCK_NB).unwrap()) {
                    fakes::noted(c.beside, "free", &format!("free-{slot}"));
                }
            }
            fakes::noted(c.beside, "free", "end");
            let pool = if c.var("CARGO_MAKEFLAGS").is_empty() {
                ""
            } else {
                "pool"
            };
            let jobs = format!("{pool}{}\n", c.var("CARGO_BUILD_JOBS"));
            std::fs::write(c.beside.join("jobs"), jobs).unwrap();
            says(0, "")
        };
        let root = root.to_path_buf();
        let vars: Vec<(String, String)> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        let slots = pooled(dir, 2);
        world_of(&root, cargo).map(move |w| super::World {
            root: l7r_text::env::Rooted::with(
                &root,
                &vars
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect::<Vec<_>>(),
            ),
            slots,
            ..w
        })
    };
    let free = |world: &super::World| {
        std::fs::read_to_string(world.target.join("free")).unwrap_or_default()
    };
    let build = |world: &super::World| {
        calls(world)
            .into_iter()
            .find(|c| c.starts_with("test --no-run --lib"))
            .unwrap_or_default()
    };
    let jobs_of = |world: &super::World| {
        std::fs::read_to_string(world.target.join("jobs")).unwrap_or_default()
    };
    // three crates at a threshold of three: one slot held, joined to the pool (no -j of its own); every slot held only with the knob set
    let wide = with(&dirs[0], &[0], &[(WIDE_CRATES, "3")]);
    let _ = uncovered_each(&wide, &[&g, &mid, &low]);
    assert_eq!(free(&wide), "free-1\nend\n", "one wide slot held");
    assert!(build(&wide).ends_with("-p g_low"), "{}", build(&wide));
    assert_eq!(jobs_of(&wide), "pool\n");
    let every = with(&dirs[5], &[0, 1], &[(WIDE_CRATES, "3"), (EVERY_SLOT, "1")]);
    let _ = uncovered_each(&every, &[&g, &mid, &low]);
    assert_eq!(free(&every), "end\n", "both wide slots held");
    assert!(build(&every).ends_with("-p g_low"), "{}", build(&every));
    let jobs = with(&dirs[1], &[0], &[(WIDE_CRATES, "3"), (JOBS, "4")]);
    let _ = uncovered_each(&jobs, &[&g, &mid, &low]);
    assert!(build(&jobs).ends_with("-p g_low -j 4"), "{}", build(&jobs));
    let no_jobs = with(&dirs[2], &[0], &[(WIDE_CRATES, "3"), (JOBS, "0")]);
    let _ = uncovered_each(&no_jobs, &[&g, &mid, &low]);
    assert!(build(&no_jobs).ends_with("-p g_low"), "{}", build(&no_jobs));
    // at the default threshold (ten) three crates are no workspace build: one slot held, joined to the pool
    for narrow in [
        with(&dirs[3], &[0], &[]),
        with(&dirs[4], &[0], &[(WIDE_CRATES, "0")]),
    ] {
        let _ = uncovered_each(&narrow, &[&g, &mid, &low]);
        assert_eq!(free(&narrow), "free-1\nend\n", "one slot held");
        assert!(!build(&narrow).contains(" -j "), "{}", build(&narrow));
        assert_eq!(jobs_of(&narrow), "pool\n");
    }
}

// THE JOINED FAMILIES' ONE COVERAGE BUILD: the families `L7R_COVER_JOINED` names (by default browser, embed, gate, guard and `building_maps`)
// share one cover directory and one cargo call, so a crate two of them build on is compiled once; a family it does not name keeps its own,
// and the knob empty gives every family its own again.
#[test]
fn the_joined_families_the_guard_among_them_build_in_one_call_and_another_apart() {
    use super::super::cover::{cover_dir, JOINED};
    let root = scratch("rustc-cover-joined");
    for name in ["browser", "embed", "guard", "other"] {
        std::fs::create_dir_all(root.join(format!("rust/{name}/src"))).unwrap();
        let manifest = format!("[package]\nname = \"l7r_{name}\"\n");
        std::fs::write(root.join(format!("rust/{name}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{name}/src/lib.rs")), "//! x\n").unwrap();
    }
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let m = |d: &str| root.join(format!("rust/{d}/Cargo.toml"));
    let (browser, embed) = (m("browser"), m("embed"));
    let (guard, other) = (m("guard"), m("other"));
    let builds = |world: &super::World| -> Vec<String> {
        calls(world)
            .into_iter()
            .filter(|c| c.starts_with("test --no-run --lib"))
            .collect()
    };
    let world = world_with(&root, "exit 0");
    let joined = world.target.join("cover-joined");
    assert_eq!(cover_dir(&world, &browser), joined);
    assert_eq!(cover_dir(&world, &embed), joined);
    assert_eq!(cover_dir(&world, &guard), joined);
    assert_eq!(cover_dir(&world, &other), world.target.join("cover-other"));
    let _ = uncovered_each(&world, &[&browser, &embed, &guard, &other]);
    let got = builds(&world);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got.iter()
            .any(|c| c.ends_with("-p l7r_browser -p l7r_embed -p l7r_guard")),
        "{got:?}"
    );
    assert!(
        got.iter()
            .any(|c| c.ends_with("other/Cargo.toml -p l7r_other")),
        "{got:?}"
    );
    let apart = world_with(&root, "exit 0").map(|w| super::World {
        root: l7r_text::env::Rooted::with(&root, &[(JOINED, "")]),
        ..w
    });
    assert_eq!(
        cover_dir(&apart, &browser),
        apart.target.join("cover-browser")
    );
    let _ = uncovered_each(&apart, &[&browser, &embed, &guard, &other]);
    assert_eq!(builds(&apart).len(), 4, "{:?}", builds(&apart));
}
