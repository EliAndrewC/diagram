// The crate checks, over a fake cargo.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::cover::{cover_dir, uncovered_each};
use super::kept::{declared_readers, unnamed_readers};
use super::{
    answer, check, content_ids, dead_public, dispatch, features_but, kept_reads, lcov_missed, own,
    parse, relative, run, tail, undeclared, verdict_key, Reads, World,
};
use crate::checks::scratch;
use crate::rustc::run::Ran;
use karo_os::tempdir::{Held, TempDir};

mod across;
mod again;
mod alive;
mod alone;
mod alone_units;
mod asleep;
mod assertline;
mod borrow;
mod built_first;
mod cache_servers;
mod ceiling;
mod changed;
mod comments;
mod compiled;
mod cover;
mod critical;
mod critical_repair;
mod critical_wait;
mod dead_across;
mod drain;
mod failed;
pub(super) mod fakes;
mod first;
mod fmtfile;
mod fn_length;
mod fn_split;
mod given_back;
mod held_crates;
mod hold_mark;
mod hung;
mod joined;
mod kept;
mod left;
mod lend;
mod light;
mod lint;
mod lint_fix;
mod lint_joined;
mod lint_rewrite;
mod lint_undo;
mod lint_wide;
mod named;
mod nice;
mod ninth;
mod only;
mod operations;
mod orphan;
mod outside;
mod overflow;
mod own_writes;
mod part;
mod phases;
mod pool;
mod procs;
mod reach;
mod reaching;
mod readers;
mod room;
mod runlock;
mod same_code;
mod shared;
mod side;
mod slot;
mod specs;
mod spent;
mod stale;
mod standing;
mod start;
mod stay;
mod stood;
mod target_lock;
mod test_only;
mod ticket;
mod times;
mod tmpfs;
mod twice;
mod under_load;

// `dirname` and `basename` as the shell's own functions: as programs, each start costs about a millisecond, several in a fake call
// and a dozen fake calls in a test.
const SHELL_NAMES: &str = "dirname() { case \"$1\" in */*) printf '%s\\n' \"${1%/*}\";; *) echo .;; esac; }\nbasename() { printf '%s\\n' \"${1##*/}\"; }\n";

// The fake cargo, its words noted in `calls`: run by `sh` and not by `env bash`, which starts two programs where this starts one.
fn fake_cargo(dir: &Path, body: &str) -> String {
    let path = dir.join("cargo");
    crate::write_executable(
        &path,
        &format!(
            "#!/bin/sh\n{SHELL_NAMES}echo \"$@\" >> \"{}/calls\"\n{body}\n",
            dir.display()
        ),
    );
    path.display().to_string()
}

// A world whose fake cargo runs `body`; the commonest ones, which say nothing (`exit <n>`), are answered with no script started.
fn world_with(root: &Path, body: &str) -> Held<World> {
    let code = body.strip_prefix("exit ").and_then(|n| n.parse().ok());
    if let Some(code) = code {
        return fakes::world_of(root, move |_| fakes::says(code, ""));
    }
    let target = scratch("rustc-target");
    let cargo = fake_cargo(&target, body);
    let world = world_at(root, &target, cargo);
    target.hold(world)
}

// A world of `root` that builds in `target` with `cargo`.
fn world_at(root: &Path, target: &Path, cargo: String) -> World {
    World {
        root: karo_text::env::Rooted::with(root, &[]),
        cargo,
        path_dir: target.to_path_buf(),
        target_override: None,
        no_reuse: false,
        hamlet_features: String::new(),
        hamlet_bin: "hamlet".to_owned(),
        hamlet_dev: false,
        hamlet_args: String::new(),
        hamlet_spec: "spec.json".to_owned(),
        cover_work: None,
        make: "static".to_owned(),
        unsaid: super::phase::UNSAID,
        began: karo_event_log::guards::event_log_hooks::began(),
        at_once: Box::new(|_| ()),
        slots: super::slot::Slots::off(),
        small: super::slot::Slots::off(),
        critical: super::slot::Slots::off(),
        target: target.to_path_buf(),
        only: Vec::new(),
        each: BTreeMap::new(),
        beside: Vec::new(),
        stay: crate::rustc::slot::stay::Stay::default(),
        together: crate::rustc::kept::twice::Together::default(),
        own: None,
        cover_next: false,
        read: None,
        tmpfs: super::tmpfs::Tmpfs::off(),
        shared: super::shared::Shared::default(),
    }
}

