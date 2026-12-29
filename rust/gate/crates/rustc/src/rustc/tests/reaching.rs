// A changed crate's own tests that reach its change (`reaching.rs`), so that `make builder-checks` need not run every test of each crate
// it is given.

use super::reach::part_of;
use super::*;
use crate::rustc::reaching::TREE;
use crate::Reply;

// A fake cargo whose build names one binary a crate, its library's tests.
fn one_each(c: &fakes::Call) -> Ran {
    if c.opens("check --all-targets") && c.told(&format!("red-{}", c.krate())) {
        return fakes::errs(101, "error[E0425]: not found\n");
    }
    let builds = c.opens("test --no-run");
    let named = fakes::names(c, &format!("{}-lib", c.krate()), "lib");
    fakes::says(0, if builds { &named } else { "" })
}

const LIB_A: &str = "pub mod warm;\n\npub fn held(x: u8) -> bool {\n    x > 1\n}\n\npub fn other() -> u8 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n    fn both(x: u8) -> bool {\n        x > 4\n    }\n\n    #[test]\n    fn holds() {\n        assert!(super::held(2));\n    }\n\n    #[test]\n    fn others() {\n        assert_eq!(super::other(), 1);\n    }\n\n    #[test]\n    fn helped() {\n        assert!(both(5));\n    }\n}\n";

// Crate `a`, its module `warm` with its tests in a file of another name, and `b` built on `a`; committed.
pub(super) fn shape() -> (TempDir, Held<World>) {
    let (root, a, b) = kept_crates();
    std::fs::write(&a, "[package]\nname = \"a\"\n").unwrap();
    std::fs::write(
        &b,
        "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n",
    )
    .unwrap();
    write(&root, "rust/a/src/lib.rs", LIB_A);
    write(&root, "rust/a/src/warm.rs", "pub fn warm() -> u8 {\n    1\n}\n\n#[cfg(test)]\n#[path = \"warm_tests.rs\"]\nmod tests;\n");
    write(
        &root,
        "rust/a/src/warm_tests.rs",
        "#[test]\nfn warms() {\n    assert_eq!(super::warm(), 1);\n}\n",
    );
    write(&root, "rust/b/src/lib.rs", "pub fn own() -> u8 {\n    2\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn through_a() {\n        assert!(a::held(2));\n    }\n\n    #[test]\n    fn owns() {\n        assert_eq!(super::own(), 2);\n    }\n}\n");
    write(&root, "scripts/x.sh", "one\n");
    fakes::commit(&root, "shape");
    let world = fakes::world_of(&root, one_each);
    for c in ["a", "b"] {
        test_binary(&world.target.join(format!("{c}-lib")), c);
    }
    (root, world)
}

