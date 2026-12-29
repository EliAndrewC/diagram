// THE TREES' COMPILER CACHE (`shared.rs`, `fill.rs`): which run has it, what cargo is told, what promotion puts in it, and what the run's end
// leaves. The cache program is a fake, answered in the test's own process.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use karo_os::tempdir::{Held, TempDir};
use serde_json::{json, Value};

use super::phases::phases;
use super::{answer, fakes, own, scratch, World};
use crate::rustc::fill::{self, BOOK};
use crate::rustc::given_back::{self, ASKED};
use crate::rustc::kept::alone;
use crate::rustc::run::cargo_call;
use crate::rustc::shared::{own_crates, tool, version, Shared, FILE, ONE_PATH, STEP, WRAPPER};

pub(super) const SERVED: &str =
    r#"{"stats":{"cache_hits":{"counts":{"Rust":7}},"cache_misses":{"counts":{"Rust":2}}}}"#;

// A tree with one crate, a home with the cache program installed, and the calls it was asked.
pub(super) struct Place {
    root: TempDir,
    home: TempDir,
    pub(super) exe: PathBuf,
}

impl Place {
    // Its program exits `code` where it is asked to start, and says `stats` of itself.
    pub(super) fn new(code: i32, stats: &'static str) -> Self {
        let (root, home) = (scratch("shared-tree"), scratch("shared-home"));
        let krate = root.join("rust/a");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(krate.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
        std::fs::write(krate.join("src/lib.rs"), "").unwrap();
        let pin = include_str!("../../../../../../../scripts/container/sccache.pin");
        let bin = home.join(".cache/karo-sccache").join(version(pin));
        std::fs::create_dir_all(&bin).unwrap();
        let exe = bin.join("sccache");
        std::fs::write(&exe, "").unwrap();
        fakes::give(&exe, move |c| {
            fakes::noted(c.beside, "asked", &c.line());
            match c.opens("--start-server") {
                true if code != 0 => fakes::errs(code, "no room"),
                _ => fakes::says(0, stats),
            }
        });
        let place = Self { root, home, exe };
        place.held(&["S1"], "t1");
        place
    }

    // The registry holds the tree for `tasks` since `since`.
    fn held(&self, tasks: &[&str], since: &str) {
        let tree = json!({"tree": self.root.to_path_buf(), "feature": "standalone", "tasks": tasks, "since": since});
        let text = json!({ "trees": [tree] }).to_string();
        std::fs::write(self.root.join(".git/builder-pool.json"), text).unwrap();
    }

    // The processes its runs see: none, but those a test puts there.
    pub(super) fn proc(&self) -> PathBuf {
        self.home.join("proc")
    }

    // A directory of the cache that holds entries.
    fn shelf(&self) -> PathBuf {
        let shelf = self.home.join(".cache/karo-sccache/cache/a/b");
        std::fs::create_dir_all(&shelf).unwrap();
        shelf
    }

    fn shared(&self) -> Shared {
        Shared::of(&self.root, &self.home, &self.home, &self.proc())
    }

    pub(super) fn world(&self) -> Held<World> {
        let world = fakes::world_of(&self.root, fakes::passes);
        let shared = self.shared();
        world.map(|w| World { shared, ..w })
    }

    fn asked(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.exe.with_file_name("asked"));
        log.unwrap_or_default().lines().map(str::to_owned).collect()
    }

    // What `shared` puts in the environment of the cargo call `words`.
    fn told(&self, world: &World, shared: &Shared, words: &[&str]) -> BTreeMap<String, String> {
        let (all, _) = cargo_call(
            world,
            words,
            &self.root.join("rust/a/Cargo.toml"),
            &[],
            None,
        );
        let mut env = BTreeMap::new();
        shared.wrap(world, &all, &mut env);
        env
    }

    // Whether a run of the tree as it now stands has the cache.
    pub(super) fn has(&self, world: &World) -> bool {
        let env = self.told(world, &self.shared(), &["check"]);
        env.contains_key("KARO_COMPILE_CACHE")
    }

    fn lines(&self, step: &str) -> Vec<Value> {
        let all = phases(&self.root).into_iter();
        all.filter(|l| l["step"] == step).collect()
    }
}