// One crate's coverage run: its lines no test reaches.
fn uncovered(world: &World, manifest: &Path) -> BTreeMap<String, Vec<u32>> {
    let m = manifest.to_path_buf();
    uncovered_each(world, &[&m])
        .0
        .remove(&m)
        .unwrap_or_default()
}

// A stand-in test binary at `at`: it notes its run in the fake cargo's `calls` as `exe <name>` and passes; `tag` makes another binary.
fn test_binary(at: &Path, tag: &str) {
    fakes::binary(at, tag, |_| fakes::says(0, "test result: ok. 1 passed\n"));
}

fn calls(world: &World) -> Vec<String> {
    std::fs::read_to_string(world.target.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn two_crates() -> (TempDir, PathBuf, PathBuf) {
    let root = scratch("rustc");
    fakes::bare(&root);
    for name in ["a", "b"] {
        std::fs::create_dir_all(root.join(format!("rust/{name}/src"))).unwrap();
        std::fs::write(root.join(format!("rust/{name}/Cargo.toml")), "[package]\n").unwrap();
        std::fs::write(root.join(format!("rust/{name}/src/lib.rs")), "//! x\n").unwrap();
    }
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let (a, b) = (
        root.join("rust/a/Cargo.toml"),
        root.join("rust/b/Cargo.toml"),
    );
    (root, a, b)
}

fn ids(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

const BASE: [(&str, &str); 5] = [
    ("rust/a/src/l.rs", "1"),
    ("rust/b/src/l.rs", "2"),
    ("rust/Cargo.lock", "3"),
    ("scripts/x.py", "4"),
    ("Makefile", "5"),
];

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn the_one_reader_counts_a_closure_never_called_on_a_line_that_runs() {
    let text = "SF:/c/src/lib.rs\nFN:3,f\nFN:3,f_closure\nFNDA:4,f\nFNDA:0,f_closure\nDA:3,4\nDA:5,0\nDA:6,2\nend_of_record\nSF:/c/src/b.rs\nFN:1,g\nFNDA:1,g\nDA:1,1\nend_of_record\n";
    assert_eq!(
        lcov_missed(text),
        BTreeMap::from([("/c/src/lib.rs".to_owned(), vec![3, 5])])
    );
    let twice = "SF:/c/src/lib.rs\nFN:7,_RNvCsAAA_3lib1h\nFN:7,_RNvCsBBB_3lib1h\nFNDA:0,_RNvCsAAA_3lib1h\nFNDA:2,_RNvCsBBB_3lib1h\nDA:7,2\nFNDA:1,unknown\nend_of_record\n";
    assert_eq!(lcov_missed(twice), BTreeMap::new());
}

#[test]
fn no_crate_is_no_work_and_nothing_is_kept_outside_a_repository() {
    let empty = scratch("rustc-empty");
    fakes::bare(&empty);
    let world = world_with(&empty, "exit 0");
    assert!(answer(&world, "format", &[], false)
        .stdout
        .contains("no Rust crate under rust/"));
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    let named = ["rust/a".to_owned()];
    assert!(answer(&world, "dead", &named, false)
        .stdout
        .contains("dead clean on 1 crate(s)"));
    assert!(answer(&world, "dead", &named, false)
        .stdout
        .contains("dead clean on 1 crate(s)"));
    assert_eq!(calls(&world), ["--version", "--version"]);
}

#[test]
fn each_command_asks_cargo_as_it_should() {
    let (root, a, _) = two_crates();
    let world = fakes::world_of(&root, |_| {
        fakes::says(0, "test result: ok. 3 passed\nrun-output\n")
    });
    for (cmd, want) in [
        ("test", "test --tests --quiet"),
        ("test-counters", "test --tests --quiet --all-features"),
        ("format", "fmt --manifest"),
        ("hamlet", "run --release --quiet --bin hamlet"),
    ] {
        let before = calls(&world).len();
        let done = check(&world, cmd, &a, false);
        assert_eq!(done.code, 0);
        assert!(calls(&world)[before].starts_with(want));
    }
    assert!(calls(&world).last().unwrap().ends_with("-- spec.json"));
    let before = calls(&world).len();
    check(&world, "format", &a, true);
    assert!(calls(&world)[before].starts_with("fmt --check"));
    let summary = answer(&world, "test", &["rust/a".to_owned()], false);
    assert!(summary
        .stdout
        .contains("rust-checks: test on rust/a: test result: ok. 3 passed"));
    let shown = answer(&world, "hamlet", &["rust/a".to_owned()], false);
    assert!(shown.stdout.contains("run-output"));
}

#[test]
fn a_hamlet_run_takes_its_features_and_arguments_and_a_target_directory_can_be_named() {
    let (root, a, _) = two_crates();
    let world =
        fakes::world_of(&root, |c| fakes::says(0, c.var("CARGO_TARGET_DIR"))).map(|w| World {
            hamlet_features: "counters".to_owned(),
            hamlet_args: "--budget x".to_owned(),
            target_override: Some("/t".to_owned()),
            ..w
        });
    let done = check(&world, "hamlet", &a, false);
    assert_eq!(done.stdout.trim(), "/t");
    assert!(
        calls(&world)[0].starts_with("run --release --quiet --features counters --bin hamlet")
            && calls(&world)[0].ends_with("-- --budget x")
    );
    // another binary of the crate, in the dev profile, as the review's counts of the building maps ask it
    let other = world.map(|w| World {
        hamlet_bin: "l7r-building-maps".to_owned(),
        hamlet_dev: true,
        ..w
    });
    check(&other, "hamlet", &a, false);
    assert!(calls(&other)
        .last()
        .unwrap()
        .starts_with("run --quiet --features counters --bin l7r-building-maps"));
}

#[test]
fn the_counters_out_build_names_every_other_feature() {
    let dir = scratch("features");
    let manifest = dir.join("Cargo.toml");
    std::fs::write(
        &manifest,
        "[package]\n\n[features]\ncounters = []\nother-one = []\n\n[deps]\nx = 1\n",
    )
    .unwrap();
    assert_eq!(
        features_but(&manifest, "counters"),
        ["--features", "other-one"]
    );
    std::fs::write(&manifest, "[package]\n[features]\ncounters = []\n").unwrap();
    assert_eq!(features_but(&manifest, "counters"), Vec::<String>::new());
    let world = world_with(&dir, "exit 0");
    std::fs::write(&manifest, "[package]\n[features]\ncounters = []\nb = []\n").unwrap();
    check(&world, "test-no-counters", &manifest, false);
    assert!(calls(&world)[0].starts_with("test --tests --quiet --features b"));
}

#[test]
fn a_public_function_nothing_calls_is_refused() {
    let (root, a, _) = two_crates();
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "pub fn used() {}\npub fn orphan() {}\nfn f() { used(); }\n",
    )
    .unwrap();
    assert_eq!(dead_public(&root, &a), ["orphan"]);
    let world = world_with(&root, "exit 0");
    let done = check(&world, "dead", &a, false);
    assert_eq!(done.code, 1);
    assert_eq!(
        done.stderr,
        "  pub fn orphan: nothing in Rust calls it - delete it, or call it\n"
    );
}

#[test]
fn what_a_crate_s_tests_leave_in_their_tmpdir_fails_it_by_name_and_goes() {
    let (root, a, _) = two_crates();
    // a tests' run that notes its TMPDIR and leaves these entries in it, a directory's ending in `/`
    let leaving = |left: &'static [&'static str]| {
        fakes::world_of(&root, move |c| {
            let tmp = Path::new(c.var("TMPDIR"));
            assert!(tmp.is_absolute());
            std::fs::write(c.beside.join("tmpdir"), c.var("TMPDIR")).unwrap();
            for name in left {
                if name.ends_with('/') {
                    std::fs::create_dir_all(tmp.join(name)).unwrap();
                } else {
                    std::fs::write(tmp.join(name), "").unwrap();
                }
            }
            fakes::says(0, "")
        })
    };
    // an empty `TempDir` subdirectory is not a leak: every test process that makes a `TempDir` leaves one
    let world = leaving(&["karo-tmp/"]);
    let clean = check(&world, "test", &a, false);
    assert_eq!(clean.code, 0, "{}", clean.stderr);
    let used = std::fs::read_to_string(world.target.join("tmpdir")).unwrap();
    let under = std::env::temp_dir().join("karo-tmp/karo-rust-tests-a-");
    assert!(used.trim().starts_with(&under.display().to_string()));
    assert!(!Path::new(used.trim()).exists());
    // the process's shared directory is not a leak: the runner removes it with the run's directory
    let leaky = leaving(&[
        "karo-leak-1/",
        "karo-test-scratch/",
        "karo-tmp/karo-leak-3/",
        "karo-leak-2",
    ]);
    for cmd in ["test", "test-counters", "test-no-counters"] {
        let done = check(&leaky, cmd, &a, false);
        assert_eq!(done.code, 1, "{cmd}");
        assert!(done.stderr.contains(
            "the tests left 3 entries in their TMPDIR, which they must remove: karo-leak-1, karo-leak-2, karo-tmp/karo-leak-3"
        ));
        assert!(done.stderr.contains("TempDir::new(tag)"));
    }
    let one = leaving(&["karo-leak"]);
    let said = check(&one, "test", &a, false).stderr;
    assert!(said.contains("left 1 entry in"));
    let used = std::fs::read_to_string(one.target.join("tmpdir")).unwrap();
    assert!(!Path::new(used.trim()).exists());
    let cover = fakes::world_of(&root, |c| {
        if c.opens("llvm-cov report") {
            let tmp = Path::new(c.var("TMPDIR"));
            assert!(tmp.is_absolute());
            std::fs::write(tmp.join("karo-cover"), "").unwrap();
            std::fs::create_dir_all(tmp.join("karo-tmp/karo-cover-2")).unwrap();
        }
        fakes::lcov_cargo(c)
    });
    std::fs::write(cover.target.join("lcov"), "").unwrap();
    // an entry inside the `TempDir`s' subdirectory fails the coverage run's leak pin too (its own instance of `leak_checked`)
    assert_eq!(check(&cover, "cover", &a, false).code, 1);
}

// The floor reads the crate's own report: a report directory holding the crate's test binary alone, gone after the run; the tests
// run from the crate's directory with cargo's variables, quietly, their profiles written in that directory.
// Asserts COVERAGE_FLOOR_FULL.whole_gate_full.
#[test]
fn the_floor_reads_the_lines_from_the_crate_s_own_report_directory() {
    let (root, a, _) = two_crates();
    let world = fakes::world_of(&root, fakes::lcov_cargo);
    let source = std::fs::canonicalize(root.join("rust/a/src/lib.rs")).unwrap();
    std::fs::write(
        world.target.join("lcov"),
        format!(
            "SF:{}\nDA:3,0\nend_of_record\nSF:/elsewhere/b.rs\nDA:1,0\nend_of_record\n",
            source.display()
        ),
    )
    .unwrap();
    let done = check(&world, "cover", &a, false);
    assert_eq!(done.code, 1);
    assert_eq!(
        done.stdout,
        format!("{} - lines no test reaches: 3\n", source.display())
    );
    let saw = std::fs::read_to_string(world.target.join("report-saw")).unwrap();
    assert_eq!(saw, "karo_x-keep\n");
    let work = world.target.join("cover-a");
    assert!(!work.join("view/a").exists());
    assert!(work.join("lcov-a.info").is_file());
    let ran = std::fs::read_to_string(world.target.join("ran-in")).unwrap();
    let crate_dir = std::fs::canonicalize(root.join("rust/a")).unwrap();
    let profiles = work.join("view/a/rust-%p-%22m.profraw");
    let how = format!(
        "{} {} -q",
        root.join("rust/a").display(),
        profiles.display()
    );
    assert_eq!(
        ran.lines().collect::<Vec<_>>(),
        [crate_dir.display().to_string(), how]
    );
    std::fs::write(world.target.join("lcov"), "").unwrap();
    assert_eq!(check(&world, "cover", &a, false).code, 0);
}

// Asserts COVERAGE_FLOOR_FULL.whole_gate_full.
#[test]
fn a_coverage_run_that_fails_names_the_crate_and_not_a_line() {
    let (root, a, _) = two_crates();
    let world = fakes::world_of(&root, fakes::lcov_cargo);
    std::fs::write(world.target.join("failtest"), "").unwrap();
    let got = uncovered(&world, &a);
    assert_eq!(
        got,
        BTreeMap::from([(a.parent().unwrap().display().to_string(), vec![0])])
    );
    let broke = fakes::world_of(&root, |c| {
        fakes::says(i32::from(c.words[1] == "--no-run"), "")
    });
    assert_eq!(uncovered(&broke, &a).len(), 1);
}

#[test]
fn uncovered_answers_in_json_at_a_directory_a_test_shares() {
    let (root, _, _) = two_crates();
    let shared = scratch("shared");
    let world = fakes::world_of(&root, fakes::lcov_cargo).map(|w| World {
        cover_work: Some(shared.to_path_buf()),
        ..w
    });
    std::fs::write(world.target.join("lcov"), "").unwrap();
    let done = dispatch(
        &world,
        &[
            "uncovered".to_owned(),
            "--crate".to_owned(),
            "rust/a".to_owned(),
        ],
    );
    assert_eq!(done.stdout, "{}\n");
    assert!(shared.join("lcov-a.info").is_file());
}

#[test]
fn the_arguments_are_parsed_and_each_failure_says_its_fix() {
    let args = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let parsed = args(&["format", "--check", "--crate", "x"]);
    assert_eq!(parse(&parsed), Some(("format", vec!["x".to_owned()], true)));
    assert_eq!(parse(&args(&["nothing"])), None);
    assert_eq!(parse(&args(&["lint", "--crate"])), None);
    assert_eq!(parse(&args(&["lint", "--what"])), None);
    // one `--crate` naming several, as `make rust-test CRATE="a b"` passes it, is each of them; one naming none is refused
    let several = args(&["test", "--crate", " rust/a  rust/b ", "--crate", "rust/c"]);
    let each = vec![
        "rust/a".to_owned(),
        "rust/b".to_owned(),
        "rust/c".to_owned(),
    ];
    assert_eq!(parse(&several), Some(("test", each, false)));
    assert_eq!(parse(&args(&["test", "--crate", " "])), None);
    let (root, ..) = two_crates();
    // a counting build is run only where the crate has counters
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[features]\ncounters = []\n",
    )
    .unwrap();
    let world = world_with(&root, "exit 1");
    assert_eq!(dispatch(&world, &args(&["nothing"])).code, 2);
    for (cmd, fix) in [
        ("format", "run `make format CRATE=<dir>`"),
        ("test", "fix the failing test cargo names"),
        ("hamlet", "fix the stage"),
        ("test-no-counters", "hangs on the counters"),
        ("test-counters", "a count's assertion"),
        ("cover", "test the lines llvm-cov names"),
    ] {
        assert!(answer(&world, cmd, &["rust/a".to_owned()], false)
            .stderr
            .contains(fix));
    }
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn orphan() {}\n").unwrap();
    assert!(answer(&world, "dead", &["rust/a".to_owned()], false)
        .stderr
        .contains("delete it, or call it"));
}