fn write(root: &Path, path: &str, text: &str) {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

pub(super) fn edit(root: &Path, path: &str, from: &str, to: &str) {
    let text = std::fs::read_to_string(root.join(path)).unwrap();
    assert!(text.contains(from), "{from}");
    write(root, path, &text.replacen(from, to, 1));
}

// `test --reaching` over `named` as the command line runs it; the reply, each test binary's run with its filters, and the crates
// compiled alone.
fn reaching(root: &Path, world: &World, named: &str) -> (Reply, Vec<String>, usize) {
    after(root, world, named, None)
}

// The same, waiting on the answer the file `on` holds of the checks beside it (`--after`).
fn after(
    root: &Path,
    world: &World,
    named: &str,
    on: Option<&Path>,
) -> (Reply, Vec<String>, usize) {
    let wrote = world.target.join("wrote").display().to_string();
    let read = std::fs::read_to_string(world.target.join("read")).unwrap_or_default();
    let vars = [("KARO_CHECKS_WROTE", wrote.as_str()), (TREE, read.as_str())];
    let here = || World {
        cargo: world.cargo.clone(),
        path_dir: world.path_dir.clone(),
        make: "builder-checks".to_owned(),
        target: world.target.clone(),
        no_reuse: world.no_reuse,
        root: karo_text::env::Rooted::with(root, &vars),
        ..part_of(root)(Vec::new())
    };
    let before = calls(world).len();
    let taker = super::runlock::taker(std::process::id().into(), 60_000);
    let mut args = own(&["test", "--reaching", "--crate", named]);
    args.extend(
        on.map(|at| ["--after".to_owned(), at.display().to_string()])
            .into_iter()
            .flatten(),
    );
    let done = crate::rustc::checks(&args, "test", &here, &taker);
    let made = calls(world).split_off(before);
    let mut exes: Vec<String> = made
        .iter()
        .filter_map(|c| c.strip_prefix("exe "))
        .map(|c| c.replace(" -Z unstable-options --report-time", ""))
        .collect();
    exes.sort();
    let compiled = made.iter().filter(|c| c.starts_with("check ")).count();
    (done, exes, compiled)
}

// The binaries run on `a` alone, the reply green.
fn on_a(root: &Path, world: &World) -> Vec<String> {
    let (done, exes, _) = reaching(root, world, "rust/a");
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    exes
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_function_runs_the_tests_that_reach_it_alone() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let (done, exes, compiled) = reaching(&root, &world, "rust/a");
    assert_eq!((done.code, compiled), (0, 0), "{}", done.stderr);
    assert_eq!(exes, ["a-lib tests::holds"]);
    assert!(done.stdout.starts_with("rust-checks: test over the 1 crate(s) named, their own tests reaching what changed since the tree's own start, else develop's merge base (489 T80, 490 T43): held\nrust-checks: test on rust/a: 1 of 4 test(s) reach the change or read the tree - tests::holds\n"), "{}", done.stdout);
    assert!(!done.stdout.contains("NOT kept"), "{}", done.stdout);
}

// Would catch a module taken past its number by a builder's change and let through, because the run counts the tests that the change reaches
// and no other, so that promotion is the first to see it.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_module_past_its_number_is_refused_in_the_run_of_the_tests_a_change_reaches() {
    let (root, world) = shape();
    crate::rustc::git_starts::tests::five(&world.root);
    // `beside` tests of the module stand with the one the change reaches, the first `on_git` of them on the real git, as it is
    let run = |(from, to): (&str, &str), beside: usize, on_git: usize| {
        let lib = world.target.join("a-lib");
        // the program's worker then asks git of the change: this thread's repository is its too
        let repository = karo_os::testkit::git::sharing();
        fakes::binary(&lib, &format!("{beside} {on_git}"), move |c| {
            repository();
            if c.opens("--list") {
                let rest: String = (0..beside)
                    .map(|n| format!("tests::t{n}: test\n"))
                    .collect();
                return fakes::says(0, &format!("tests::holds: test\n{rest}"));
            }
            let starts = |t: &&String| {
                let n = t.strip_prefix("tests::t").and_then(|n| n.parse().ok());
                *t == "tests::holds" || n.is_some_and(|n: usize| n < on_git)
            };
            let told: String = c
                .words
                .iter()
                .filter(starts)
                .map(|t| format!("{t}\n"))
                .collect();
            let at = Path::new(c.var(crate::rustc::git_starts::TO));
            let before = std::fs::read_to_string(at).unwrap_or_default();
            std::fs::write(at, before + &told).unwrap();
            fakes::says(
                0,
                "test tests::holds ... ok <0.001s>\ntest result: ok. 1 passed\n",
            )
        });
        edit(&root, "rust/a/src/lib.rs", from, to);
        let (done, exes, _) = reaching(&root, &world, "rust/a");
        (done.code, done.stderr, exes)
    };
    let picked = "a-lib tests::holds";
    let few = run(("x > 1", "x > 0"), 4, 4);
    assert_eq!(
        (few.0, few.2),
        (0, own(&["a-lib --list", picked])),
        "{}",
        few.1
    );
    let whole = "a-lib tests::t0 tests::t1 tests::t2 tests::t3 tests::t4 --exact";
    let all = own(&["a-lib --list", picked, whole]);
    let in_memory = run(("x > 0", "x > 2"), 5, 4);
    assert_eq!((in_memory.0, &in_memory.2), (0, &all), "{}", in_memory.1);
    let past = run(("x > 2", "x > 3"), 5, 5);
    assert_eq!((past.0, &past.2), (1, &all));
    let said = "rust/a: 6 tests of `tests` start the real git, 5 may";
    assert!(past.1.contains(said), "{}", past.1);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_test_runs_and_a_changed_helper_runs_the_tests_that_call_it() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 4", "x > 3");
    assert_eq!(on_a(&root, &world), ["a-lib tests::helped"]);
    edit(&root, "rust/a/src/lib.rs", "other(), 1", "other(), 1 + 0");
    assert_eq!(on_a(&root, &world), ["a-lib tests::helped tests::others"]);
}