fn at(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

// The file `at` made, last written and last read at these times.
fn entry(at: &Path, written: SystemTime, read: SystemTime) {
    let file = std::fs::File::create(at).unwrap();
    let times = std::fs::FileTimes::new();
    let times = times.set_modified(written).set_accessed(read);
    file.set_times(times).unwrap();
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a setting lost: without the last one a tree is served a library with another tree's path in it (S158), and without
// `SCCACHE_CLIENT_SIDE` the compiles are the server's, not cargo's own.
#[test]
fn a_wide_build_is_given_the_cache_with_every_setting_it_is_sound_by() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let mut env = place.told(&world, &world.shared, &["test", "--no-run"]);
    let socket = env.remove("SCCACHE_SERVER_UDS").unwrap();
    assert!(
        socket.len() < 100,
        "a socket's path is cut at 108: {socket}"
    );
    let cache = place.home.join(".cache/karo-sccache/cache");
    let wrapper = world.target.join(WRAPPER);
    let paths = format!("{}:{}", place.root.display(), world.target.display());
    let want = [
        ("KARO_COMPILE_CACHE", place.exe.to_str().unwrap()),
        ("KARO_OWN_CRATES", ""),
        ("RUSTC_WRAPPER", wrapper.to_str().unwrap()),
        ("SCCACHE_ALLOW_INCREMENTAL", "cache"),
        ("SCCACHE_BASEDIRS", &paths),
        (
            "SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS",
            "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR",
        ),
        ("SCCACHE_CACHE_SIZE", "20G"),
        ("SCCACHE_CLIENT_SIDE", "1"),
        ("SCCACHE_DIR", cache.to_str().unwrap()),
        ("SCCACHE_IDLE_TIMEOUT", "1800"),
        ("SCCACHE_IGNORE_SERVER_IO_ERROR", "1"),
    ];
    let want: BTreeMap<String, String> = want.map(|(k, v)| (k.to_owned(), v.to_owned())).into();
    assert_eq!(env, want);
    // the run's second build is of the first's server
    assert!(!place.told(&world, &world.shared, &["check"]).is_empty());
    assert_eq!(place.asked(), ["--start-server"]);
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches the wrapper handed to tests, which would build with it, or to a lint.
#[test]
fn a_call_that_runs_tests_is_given_nothing_and_a_lint_no_cache() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    for words in [&["test"][..], &["run"]] {
        let env = place.told(&world, &world.shared, words);
        assert!(env.is_empty(), "{words:?}: {env:?}");
    }
    let lint = place.told(&world, &world.shared, &["clippy"]);
    assert_eq!(lint.keys().collect::<Vec<_>>(), ["RUSTC_WRAPPER"]);
    world.shared.ended(&world);
    assert_eq!((place.asked().len(), place.lines(STEP).len()), (0, 0));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches the cache given to a task's first run alone: a crate first built in a later one was compiled though it stood there.
#[test]
fn every_run_of_a_task_has_the_cache_and_writes_its_own_counts() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    for run in 1..=2 {
        let shared = place.shared();
        let env = place.told(&world, &shared, &["check"]);
        assert!(env.contains_key("KARO_COMPILE_CACHE"), "run {run}");
        shared.ended(&world);
        let last = place.asked();
        let end = ["--show-stats --stats-format json", "--stop-server"];
        assert_eq!(last[last.len() - 2..], end);
        let lines = place.lines(STEP);
        assert_eq!(lines.len(), run);
        let said = &lines[run - 1];
        assert_eq!((&said["hits"], &said["misses"]), (&json!(7), &json!(2)));
        assert!(said["cpu"].is_null(), "no server was found: {said}");
    }
}

// Catches a server's processor time lost, or another run's server read for it.
#[test]
fn a_run_s_line_says_what_its_own_server_used() {
    let place = Place::new(0, SERVED);
    // promotion's run, whose tree has no crates of a task's own to ask git for
    place.held(&["check"], "t1");
    let world = place.world();
    let env = place.told(&world, &world.shared, &["check"]);
    let own = env["SCCACHE_SERVER_UDS"].as_str();
    for (pid, socket, ticks) in [(11, own, 150), (12, "/elsewhere/socket", 900)] {
        let at = place.proc().join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("comm"), "sccache\n").unwrap();
        let told = format!("SCCACHE_START_SERVER=1\0SCCACHE_SERVER_UDS={socket}");
        std::fs::write(at.join("environ"), told).unwrap();
        let stat = format!("{pid} (sccache) S 1 2 3 4 5 6 7 8 9 10 {ticks} 25 0 0 20\n");
        std::fs::write(at.join("stat"), stat).unwrap();
    }
    world.shared.ended(&world);
    assert_eq!(place.lines(STEP)[0]["cpu"], json!(1.75));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches either of promotion's trees left out: the first fills the cache, and the second compiled 41 crates that stood in it (S2216).
#[test]
fn a_task_s_tree_and_promotion_s_have_the_cache_and_no_other_nor_one_turned_off_or_not_installed() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    for tasks in [&[][..], &["lane"]] {
        place.held(tasks, "t1");
        assert!(!place.has(&world), "{tasks:?}");
    }
    for tasks in [["check"], ["check-develop"], ["S1"]] {
        place.held(&tasks, "t1");
        assert!(place.has(&world), "{tasks:?}");
    }
    std::fs::write(place.home.join(FILE), "off\n").unwrap();
    assert!(!place.has(&world));
    std::fs::write(place.home.join(FILE), "on\n").unwrap();
    std::fs::remove_file(&place.exe).unwrap();
    assert!(!place.has(&world));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a build lost to a cache that does not start.
#[test]
fn a_server_that_does_not_start_leaves_the_build_plain() {
    let place = Place::new(2, SERVED);
    let world = place.world();
    for _ in 0..2 {
        let env = place.told(&world, &world.shared, &["check"]);
        assert_eq!(env.keys().collect::<Vec<_>>(), ["RUSTC_WRAPPER"]);
    }
    assert_eq!(place.asked(), ["--start-server"], "asked once");
    world.shared.ended(&world);
    assert!(place.lines(STEP).is_empty());
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a run whose builds never ask, and counts that cannot be read taken for a failure.
#[test]
fn a_run_of_the_tests_builds_with_the_cache_and_tests_without_it() {
    let place = Place::new(0, "not json");
    let cargo = |c: &fakes::Call| {
        let wrapped = !c.var("RUSTC_WRAPPER").is_empty();
        fakes::noted(c.beside, "wrapped", &format!("{wrapped} {}", c.line()));
        fakes::says(0, "")
    };
    let world = fakes::world_of(&place.root, cargo);
    let shared = place.shared();
    let world = world.map(|w| World { shared, ..w });
    let reply = answer(&world, "test", &own(&["rust/a"]), false);
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    world.shared.ended(&world);
    let calls = std::fs::read_to_string(world.target.join("wrapped")).unwrap();
    let (built, ran): (Vec<&str>, Vec<&str>) = calls.lines().partition(|l| l.contains("--no-run"));
    assert!(!built.is_empty() && !ran.is_empty(), "{calls}");
    assert!(built.iter().all(|l| l.starts_with("true ")), "{calls}");
    assert!(ran.iter().all(|l| l.starts_with("false ")), "{calls}");
    let lines = place.lines(STEP);
    assert_eq!(
        (&lines[0]["hits"], &lines[0]["misses"]),
        (&json!(0), &json!(0))
    );
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library left with its tree's path in it, whose bytes then differ from every other tree's and miss for all built on it: by a
// later build that goes without the wrapper, by one made before there was a wrapper, or by a wrapper that drops the compiler's words.
#[test]
fn every_compile_of_a_held_tree_writes_one_path_and_older_libraries_are_given_up_once() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    // the short lane's keys go with the fingerprints: one left would say of a crate that nothing of it is to be compiled
    let old = ["debug/.fingerprint", alone::DIR].map(|d| world.target.join(d));
    let made = || {
        old.iter()
            .for_each(|d| std::fs::create_dir_all(d.join("a")).unwrap())
    };
    let there = || old.each_ref().map(|d| d.exists());
    made();
    Shared::default().began(&world);
    assert_eq!(there(), [true, true], "a tree with no cache keeps its own");
    world.shared.began(&world);
    assert_eq!(there(), [false, false]);
    assert!(world.target.join(ONE_PATH).exists());

    made();
    let later = place.shared();
    later.began(&world);
    let env = place.told(&world, &later, &["test", "--no-run"]);
    assert_eq!(there(), [true, true], "given up once");
    let wrapper = &env["RUSTC_WRAPPER"];
    let said = |cache: &str| {
        let mut call = std::process::Command::new(wrapper);
        let out = call.env("KARO_COMPILE_CACHE", cache).args(["echo", "a b"]);
        String::from_utf8(out.output().unwrap().stdout).unwrap()
    };
    let (root, target) = (place.root.display(), world.target.display());
    let want = format!("a b --remap-path-prefix={root}=. --remap-path-prefix={target}=./target\n");
    assert_eq!(said(""), want);
    assert_eq!(said("echo"), format!("echo {want}"), "through the cache");
    // the cache's key is told nothing of the call: a crate named to cargo is the crate another build depends on. A lint's compiler reads it
    let told = |cache: &str| {
        let mut call = std::process::Command::new(wrapper);
        let calls = [
            "CARGO_PRIMARY_PACKAGE",
            "CARGO_SBOM_PATH",
            "CARGO_LOG",
            "CARGO_HOME",
        ];
        call.envs(calls.map(|k| (k, "1")))
            .env("CARGO_PKG_NAME", "x");
        let words =
            "echo $CARGO_PRIMARY_PACKAGE$CARGO_SBOM_PATH$CARGO_LOG$CARGO_HOME$CARGO_PKG_NAME";
        let out = call
            .env("KARO_COMPILE_CACHE", cache)
            .args(["sh", "-c", words]);
        String::from_utf8(out.output().unwrap().stdout).unwrap()
    };
    assert_eq!([told("env"), told("")], ["x\n", "1111x\n"]);
    // a crate the task changed goes past the cache, and one whose name only holds its name does not
    let of = |krate: &str| {
        let mut call = std::process::Command::new(wrapper);
        call.envs([("KARO_COMPILE_CACHE", "echo"), ("KARO_OWN_CRATES", "a b")]);
        let out = call.env("CARGO_PKG_NAME", krate).args(["echo", "x"]);
        let said = String::from_utf8(out.output().unwrap().stdout).unwrap();
        said.starts_with("echo x ")
    };
    assert_eq!(["a", "b", "ab"].map(of), [false, false, true]);
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a crate the cache served told as compiled or one compiled told as served: by a compiler that is asked its version or a crate's files
// and takes that for a compile, or by a mark left where the cache was not asked.
#[test]
fn a_crate_s_mark_says_the_cache_served_it_until_its_compiler_compiles() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    // as an older checks program left it: with it in the way of the compiler's directory, no build of such a tree had the cache
    std::fs::create_dir_all(&world.target).unwrap();
    std::fs::write(world.target.join("one-path"), "").unwrap();
    let env = place.told(&world, &world.shared, &["test", "--no-run"]);
    let made = world.target.join("debug/.fingerprint/a-12");
    let mark = made.join(karo_gate_rustc_base::why::SERVED);
    let deps = world.target.join("debug/deps").display().to_string();
    // the wrapper asked for one unit with `more` words, over a `cache` that is a program: what it printed, and whether the mark stands
    let asked = |cache: &str, own: &str, more: &[&str]| {
        let mut call = std::process::Command::new(&env["RUSTC_WRAPPER"]);
        call.envs([("KARO_COMPILE_CACHE", cache), ("KARO_OWN_CRATES", own)]);
        call.env("CARGO_PKG_NAME", "a").arg("echo");
        call.args(["-C", "extra-filename=-12", "--out-dir", &deps]);
        let out = call.args(more).output().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        (said.starts_with("-C extra-filename=-12"), mark.exists())
    };
    let compile = ["--emit=dep-info,metadata,link"];
    // a unit with no fingerprint is asked for as ever
    assert_eq!(asked("env", "", &compile), (true, false));
    std::fs::create_dir_all(&made).unwrap();
    // `true` runs no compiler, as a cache that has the crate; `env` runs the one it is given, as a cache that has it not
    assert_eq!(asked("true", "", &compile), (false, true));
    for (more, stands) in [
        (&compile[..], false),
        (&["--emit", "dep-info,metadata,link"], false),
        (&["--emit=dep-info,metadata"], false),
        (&["--emit", "dep-info", "-o", "/link/metadata.d"], true),
        (&["--emit", "dep-info,link", "--print", "file-names"], true),
        (&["--emit=link", "--print=sysroot"], true),
        (&["-vV"], true),
    ] {
        assert_eq!(asked("env", "", more), (true, stands), "{more:?}");
    }
    // that the cache was asked is still said once its compiler has compiled
    assert!(made.join(given_back::ASKED).exists());
    // the task's own crate, and a build with no cache, are compiled past it: no mark is left
    std::fs::remove_file(&mark).unwrap();
    assert_eq!(asked("true", "a", &compile), (true, false));
    assert_eq!(asked("", "", &compile), (true, false));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a build lost to a target directory that cannot be written.
#[test]
fn a_wrapper_that_cannot_be_written_leaves_the_build_plain() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let world = world.map(|w| World {
        target: place.root.join("rust/a/Cargo.toml/target"),
        ..w
    });
    world.shared.began(&world);
    assert!(place.told(&world, &world.shared, &["check"]).is_empty());
    assert!(place.asked().is_empty());
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library left with its tree's path in it by a crate's own build in the short lane, or by one told it compiles nothing: 17 to
// 74% of the libraries six trees had compiled held it (2026-12-26), and each made every crate built on it another crate than promotion's.
#[test]
fn a_crate_built_alone_has_the_cache_and_a_build_told_nothing_moved_the_one_path() {
    use crate::rustc::run::{cargo_current, cargo_small};
    let place = Place::new(0, SERVED);
    let cargo = |c: &fakes::Call| {
        let has = |k| !c.var(k).is_empty();
        let said = (has("RUSTC_WRAPPER"), has("KARO_COMPILE_CACHE"));
        fakes::noted(c.beside, "wrapped", &format!("{said:?}"));
        fakes::says(0, "")
    };
    let world = fakes::world_of(&place.root, cargo);
    let world = world.map(|w| World {
        shared: place.shared(),
        ..w
    });
    let manifest = place.root.join("rust/a/Cargo.toml");
    cargo_small(&world, &["test", "--no-run"], &manifest, &[]);
    cargo_small(&world, &["clippy"], &manifest, &[]);
    cargo_current(&world, &["test", "--no-run"], &manifest, &[]);
    let said = std::fs::read_to_string(world.target.join("wrapped")).unwrap();
    let said: Vec<&str> = said.lines().collect();
    assert_eq!(said, ["(true, true)", "(true, false)", "(true, false)"]);
}

// `a`, `b` built on it, `c` built on `b` and `d` on none, committed; the tree's registry has no start, so the change is from HEAD.
fn four(place: &Place) {
    for (name, on) in [("a", ""), ("b", "a"), ("c", "b"), ("d", "")] {
        let krate = place.root.join("rust").join(name);
        std::fs::create_dir_all(krate.join("src")).unwrap();
        let on = match on {
            "" => String::new(),
            on => format!("\n[dependencies]\n{on} = {{ path = \"../{on}\" }}\n"),
        };
        let manifest = format!("[package]\nname = \"{name}\"\n{on}");
        std::fs::write(krate.join("Cargo.toml"), manifest).unwrap();
        std::fs::write(krate.join("src/lib.rs"), "").unwrap();
        std::fs::write(krate.join("src/tests.rs"), "").unwrap();
    }
    fakes::git(&place.root, &["init", "-q", "-b", "develop"]);
    fakes::git(&place.root, &["add", "rust"]);
    fakes::git(&place.root, &["commit", "-qm", "base"]);
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a task's own crates looked for in vain, 14% dearer each, and a library that did not change compiled for its test file's sake.
#[test]
fn a_task_s_own_crates_are_those_it_changed_and_those_built_on_them() {
    let place = Place::new(0, SERVED);
    four(&place);
    let own = |file: &str| {
        let at = place.root.join(file);
        std::fs::write(&at, "// one\n").unwrap();
        let own = own_crates(&place.root);
        fakes::git(&place.root, &["checkout", "-q", "--", "."]);
        own
    };
    assert_eq!(own_crates(&place.root), "");
    assert_eq!(own("rust/b/src/lib.rs"), "b c");
    assert_eq!(own("rust/a/src/lib.rs"), "a b c");
    assert_eq!(own("rust/a/src/tests.rs"), "");
    // from the reading a builder's checks hand on, which looks at no file: the tree held one edit as it was read, and holds none now
    std::fs::write(place.root.join("rust/b/src/new.rs"), "// one\n").unwrap();
    fakes::git(&place.root, &["add", "-A"]);
    let tree = crate::plan::git_line(&place.root, &["write-tree"]);
    fakes::git(&place.root, &["reset", "-q", "--hard"]);
    let read = format!("{tree} {}", place.root.display());
    let by_read = karo_base::untracked::given(&read, || own_crates(&place.root));
    assert_eq!(by_read, "b c");
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches what stands on `staging` alone taken for a change of promotion's own where its second tree is asked there: those crates, and all
// built on them, would go past the cache.
#[test]
fn a_crate_that_differs_is_a_task_s_own_and_neither_of_promotion_s_trees_has_one() {
    let place = Place::new(0, SERVED);
    four(&place);
    std::fs::write(place.root.join("rust/b/src/lib.rs"), "// one\n").unwrap();
    let world = place.world();
    for (holder, own) in [("S1", "b c"), ("check", ""), ("check-develop", "")] {
        place.held(&[holder], "t1");
        let env = place.told(&world, &place.shared(), &["check"]);
        assert_eq!(env["KARO_OWN_CRATES"], own, "{holder}");
    }
}

// The library `krate` of `target`'s test builds made at `time`, over a unit begun then; the cache was asked for it where `asked`.
fn library(target: &Path, krate: &str, time: SystemTime, asked: bool) -> PathBuf {
    let debug = target.join("debug");
    let print = debug.join(format!(".fingerprint/{krate}-12"));
    std::fs::create_dir_all(&print).unwrap();
    std::fs::create_dir_all(debug.join("deps")).unwrap();
    entry(&print.join("invoked.timestamp"), time, time);
    let _ = std::fs::remove_file(print.join(ASKED));
    if asked {
        entry(&print.join(ASKED), time, time);
    }
    let at = debug.join(format!("deps/lib{krate}-12.rlib"));
    entry(&at, time, time);
    at
}

// Promotion's tree over `four`, its cargo answering a library build with each crate of `named` built `fresh` or not, and exiting `code`.
fn promotion(place: &Place, code: i32) -> Held<World> {
    four(place);
    place.held(&["check"], "t1");
    let world = fakes::world_of(&place.root, move |c| {
        if !c.opens("build") {
            return fakes::says(0, "");
        }
        let named = c.words.iter().skip_while(|w| *w != "-p").nth(1);
        let krate = named.unwrap();
        let at = c.beside.join(format!("debug/deps/lib{krate}-12.rlib"));
        if !at.exists() {
            library(&c.beside, krate, SystemTime::now(), true);
        }
        // as cargo names them: its link to the library, which has no hash, and the metadata
        let files = [
            c.beside.join(format!("debug/lib{krate}.rlib")),
            at.with_extension("rmeta"),
        ];
        let unit = |id: &str, kind: &str| json!({"reason": "compiler-artifact", "package_id": id, "target": {"kind": [kind]}, "filenames": files, "fresh": true});
        let all = [
            unit("path+file:///d#x@0.1.0", "lib"),
            unit("path+file:///d#x@0.1.0", "custom-build"),
            unit("registry+https://x#y@1.0.0", "lib"),
        ];
        let said: Vec<String> = all.iter().map(Value::to_string).collect();
        fakes::says(code, &said.join("\n"))
    });
    world.map(|w| World {
        shared: place.shared(),
        own: Some("HEAD".to_owned()),
        ..w
    })
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library written just after the server's start read as older than it: a file's time is the kernel's tick, up to some
// milliseconds behind the clock.
#[test]
fn a_file_written_just_after_the_server_starts_is_no_older_than_it() {
    for _ in 0..20 {
        let place = Place::new(0, SERVED);
        place.held(&["check"], "t1");
        let since = place.shared().filling().unwrap();
        let library = place.root.join("lib.rlib");
        std::fs::write(&library, "").unwrap();
        let written = std::fs::metadata(&library).unwrap().modified().unwrap();
        assert!(written >= since, "{written:?} before {since:?}");
    }
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library dropped for its age though trees read it daily: the cache drops the entry with the oldest file, and a read moves no
// file's time (S2033). A task's run moves none: only promotion does.
#[test]
fn promotion_gives_each_entry_read_since_it_was_written_the_time_of_the_read() {
    let place = Place::new(0, SERVED);
    let shelf = place.shelf();
    std::fs::write(shelf.join("../../stray"), "").unwrap();
    let entry = |name: &str, written, read| entry(&shelf.join(name), at(written), at(read));
    entry("read", 1000, 5000);
    entry("unread", 2000, 1500);
    let times = || {
        ["read", "unread"].map(|n| {
            let held = std::fs::metadata(shelf.join(n)).unwrap();
            held.modified().unwrap()
        })
    };
    let world = place.world();
    assert!(place.has(&world));
    assert_eq!(times(), [at(1000), at(2000)]);
    place.held(&["check"], "t1");
    let shared = place.shared();
    assert!(shared.filling().is_some());
    assert_eq!(times(), [at(5000), at(2000)]);
    // what the run itself read is marked as it ends
    entry("unread", 2000, 7000);
    shared.ended(&world);
    assert_eq!(times(), [at(5000), at(7000)]);
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a library the cache has dropped since still counted as standing in it, by promotion's own book (S2045); every library asked for
// at each run; and one asked for only once its turn to be dropped has come.
#[test]
fn a_library_the_cache_may_have_dropped_is_asked_for_again() {
    let place = Place::new(0, SERVED);
    let world = promotion(&place, 0);
    let shelf = place.shelf();
    let hours = |n| at(1_000_000 + n * 3600);
    let write = |world: &World, ages: [u64; 4]| {
        let book: BTreeMap<String, String> = ["a", "b", "c", "d"]
            .iter()
            .zip(ages)
            .map(|(name, age)| {
                let file = library(&world.target, name, hours(age), true);
                let nanos = (1_000_000 + u128::from(age) * 3600) * 1_000_000_000;
                (file.display().to_string(), format!("{nanos:020}"))
            })
            .collect();
        std::fs::write(world.target.join(BOOK), json!(book).to_string()).unwrap();
        // one made again since the book was written has asked already
        library(&world.target, "d", hours(90), true);
    };
    let filled = |world: &World| {
        let said = fill::filled(world);
        let line = place.lines(fill::STEP).pop().unwrap();
        let kept = std::fs::metadata(world.target.join("debug/deps/libb-12.rlib")).unwrap();
        (said, line["asked"].clone(), kept.modified().unwrap())
    };
    // the oldest entry was read at hour 10: the library of hour 9 may be gone, and the one of hour 11 is not
    entry(&shelf.join("oldest"), hours(1), hours(10));
    entry(&shelf.join("newer"), hours(20), hours(20));
    write(&world, [9, 11, 30, 5]);
    let (said, asked, b) = filled(&world);
    assert_eq!((asked, b), (json!(1), hours(11)));
    assert!(said.contains("4 of the 4 libraries stand"), "{said}");
    // a full cache drops next what is just past its oldest, so that is asked for before it goes
    let big = std::fs::File::create(shelf.join("big")).unwrap();
    big.set_len(18 << 30).unwrap();
    entry(&shelf.join("oldest"), hours(10), hours(10));
    write(&world, [9, 11, 30, 5]);
    let (_, asked, b) = filled(&world);
    assert_eq!(asked, json!(2));
    assert!(b > hours(90), "made again");
    // an emptied cache holds none of them
    std::fs::remove_dir_all(&shelf).unwrap();
    write(&world, [9, 11, 30, 5]);
    assert_eq!(filled(&world).1, json!(3));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a crate no test of the batch asked for left out of the cache; one built with other features than a test build's, which no builder
// would be served; a library compiled past the cache counted as standing in it, or never asked of it after; and one a red run compiled into
// the cache counted as not standing, with no note left of it (S2215).
#[test]
fn promotion_s_green_run_compiles_every_library_into_the_cache_and_counts_those_that_stand() {
    let place = Place::new(0, SERVED);
    let world = promotion(&place, 0);
    // a library compiled before the cache was there, and one of a run that was red, so that no book tells of it
    library(&world.target, "d", at(5), false);
    library(&world.target, "c", at(5), true);
    let reply = answer(&world, "test", &[], false);
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    assert!(reply.stdout.contains("3 of the 4 libraries stand in"));
    let calls = std::fs::read_to_string(world.target.join("calls")).unwrap();
    let builds: Vec<&str> = calls.lines().filter(|c| c.starts_with("build")).collect();
    assert_eq!(builds.len(), 4, "a family each: {calls}");
    let all = |w: &str| builds.iter().all(|b| b.contains(w));
    assert!(all(" --lib --examples --keep-going ") && !calls.contains("--bin"));
    // a note of each of the three, by which a task's tree gives up its own copy of `b`, and promotion's gives up none
    let notes = place.home.join(".cache/karo-sccache/stands");
    assert_eq!(std::fs::read_dir(&notes).unwrap().count(), 3);
    let copy = library(&world.target, "b", at(5), false);
    std::fs::write(world.target.join(ONE_PATH), "").unwrap();
    place.shared().began(&world);
    assert!(copy.exists());
    place.held(&["S1"], "t1");
    place.shared().began(&world);
    assert!(!copy.exists());
    place.held(&["check"], "t1");
    // the next run asks the cache for the one it was never asked for, and for no other
    entry(&place.shelf().join("oldest"), at(1), at(1));
    let later = world.map(|w| World {
        shared: place.shared(),
        ..w
    });
    std::thread::sleep(std::time::Duration::from_millis(20));
    let said = fill::filled(&later);
    assert!(said.contains("4 of the 4 libraries"), "{said}");
    let lines = place.lines(fill::STEP);
    assert_eq!(lines.len(), 2);
    let counts = (&lines[1]["libraries"], &lines[1]["standing"]);
    assert_eq!(counts, (&json!(4), &json!(4)));
    assert_eq!(lines[1]["asked"], json!(1));
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a green batch held back by a library that did not compile here, and a builder's run or a run by hand made to compile every one.
#[test]
fn a_library_that_does_not_compile_reds_no_promotion_and_no_other_run_fills_the_cache() {
    let place = Place::new(0, SERVED);
    let world = promotion(&place, 101);
    let reply = answer(&world, "test", &[], false);
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    let said = "; 4 of the crates' families did not compile whole, which fails nothing";
    assert!(reply.stdout.contains(said), "{}", reply.stdout);
    assert_eq!(place.lines(fill::STEP)[0]["code"], json!(1));
    std::fs::remove_file(world.target.join(BOOK)).unwrap();
    let by_hand = world.map(|w| World { own: None, ..w });
    assert_eq!(fill::filled(&by_hand), "");
    place.held(&["S1"], "t1");
    let task = by_hand.map(|w| World {
        own: Some("HEAD".to_owned()),
        shared: place.shared(),
        ..w
    });
    assert_eq!(fill::filled(&task), "");
    assert!(!task.target.join(BOOK).exists());
}

// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
// Catches a builder's own tool build left out: a server that ends with the step that began it, or one never stopped and its counts lost.
#[test]
fn a_launcher_s_build_is_told_the_cache_s_settings_and_its_end_writes_the_counts() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let step = |words: &[&str]| tool(&world, place.shared(), &own(words)).stdout;
    assert_eq!(step(&["on"]), "", "no run has begun here");
    world.shared.began(&world);
    assert_eq!(tool(&world, Shared::default(), &own(&["on"])).stdout, "");
    let said = step(&["on"]);
    let told: BTreeMap<&str, &str> = said.lines().filter_map(|l| l.split_once('=')).collect();
    let wrapper = world.target.join(WRAPPER);
    assert_eq!(told["RUSTC_WRAPPER"], wrapper.to_str().unwrap());
    assert_eq!(told["KARO_COMPILE_CACHE"], place.exe.to_str().unwrap());
    let socket = Path::new(told["SCCACHE_SERVER_UDS"]);
    let dir = socket.parent().unwrap();
    assert!(dir.is_dir(), "the server outlives the step");
    assert_eq!(place.asked(), ["--start-server"]);

    // a socket that is gone was no server's: nothing is asked of it
    assert_eq!(step(&["off", socket.to_str().unwrap()]), "");
    assert_eq!(place.lines(STEP).len(), 0);
    std::fs::write(socket, "").unwrap();
    assert_eq!(step(&["off", socket.to_str().unwrap()]), "");
    let lines = place.lines(STEP);
    assert_eq!((lines.len(), &lines[0]["hits"]), (1, &json!(7)));
    assert_eq!(place.asked().last().unwrap(), "--stop-server");
    assert!(!dir.exists());
    assert_eq!(step(&[]), "", "no word of it");
}