#[test]
fn the_kept_checks_and_the_small_helpers() {
    assert!(
        kept_reads("lint") == Some(Reads::Source)
            && kept_reads("cover") == Some(Reads::Tests)
            && kept_reads("format") == Some(Reads::Own)
            && kept_reads("hamlet").is_none()
    );
    assert_eq!(
        relative(Path::new("/r/rust/b"), Path::new("/r/rust/a")),
        "../b"
    );
    assert_eq!(tail("abc"), "abc");
    assert_eq!(tail(&"x".repeat(5000)).len(), 4000);
    let missing = run("/no/such/program", &[], &BTreeMap::new());
    assert_eq!(missing.code, 127);
}

#[test]
fn the_command_line_runs_from_the_environment() {
    let reply = super::cli(&["nothing".to_owned()]);
    assert_eq!(reply.code, 2);
    assert!(reply.stderr.contains("usage: karo-gate rust"));
}

#[test]
fn a_nested_source_is_read_a_check_is_dispatched_and_cargo_is_found() {
    let (root, a, _) = two_crates();
    std::fs::create_dir_all(root.join("rust/a/src/sub")).unwrap();
    std::fs::write(root.join("rust/a/src/sub/m.rs"), "pub fn deep() {}\n").unwrap();
    assert_eq!(dead_public(&root, &a), ["deep"]);
    let world = world_with(&root, "exit 0");
    assert_eq!(
        dispatch(
            &world,
            &["dead".to_owned(), "--crate".to_owned(), "rust/b".to_owned()]
        )
        .code,
        0
    );
    assert_eq!(super::cargo_exe(Path::new("/no/such/cargo")), "cargo");
    assert_eq!(super::cargo_exe(&a), a.display().to_string());
}