// Two sets of a crate, one naming a static of the module `sets` and one calling `other`, each met by its test through a function
// alone. Catches a changed item, or a changed function, no test of the crate is run for because only another item names it (repair
// r713: a pattern left `WARM`, `REST` names `WARM`, and the test of the function naming `REST` was not picked).
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_item_runs_the_tests_that_meet_it_through_another_item() {
    let (root, world) = shape();
    write(
        &root,
        "rust/a/src/sets.rs",
        "pub(super) static WARM: [u8; 2] = [\n    1,\n    2,\n];\n",
    );
    let items = "mod sets;\n\nstatic REST: [&[u8]; 1] = [\n    &sets::WARM,\n];\nstatic ALL: &[&[u8]] = &REST;\nstatic ONCE: LazyLock<u8> = LazyLock::new(|| {\n    other()\n});\nconst _: () = assert!(sets::WARM.len() == 2);\n\nfn all() -> usize {\n    ALL.len()\n}\n\nfn once() -> u8 {\n    let _ = 0;\n    *ONCE\n}\n\npub fn held(";
    edit(&root, "rust/a/src/lib.rs", "pub fn held(", items);
    edit(&root, "rust/a/src/lib.rs", "    #[test]\n    fn others", "    #[test]\n    fn meets_all() {\n        assert_eq!(super::all(), 1);\n    }\n\n    #[test]\n    fn meets_once() {\n        assert_eq!(super::once(), 1);\n    }\n\n    #[test]\n    fn others");
    fakes::commit(&root, "sets");
    edit(&root, "rust/a/src/sets.rs", "    2,", "    3,");
    assert_eq!(on_a(&root, &world), ["a-lib tests::meets_all"]);
    edit(&root, "rust/a/src/sets.rs", "    3,", "    2,");
    edit(
        &root,
        "rust/a/src/lib.rs",
        "u8 {\n    1\n}",
        "u8 {\n    2 - 1\n}",
    );
    assert_eq!(
        on_a(&root, &world),
        ["a-lib tests::meets_once tests::others"]
    );
}