// The linker's flags are every build's input: a changed `.cargo/config.toml` runs every crate's checks again, though no crate owns
// it and none declares it.
#[test]
fn the_cargo_config_moves_every_check_s_key() {
    let (root, a, b) = two_crates();
    let both = [a.clone(), b];
    for (cmd, reads) in [("lint", Reads::Source), ("cover", Reads::Tests)] {
        let mut moved = ids(&BASE);
        moved.insert(".cargo/config.toml".to_owned(), "9".to_owned());
        let before = verdict_key(&root, &a, cmd, reads, &both, &ids(&BASE), "c");
        let after = verdict_key(&root, &a, cmd, reads, &both, &moved, "c");
        assert_ne!(before, after, "{cmd}");
    }
}

// Every cargo call runs from the tree's root, where cargo finds `.cargo/config.toml` (rust-lld), whatever directory started the
// check: the test, both lints, and the coverage run's show-env, build and report (its tests run from the crate's own directory).
#[test]
fn every_cargo_call_runs_from_the_tree_s_root() {
    let (root, a, _) = two_crates();
    let world = fakes::world_of(&root, |c| {
        fakes::noted(c.beside, "cwd", &c.cwd());
        fakes::lcov_cargo(c)
    });
    std::fs::write(world.target.join("lcov"), "").unwrap();
    assert_eq!(check(&world, "test", &a, false).code, 0);
    assert_eq!(check(&world, "lint", &a, false).code, 0);
    assert!(uncovered(&world, &a).is_empty());
    let seen = std::fs::read_to_string(world.target.join("cwd")).unwrap();
    let want = std::fs::canonicalize(&root).unwrap().display().to_string();
    assert_eq!(seen.lines().count(), 6, "{seen}");
    assert!(seen.lines().all(|l| l == want), "{seen}");
}

// The rust-lld `.cargo/config.toml` links with is the active toolchain's: no toolchain is pinned, and one that moves leaves the
// `-B` path naming a directory that is gone, every link failing with gcc's "cannot find 'ld'".
#[test]
fn the_configured_rust_lld_is_the_active_toolchain_s() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let config = std::fs::read_to_string(tree.join(".cargo/config.toml")).unwrap();
    let named = config
        .split("link-arg=-B")
        .nth(1)
        .and_then(|r| r.split('"').next());
    let cargo = std::env::var("CARGO").unwrap_or_default();
    let rustc = Path::new(&cargo).with_file_name("rustc");
    let sysroot = Command::new(&rustc)
        .args(["--print", "sysroot"])
        .output()
        .unwrap();
    let want = format!(
        "{}/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld",
        String::from_utf8_lossy(&sysroot.stdout).trim()
    );
    let fix = format!("set the -B path in .cargo/config.toml to {want}");
    assert_eq!(named, Some(want.as_str()), "{fix}");
    let lld = Path::new(&want).join("ld.lld");
    assert!(lld.is_file(), "{fix}: {} is missing", lld.display());
}

// FR-008's one end-to-end test (ask:449-T167-realtree): the real cargo over the fixture crate, every other test here standing a fake
// cargo in its place.
#[test]
fn the_real_cargo_tests_a_real_crate() {
    let root = scratch("rustc-real");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../tests/fixtures/rust/fixture");
    let crate_dir = root.join("rust/fixture");
    std::fs::create_dir_all(crate_dir.join("src")).unwrap();
    for name in ["Cargo.toml", "rust-toolchain.toml", "src/lib.rs"] {
        std::fs::copy(fixture.join(name), crate_dir.join(name)).unwrap();
    }
    let target = scratch("rustc-real-target");
    let world = World {
        root: karo_text::env::Rooted::with(root.to_path_buf(), &[]),
        cargo: "cargo".to_owned(),
        path_dir: target.to_path_buf(),
        target_override: None,
        no_reuse: true,
        hamlet_features: String::new(),
        hamlet_bin: "hamlet".to_owned(),
        hamlet_dev: false,
        hamlet_args: String::new(),
        hamlet_spec: "spec.json".to_owned(),
        cover_work: None,
        make: "static".to_owned(),
        unsaid: super::phase::UNSAID,
        began: karo_event_log::guards::event_log_hooks::began(),
        at_once: Box::new(|_| ()),
        slots: super::slot::Slots::off(),
        small: super::slot::Slots::off(),
        critical: super::slot::Slots::off(),
        target: target.to_path_buf(),
        only: Vec::new(),
        each: BTreeMap::new(),
        beside: Vec::new(),
        stay: crate::rustc::slot::stay::Stay::default(),
        together: crate::rustc::kept::twice::Together::default(),
        own: None,
        cover_next: false,
        read: None,
        tmpfs: super::tmpfs::Tmpfs::off(),
        shared: super::shared::Shared::default(),
    };
    let got = answer(&world, "test", &[], false);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(got.stdout.contains("test result: ok"), "{}", got.stdout);
    // cargo's own log is read here alone: where a new cargo words it otherwise, no unit says why it was compiled
    std::fs::write(crate_dir.join("src/lib.rs"), "pub fn moved() {}\n").unwrap();
    let words = ["check", "--quiet", super::phase::JSON];
    let ran = super::run::cargo_in(&world, &words, &crate_dir.join("Cargo.toml"), &[], None);
    let first = karo_gate_rustc_base::why::units(&ran.stdout);
    std::fs::write(crate_dir.join("src/lib.rs"), "pub fn again() {}\n").unwrap();
    let ran = super::run::cargo_in(&world, &words, &crate_dir.join("Cargo.toml"), &[], None);
    let then = karo_gate_rustc_base::why::units(&ran.stdout);
    assert_eq!((first.len(), then.len()), (1, 1), "{}", ran.stderr);
    assert!(first[0]["why"].as_str().unwrap().starts_with("none"));
    let file = then[0]["why"].as_str().unwrap();
    assert!(file.starts_with("file /") && file.ends_with("src/lib.rs"));
    assert!(then[0]["secs"].is_number() && then[0]["unit"] == first[0]["unit"]);
    assert_ne!(then[0]["content"], first[0]["content"]);
    assert_eq!(ran.stderr, "");
}