// Tests kept in a file that a `#[path]` names: libtest knows them by their module, never by the file.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_test_file_a_path_names_is_its_module_s() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/warm.rs", "    1\n", "    1 + 0\n");
    assert_eq!(on_a(&root, &world), ["a-lib warm::tests::warms"]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_change_no_test_reaches_is_compiled_and_runs_none() {
    let (root, world) = shape();
    let lib = format!("use std::fmt as _;\n{LIB_A}");
    write(&root, "rust/a/src/lib.rs", &lib);
    let (done, exes, compiled) = reaching(&root, &world, "rust/a");
    assert_eq!((done.code, compiled), (0, 1), "{}", done.stderr);
    assert!(exes.is_empty(), "{exes:?}");
    assert!(done.stdout.contains("(489 T80, 490 T43): nothing a test can see\nrust-checks: test on rust/a: none of its 4 test(s) reaches the change, so it is compiled alone\n"), "{}", done.stdout);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_file_no_test_can_be_followed_from_runs_the_crate_whole() {
    for (path, text) in [
        (
            "rust/a/Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2021\"\n",
        ),
        ("rust/a/build.rs", "fn main() {}\n"),
        ("rust/a/src/data.txt", "x\n"),
        ("rust/Cargo.lock", "x\n"),
    ] {
        let (root, world) = shape();
        write(&root, path, text);
        let (done, exes, _) = reaching(&root, &world, "rust/a");
        assert_eq!((done.code, exes), (0, own(&["a-lib"])), "{path}");
        assert!(
            done.stdout
                .contains("rust-checks: test on rust/a: whole - a file of"),
            "{path}: {}",
            done.stdout
        );
    }
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_change_the_scan_cannot_follow_runs_the_crate_whole() {
    // an integration test is no function of `src/`
    let (root, world) = shape();
    write(&root, "rust/a/tests/it.rs", "#[test]\nfn it() {}\n");
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    assert_eq!(on_a(&root, &world), ["a-lib"]);
    // a line no rule names
    let (root, world) = shape();
    edit(
        &root,
        "rust/a/src/lib.rs",
        "pub mod warm;\n",
        "pub mod warm;\nstd::thread_local!();\n",
    );
    let (done, exes, _) = reaching(&root, &world, "rust/a");
    assert_eq!(exes, ["a-lib"]);
    assert!(done.stdout.starts_with("rust-checks: test over the 1 crate(s) named, whole (489 T80): rust/a/src/lib.rs:2 changed outside every function and item, so what it reaches cannot be told\n"), "{}", done.stdout);
    // every test reached: the crate's own whole run, its green kept as the crate's
    let (root, world) = shape();
    edit(&root, "rust/b/src/lib.rs", "    2\n", "    1 + 1\n");
    edit(&root, "rust/b/src/lib.rs", "held(2)", "held(3)");
    let (done, exes, _) = reaching(&root, &world, "rust/b");
    assert_eq!((done.code, exes), (0, own(&["b-lib"])));
    assert!(root.join(".git/rust-checks/test-b").exists());
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn outside_a_repository_every_crate_runs_whole() {
    let (root, ..) = two_crates();
    let _none = fakes::outside();
    let world = world_with(&root, "exit 0");
    let (done, _, _) = reaching(&root, &world, "rust/a");
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.starts_with("rust-checks: test over the 1 crate(s) named, whole (489 T80): no commit to take the change from\n"), "{}", done.stdout);
}

// Catches a compile left out of the tests' run, or its red: the crate no test reaches is compiled beside the other's tests, once.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_crate_with_no_test_to_run_is_compiled_beside_the_others_tests() {
    let shaped = || {
        let (root, world) = shape();
        edit(&root, "rust/b/src/lib.rs", "    2\n", "    1 + 1\n");
        let lib = format!("use std::fmt as _;\n{LIB_A}");
        write(&root, "rust/a/src/lib.rs", &lib);
        (root, world)
    };
    let (root, world) = shaped();
    let (done, exes, compiled) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((done.code, compiled), (0, 1), "{}", done.stderr);
    assert_eq!(exes, ["b-lib tests::owns"]);
    let ends = "rust-checks: test clean on 1 crate(s)\nrust-checks: check clean on 1 crate(s)\n";
    assert!(done.stdout.ends_with(ends), "{}", done.stdout);
    let (_, exes, compiled) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((exes.len(), compiled), (0, 0));
    let (root, world) = shaped();
    std::fs::write(world.target.join("red-a"), "").unwrap();
    let (done, exes, _) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((done.code, exes.len()), (1, 1));
    let why = done.stderr;
    assert!(why.contains("check FAILED on rust/a\n"), "{why}");
    assert!(
        why.contains("E0425") && !why.contains("FAILED on rust/b"),
        "{why}"
    );
}

// Two crates named run in one run, each its own tests; one named whose dependency changed, named or not, is reached through it.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_changed_dependency_reaches_the_named_crate_s_tests() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let (done, exes, _) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(exes, ["a-lib tests::holds", "b-lib tests::through_a"]);
    // `b`'s own filters are its key's, so its green stands in a run of it alone
    let (_, exes, _) = reaching(&root, &world, "rust/b");
    assert!(exes.is_empty(), "{exes:?}");
    edit(&root, "rust/a/src/lib.rs", "x > 0", "x > 1 - 1");
    let (_, exes, _) = reaching(&root, &world, "rust/b");
    assert_eq!(exes, ["b-lib tests::through_a"]);
    // its data file can be followed into neither
    write(&root, "rust/a/src/data.txt", "x\n");
    let (_, exes, _) = reaching(&root, &world, "rust/b");
    assert_eq!(exes, ["b-lib"]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_declared_reader_always_runs_and_a_moved_read_with_no_reader_named_runs_the_crate() {
    let (root, world) = shape();
    let reads = "[package]\nname = \"a\"\n[package.metadata.karo]\nreads = [\"scripts/\"]\n";
    write(
        &root,
        "rust/a/Cargo.toml",
        &format!("{reads}readers = [\"warm::\"]\n"),
    );
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    write(&root, "scripts/x.sh", "two\n");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds warm::"]);
    write(&root, "rust/a/Cargo.toml", reads);
    write(&root, "scripts/x.sh", "one\n");
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 0", "x > 1");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds"]);
    write(&root, "scripts/x.sh", "two\n");
    assert_eq!(on_a(&root, &world), ["a-lib"]);
}

#[test]
fn a_red_test_fails_the_run_and_a_bare_or_unknown_name_is_read_as_any_run_s() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let (done, exes, _) = reaching(&root, &world, "a");
    assert_eq!((done.code, exes), (0, own(&["a-lib tests::holds"])));
    assert!(
        done.stdout
            .starts_with("rust-checks: --crate a is rust/a\n"),
        "{}",
        done.stdout
    );
    let (done, ..) = reaching(&root, &world, "nosuch");
    assert_eq!(done.code, 2);
    let why = done.stderr;
    assert!(why.contains("--crate nosuch names no crate"), "{why}");
    edit(&root, "rust/a/src/lib.rs", "x > 0", "x > 3");
    fakes::binary(&world.target.join("a-lib"), "red", |_| fakes::says(101, ""));
    let (done, ..) = reaching(&root, &world, "rust/a");
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("test FAILED on rust/a"),
        "{}",
        done.stderr
    );
    assert_eq!(parse(&own(&["lint", "--reaching"])), None);
}