// The gate's shape: a binary crate `g` whose directory holds its crates, `g/crates/low` and `g/crates/mid`, the binary building
// from `mid` and `mid` from `low`.
fn nested_crates() -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let root = scratch("rustc-nested");
    fakes::bare(&root);
    let make = |dir: &str, manifest: &str, lib: &str| {
        std::fs::create_dir_all(root.join(format!("rust/{dir}/src"))).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/Cargo.toml")), manifest).unwrap();
        std::fs::write(root.join(format!("rust/{dir}/src/lib.rs")), lib).unwrap();
    };
    make(
        "g",
        "[package]\nname = \"g\"\n[dependencies]\nmid = { path = \"crates/mid\" }\n",
        "fn main() { mid_only(); }\n",
    );
    make(
        "g/crates/mid",
        "[package]\nname = \"g_mid\"\n[dependencies]\nlow = { path = \"../low\" }\n",
        "pub fn mid_only() { low_used(); }\n",
    );
    make(
        "g/crates/low",
        "[package]\nname = \"g_low\"\n",
        "pub fn low_used() {}\npub fn low_dead() {}\n",
    );
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let m = |d: &str| root.join(format!("rust/{d}/Cargo.toml"));
    let (g, mid, low) = (m("g"), m("g/crates/mid"), m("g/crates/low"));
    (root, g, mid, low)
}

#[test]
fn a_nested_crate_owns_its_files_and_a_dependency_s_dependency_moves_the_key() {
    let (root, g, mid, low) = nested_crates();
    let all = [g.clone(), mid.clone(), low.clone()];
    let base = ids(&[
        ("rust/g/src/lib.rs", "1"),
        ("rust/g/crates/mid/src/lib.rs", "2"),
        ("rust/g/crates/low/src/lib.rs", "3"),
    ]);
    let moved = |path: &str| {
        let mut m = base.clone();
        m.insert(path.to_owned(), "9".to_owned());
        m
    };
    for (cmd, reads) in [("lint", Reads::Source), ("cover", Reads::Tests)] {
        let key = |manifest: &Path, ids: &BTreeMap<String, String>| {
            verdict_key(&root, manifest, cmd, reads, &all, ids, "c")
        };
        // the binary moves with low, which it builds from only through mid
        assert_ne!(
            key(&g, &base),
            key(&g, &moved("rust/g/crates/low/src/lib.rs"))
        );
        // low's own edit moves low's key, though the binary's directory holds it
        assert_ne!(
            key(&low, &base),
            key(&low, &moved("rust/g/crates/low/src/lib.rs"))
        );
        // and the binary's own file does not move low's
        assert_eq!(key(&low, &base), key(&low, &moved("rust/g/src/lib.rs")));
        assert_eq!(key(&mid, &base), key(&mid, &moved("rust/g/src/lib.rs")));
    }
    // rustfmt reads the crate's own files alone: the binary's key stands over low's edit, moves with its own file, with rustfmt's
    // configuration and with the workspace's manifests
    let fmt = |ids: &BTreeMap<String, String>| {
        verdict_key(&root, &g, "format", Reads::Own, &all, ids, "c")
    };
    assert_eq!(fmt(&base), fmt(&moved("rust/g/crates/low/src/lib.rs")));
    assert_eq!(fmt(&base), fmt(&moved("rust/g/crates/mid/src/lib.rs")));
    assert_ne!(fmt(&base), fmt(&moved("rust/g/src/lib.rs")));
    assert_ne!(fmt(&base), fmt(&moved("rust/rustfmt.toml")));
    assert_ne!(fmt(&base), fmt(&moved("rust/Cargo.lock")));
    assert_eq!(fmt(&base), fmt(&moved("rust/other/src/lib.rs")));
    // the dead check counts calls across the whole family: low's dead key moves with the binary's file, which can drop the last
    // call to a low function; a file outside the family moves nothing
    let dead = |ids: &BTreeMap<String, String>| {
        verdict_key(&root, &low, "dead", Reads::Source, &all, ids, "c")
    };
    assert_ne!(dead(&base), dead(&moved("rust/g/src/lib.rs")));
    assert_ne!(dead(&base), dead(&moved("rust/g/crates/mid/src/lib.rs")));
    assert_eq!(dead(&base), dead(&moved("rust/other/src/lib.rs")));
}

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_nested_crate_s_lines_and_calls_are_its_own_and_the_family_shares_one_coverage_build() {
    let (root, g, mid, low) = nested_crates();
    assert_eq!(dead_public(&root, &low), ["low_dead"]);
    assert!(dead_public(&root, &mid).is_empty());
    let world = fakes::world_of(&root, fakes::lcov_cargo);
    assert_eq!(cover_dir(&world, &low), world.target.join("cover-g"));
    assert_eq!(cover_dir(&world, &g), world.target.join("cover-g"));
    let canon = |p: &str| std::fs::canonicalize(root.join(p)).unwrap();
    std::fs::write(
        world.target.join("lcov"),
        format!(
            "SF:{}\nDA:1,0\nend_of_record\nSF:{}\nDA:2,0\nend_of_record\n",
            canon("rust/g/src/lib.rs").display(),
            canon("rust/g/crates/low/src/lib.rs").display()
        ),
    )
    .unwrap();
    let got = uncovered(&world, &g);
    assert_eq!(
        got.keys().cloned().collect::<Vec<_>>(),
        [canon("rust/g/src/lib.rs").display().to_string()]
    );
    let got = uncovered(&world, &low);
    assert_eq!(
        got.keys().cloned().collect::<Vec<_>>(),
        [canon("rust/g/crates/low/src/lib.rs").display().to_string()]
    );
}