// An attribute of several lines between `#[test]` and the function does not hide the test from the scan.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_test_under_an_attribute_of_several_lines_is_a_test() {
    let (root, world) = shape();
    let attribute =
        "    #[expect(\n        clippy::too_many_lines,\n        reason = \"one; walk }\"\n    )]\n";
    let long = format!("{attribute}    fn holds()");
    edit(&root, "rust/a/src/lib.rs", "    fn holds()", &long);
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds"]);
}

// `rust/guard` and `checks` read the coverage build's cfg, which keeps their green from the coverage run's word, not a selection.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_crate_reading_the_coverage_cfg_is_selected_and_one_whose_binary_holds_a_test_runs_whole() {
    let (root, world) = shape();
    let lib = "#[cfg(not(coverage))]\npub fn plain() {}\n";
    edit(
        &root,
        "rust/a/src/lib.rs",
        "pub mod warm;\n",
        &format!("pub mod warm;\n{lib}"),
    );
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds"]);
    write(
        &root,
        "rust/a/src/main.rs",
        "fn main() {}\n\n#[test]\nfn it() {}\n",
    );
    fakes::commit(&root, "shape");
    edit(&root, "rust/a/src/lib.rs", "x > 0", "x > 3");
    let (done, exes, _) = reaching(&root, &world, "rust/a");
    assert_eq!(exes, ["a-lib"]);
    assert!(
        done.stdout
            .contains("rust/a: whole - it holds tests outside its library's\n"),
        "{}",
        done.stdout
    );
}

// Catches a compile begun before the checks beside it answered, or after a red of theirs: only `go` and `go again` go on, and an
// answer that is empty, unknown or cannot be read runs nothing.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_run_beside_the_quick_checks_goes_on_at_their_word_alone() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let answer = world.target.join("answer");
    for red in [Some(""), Some("no"), None] {
        let _ = std::fs::remove_file(&answer);
        if let Some(said) = red {
            std::fs::write(&answer, said).unwrap();
        }
        let before = calls(&world).len();
        let (done, exes, _) = after(&root, &world, "rust/a", Some(&answer));
        assert_eq!((done.code, exes.len()), (1, 0), "{red:?}");
        assert_eq!((done.stdout.as_str(), done.stderr.as_str()), ("", ""));
        let made = calls(&world).split_off(before);
        assert!(!made.iter().any(|c| c.contains("--no-run")), "{made:?}");
    }
    std::fs::write(&answer, "go\n").unwrap();
    let (done, exes, _) = after(&root, &world, "rust/a", Some(&answer));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(exes, ["a-lib tests::holds"]);
}

// Catches a pick that asks git of the disk though the checks beside it handed on what they read, and one that keeps to that reading after a
// file of its crates was written.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn the_first_pick_is_of_the_tree_handed_on_and_a_second_of_the_disk() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    fakes::git(&root, &["add", "-A"]);
    let tree = crate::plan::git_line(&root, &["write-tree"]);
    fakes::git(&root, &["reset", "-q"]);
    std::fs::write(
        world.target.join("read"),
        format!("{tree} {}", root.display()),
    )
    .unwrap();
    edit(&root, "rust/a/src/lib.rs", "    1\n", "    2 - 1\n");
    let answer = world.target.join("answer");
    std::fs::write(&answer, "go\n").unwrap();
    let (_, exes, _) = after(&root, &world, "rust/a", Some(&answer));
    assert_eq!(exes, ["a-lib tests::holds"]);
    std::fs::write(&answer, "go again\n").unwrap();
    let (_, exes, _) = after(&root, &world, "rust/a", Some(&answer));
    assert_eq!(exes, ["a-lib tests::holds tests::others"]);
}