// An empty repository at `root`, as `git init` leaves one: what git needs to know it for a repository, written with no git started.
fn init(root: &Path) {
    let git = root.join(".git");
    for dir in ["objects", "refs/heads"] {
        std::fs::create_dir_all(git.join(dir)).unwrap();
    }
    std::fs::write(git.join("HEAD"), "ref: refs/heads/master\n").unwrap();
}

// `two_crates` in a repository (`fakes.rs`), so a kept result has a git directory to live in.
fn kept_crates() -> (TempDir, PathBuf, PathBuf) {
    fakes::crates_held()
}

#[test]
fn a_manifest_declares_what_its_tests_read_and_an_undeclared_reader_is_refused() {
    let (root, a, b) = kept_crates();
    std::fs::write(
        &a,
        "[package]\nname = \"a\"\n\n[package.metadata.karo]\n# why\nreads = [\n  \"scripts/\",\n  \"Makefile\",\n]\n\n[dependencies]\nx = \"1\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("rust/b/src/lib.rs"),
        "fn f() { let _ = env!(\"CARGO_MANIFEST_DIR\"); }\n",
    )
    .unwrap();
    let both = [a.clone(), b.clone()];
    assert_eq!(undeclared(&both), [&b]);
    let world = world_with(&root, "exit 0");
    for cmd in ["test", "test-counters", "cover"] {
        let refused = answer(&world, cmd, &[], false);
        assert_eq!(refused.code, 1);
        assert_eq!(refused.stderr, "rust-checks: these crates' sources name the tree outside the crate (CARGO_MANIFEST_DIR, top(), toplevel()) but their Cargo.toml declares nothing their tests read, so a kept result could stand over a tree the tests no longer pass on:\n  rust/b/\nadd `[package.metadata.karo]` with `reads = [\"<path>/\", ...]` (\".\" the whole tree) to each Cargo.toml\n");
    }
    assert!(calls(&world).is_empty(), "refused before any cargo");
    // lint reads no tree
    assert_eq!(answer(&world, "lint", &[], false).code, 0);
    std::fs::write(&b, "[package]\n[package.metadata.karo]\nreads = [\".\"]\n").unwrap();
    assert!(undeclared(&both).is_empty());
}

// A cargo whose test build names one executable, `exe` beside it, and fails when `nobuild` is there; every other call passes.
fn binary_cargo(c: &fakes::Call) -> Ran {
    if c.opens("test --no-run") {
        return if c.told("nobuild") {
            fakes::says(1, "")
        } else {
            fakes::says(0, &fakes::names(c, "exe", "lib"))
        };
    }
    let tests = c.opens("test --tests");
    fakes::says(
        0,
        if tests {
            "test result: ok. 1 passed\n"
        } else {
            ""
        },
    )
}