// Catches a green kept for the code on the disk where the tests were picked by a reading of the tree made before an edit: the next run
// would take that edit for tested.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_green_picked_before_an_edit_does_not_stand_for_it() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let handed = || {
        fakes::git(&root, &["add", "-A"]);
        let tree = crate::plan::git_line(&root, &["write-tree"]);
        fakes::git(&root, &["reset", "-q"]);
        let read = format!("{tree} {}", root.display());
        std::fs::write(world.target.join("read"), read).unwrap();
    };
    handed();
    edit(&root, "rust/a/src/lib.rs", "    1\n", "    2 - 1\n");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds"]);
    handed();
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds tests::others"]);
    let (done, exes, _) = reaching(&root, &world, "rust/a");
    assert!(done.stdout.contains(UNPICKED), "{}", done.stdout);
    assert!(exes.is_empty(), "{exes:?}");
}

const UNPICKED: &str = "rust-checks: no test picked, and nothing built";

// Catches the crates' sources scanned, or anything built, though nothing they read moved since their green (S2898: a run over documents
// alone picked twice); a crate that moved passed over with one that did not, or the other picked beside it; and a green of a
// compile alone lost.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_crate_whose_green_stands_is_not_picked_for() {
    let (root, world) = shape();
    edit(
        &root,
        "rust/a/src/lib.rs",
        "pub mod",
        "use std::fmt as _;\npub mod",
    );
    edit(&root, "rust/b/src/lib.rs", "    2\n", "    1 + 1\n");
    let (done, exes, compiled) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((done.code, compiled), (0, 1), "{}", done.stderr);
    assert_eq!(exes, ["b-lib tests::owns"]);
    write(&root, "docs/x.md", "words\n");
    let (done, exes, compiled) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((done.code, exes.len(), compiled), (0, 0, 0));
    let said = done.stdout;
    assert!(said.contains(UNPICKED), "{said}");
    for c in ["a", "b"] {
        assert!(
            said.contains(&format!(
                "test unchanged on rust/{c} - its last green result stands (kept 2"
            )),
            "{said}"
        );
    }
    edit(&root, "rust/b/src/lib.rs", "1 + 1", "3 - 1");
    let (done, exes, compiled) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!((done.code, compiled), (0, 0), "{}", done.stderr);
    assert_eq!(exes, ["b-lib tests::owns"]);
    let said = done.stdout;
    assert!(said.contains("over the 1 crate(s) named"), "{said}");
    assert!(said.contains("test unchanged on rust/a"), "{said}");
    assert!(!said.contains("test on rust/a:"), "{said}");
}

// Catches a green that stands for a change taken from another commit, after a red, or in a fresh run; and a whole green asked for again.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_green_stands_for_its_own_change_alone_and_a_red_or_a_fresh_run_on_none() {
    let (root, mut world) = shape();
    let unpicked = |world: &World| {
        let said = reaching(&root, world, "rust/a").0.stdout;
        said.contains(UNPICKED)
    };
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    assert_eq!((unpicked(&world), unpicked(&world)), (false, true));
    world.no_reuse = true;
    assert!(!unpicked(&world));
    world.no_reuse = false;
    fakes::commit(&root, "the change's own start moves");
    assert!(!unpicked(&world));
    // every test: a green of the crate, of whatever change
    write(&root, "rust/a/src/data.txt", "x\n");
    assert_eq!((unpicked(&world), unpicked(&world)), (false, true));
    fakes::commit(&root, "and again");
    assert!(unpicked(&world));
    edit(&root, "rust/a/src/lib.rs", "x > 0", "x > 3");
    fakes::binary(&world.target.join("a-lib"), "red", |_| fakes::says(101, ""));
    assert_eq!((unpicked(&world), unpicked(&world)), (false, false));
}

// Three readings of the pick each had git look at every file of the tree (S2366).
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_pick_looks_at_the_tree_once() {
    let (root, world) = shape();
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let answer = world.target.join("answer");
    std::fs::write(&answer, "red\n").unwrap();
    karo_base::untracked::scans();
    let (said, _, _) = after(&root, &world, "rust/a", Some(&answer));
    assert_eq!((said.code, karo_base::untracked::scans()), (1, 1));
}

// The binaries run where `a` is edited a second time between the run's first pick and the `go again` of the checks beside it, which name
// `wrote` as the files they wrote. The answer is a pipe, so only a second reading can pick the test of that edit.
fn again(wrote: Option<&str>) -> Vec<String> {
    again_in(shape(), wrote, "rust/a")
}

// The same, of the crate `named` of `shape`'s tree.
fn again_in(
    (root, world): (TempDir, Held<World>),
    wrote: Option<&str>,
    named: &str,
) -> Vec<String> {
    if let Some(wrote) = wrote {
        std::fs::write(world.target.join("wrote"), wrote).unwrap();
    }
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let answer = world.target.join("answer");
    let made = std::process::Command::new("mkfifo").arg(&answer).status();
    assert!(made.unwrap().success());
    let top: &Path = &root;
    let (done, exes, _) = std::thread::scope(|s| {
        s.spawn(|| {
            // the open returns once the run has made its first pick and reads the pipe
            let mut pipe = std::fs::OpenOptions::new()
                .write(true)
                .open(&answer)
                .unwrap();
            edit(top, "rust/a/src/lib.rs", "    1\n", "    2 - 1\n");
            edit(top, "rust/b/src/lib.rs", "    2\n", "    1 + 1\n");
            std::io::Write::write_all(&mut pipe, b"go again\n").unwrap();
        });
        after(&root, &world, named, Some(&answer))
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    exes
}

// Catches a run that tests what it read before the checks beside it wrote a file, and one that reads the tree a second time for a file no
// crate it tests has for an input (S2286).
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn the_tree_is_read_again_where_the_checks_beside_it_wrote_a_file_it_reads() {
    let both = ["a-lib tests::holds tests::others"];
    assert_eq!(again(None), both);
    assert_eq!(again(Some("docs/x.json\nrust/a/src/lib.rs\n")), both);
    assert_eq!(again(Some("docs/x.json\n")), ["a-lib tests::holds"]);
}

// Catches the tests of `b` picked twice for a file that only the tests of `a`, which `b` is built on, declare they read (S2898).
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_file_only_the_tests_of_a_crate_built_from_read_leaves_the_pick() {
    let reads = |c: &str| {
        let (root, world) = shape();
        let at = root.join(format!("rust/{c}/Cargo.toml"));
        let text = std::fs::read_to_string(&at).unwrap();
        std::fs::write(&at, text + "[package.metadata.karo]\nreads = [\"docs/\"]\n").unwrap();
        fakes::commit(&root, "reads");
        again_in((root, world), Some("docs/x.json\n"), "rust/b")
    };
    assert_eq!(reads("a"), ["b-lib tests::through_a"]);
    assert_eq!(reads("b"), ["b-lib"]);
}

// Catches S2340's fault let through: a new tests file that no line names, in a crate none of whose tests reaches the change, so that it
// was compiled alone and passed. The other tests ran, or something was built, before it was said.
// Asserts COVERAGE_FLOOR_FULL.every_file_named.
#[test]
fn a_file_no_mod_line_names_is_refused_before_anything_is_built() {
    let (root, world) = shape();
    write(&root, "rust/b/src/own/tests.rs", "#[test]\nfn it() {}\n");
    // with a crate that has tests to run, and alone
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    for named in ["rust/a rust/b", "rust/b"] {
        let (done, exes, compiled) = reaching(&root, &world, named);
        assert_eq!((done.code, exes.len(), compiled), (1, 0, 0), "{named}");
        assert!(done.stderr.contains("so nothing compiles them and no test in them runs:\n  rust/b/src/own/tests.rs\n  fix: "), "{}", done.stderr);
    }
    assert!(super::super::unwired::refused(
        &world,
        "lint",
        [root.join("rust/b/Cargo.toml")].iter()
    )
    .is_none());
    edit(
        &root,
        "rust/b/src/lib.rs",
        "pub fn own",
        "mod own {\n    mod tests;\n}\n\npub fn own",
    );
    assert_eq!(reaching(&root, &world, "rust/b").0.code, 0);
}

// S2443's fault: `b` runs `a`'s test file as its own by a `#[path]` on an inline module. An edit of it runs that test in each of them,
// under the name it bears there, and a crate built on `b` compiles alone. Would catch the crate that loads the file, or one above it,
// run whole for it, and the file `b` compiles in by an `include!` followed as a module is.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_test_file_two_crates_load_runs_its_tests_alone_in_each() {
    let (root, world) = shape();
    let a = format!("{LIB_A}\n#[cfg(test)]\nmod run {{\n    mod deep;\n}}\n");
    write(&root, "rust/a/src/lib.rs", &a);
    let test = "#[test]\nfn far() {\n    assert_eq!(1, 1);\n}\n";
    write(&root, "rust/a/src/run/deep.rs", test);
    write(&root, "rust/a/part.rs", "");
    let b = std::fs::read_to_string(root.join("rust/b/src/lib.rs")).unwrap();
    let loads = "\n#[cfg(test)]\n#[path = \"../../a/src/run\"]\nmod whole {\n    mod deep;\n}\ninclude!(\"../../a/part.rs\");\n";
    write(&root, "rust/b/src/lib.rs", &(b + loads));
    let c = "[package]\nname = \"c\"\n[dependencies]\nb = { path = \"../b\" }\n";
    write(&root, "rust/c/Cargo.toml", c);
    write(&root, "rust/c/src/lib.rs", "#[test]\nfn mine() {}\n");
    test_binary(&world.target.join("c-lib"), "c");
    fakes::commit(&root, "two crates load one file");
    edit(&root, "rust/a/src/run/deep.rs", "1, 1", "2, 2");
    let (done, exes, compiled) = reaching(&root, &world, "rust/a rust/b rust/c");
    assert_eq!((done.code, compiled), (0, 1), "{}", done.stderr);
    assert_eq!(exes, ["a-lib run::deep::far", "b-lib whole::deep::far"]);
    let alone = reaching(&root, &world, "rust/b");
    assert_eq!(alone.1, Vec::<String>::new(), "its green stands");
    // `a` stands, and its file is followed into `b` all the same
    edit(&root, "rust/a/src/run/deep.rs", "2, 2", "3, 3");
    assert_eq!(on_a(&root, &world), ["a-lib run::deep::far"]);
    let (_, exes, _) = reaching(&root, &world, "rust/a rust/b");
    assert_eq!(exes, ["b-lib whole::deep::far"]);
    // a file compiled in and no module is no line a test can be followed from
    write(&root, "rust/a/part.rs", "// x\nfn part() {}\n");
    let (done, ..) = reaching(&root, &world, "rust/b");
    assert!(
        done.stdout.contains("rust/b: whole - a file of it"),
        "{}",
        done.stdout
    );
}

// Catches a crate compiled or a test run for a change of comments alone; one that passes though the checks beside
// it were red; and code beside the comments let through.
// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn a_change_of_comments_alone_builds_and_tests_nothing() {
    let (root, world) = shape();
    fakes::git(&root, &["branch", "-f", "develop"]);
    edit(
        &root,
        "rust/a/src/lib.rs",
        "pub fn held",
        "// why\npub fn held",
    );
    write(&root, "notes.md", "words\n");
    let answer = world.target.join("answer");
    for (said, code) in [("go\n", 0), ("go again\n", 0), ("red\n", 1)] {
        std::fs::write(&answer, said).unwrap();
        let before = calls(&world).len();
        let (done, _, _) = after(&root, &world, "rust/a", Some(&answer));
        assert_eq!(done.code, code, "{said}{}", done.stderr);
        assert_eq!(
            done.stdout.contains("nothing is built or tested here"),
            code == 0
        );
        let made = calls(&world).split_off(before);
        assert!(
            !made
                .iter()
                .any(|c| c.starts_with("check ") || c.starts_with("test ")),
            "{made:?}"
        );
    }
    edit(&root, "rust/a/src/lib.rs", "x > 1", "x > 0");
    assert_eq!(on_a(&root, &world), ["a-lib tests::holds"]);
}

// Catches a light tree's change of code compiled there, since the run is let past the tree's own refusal to read the change first.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn a_light_tree_s_change_of_code_is_refused_unbuilt() {
    let (root, world) = shape();
    let light = root.join("light1");
    fakes::git(&root, &["clone", "-q", ".", "light1"]);
    fakes::git(&light, &["branch", "-f", "develop"]);
    edit(&light, "rust/a/src/lib.rs", "x > 1", "x > 0");
    let before = calls(&world).len();
    let (done, _, compiled) = reaching(&light, &world, "rust/a");
    assert_eq!((done.code, compiled), (2, 0));
    assert!(done.stderr.contains("is a light tree"), "{}", done.stderr);
    assert_eq!(calls(&world).len(), before);
}
