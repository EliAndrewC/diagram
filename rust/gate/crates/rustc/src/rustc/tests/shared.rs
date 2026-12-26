// THE COMPILER CACHE OF A TASK'S FIRST BUILD (`shared.rs`): which run has it, what cargo is told, and what the run's end leaves. The cache
// program is a fake, answered in the test's own process.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_os::tempdir::{Held, TempDir};
use serde_json::{json, Value};

use super::phases::phases;
use super::{answer, fakes, own, scratch, World};
use crate::rustc::run::cargo_call;
use crate::rustc::shared::{version, Shared, FILE, MARK, ONE_PATH, STEP, WRAPPER};

const SERVED: &str =
    r#"{"stats":{"cache_hits":{"counts":{"Rust":7}},"cache_misses":{"counts":{"Rust":2}}}}"#;

// A tree with one crate, a home with the cache program installed, and the calls it was asked.
struct Place {
    root: TempDir,
    home: TempDir,
    exe: PathBuf,
}

impl Place {
    // Its program exits `code` where it is asked to start, and says `stats` of itself.
    fn new(code: i32, stats: &'static str) -> Self {
        let (root, home) = (scratch("shared-tree"), scratch("shared-home"));
        let krate = root.join("rust/a");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(krate.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
        std::fs::write(krate.join("src/lib.rs"), "").unwrap();
        let pin = include_str!("../../../../../../../scripts/container/sccache.pin");
        let bin = home.join(".cache/l7r-sccache").join(version(pin));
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

    fn shared(&self, target: &Path) -> Shared {
        Shared::of(&self.root, target, &self.home, &self.home)
    }

    fn world(&self) -> Held<World> {
        let world = fakes::world_of(&self.root, fakes::passes);
        let shared = self.shared(&world.target);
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

    fn lines(&self) -> Vec<Value> {
        let all = phases(&self.root).into_iter();
        all.filter(|l| l["step"] == STEP).collect()
    }
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
// Catches a setting lost: without the last one a tree is served a library with another tree's path in it (S158), and without
// `SCCACHE_CLIENT_SIDE` the compiles are the server's, not cargo's own.
#[test]
fn the_first_wide_build_is_given_the_cache_with_every_setting_it_is_sound_by() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let mut env = place.told(&world, &world.shared, &["test", "--no-run"]);
    let socket = env.remove("SCCACHE_SERVER_UDS").unwrap();
    assert!(
        socket.len() < 100,
        "a socket's path is cut at 108: {socket}"
    );
    let cache = place.home.join(".cache/l7r-sccache/cache");
    let wrapper = world.target.join(WRAPPER);
    let paths = format!("{}:{}", place.root.display(), world.target.display());
    let want = [
        ("L7R_COMPILE_CACHE", place.exe.to_str().unwrap()),
        ("RUSTC_WRAPPER", wrapper.to_str().unwrap()),
        ("SCCACHE_ALLOW_INCREMENTAL", "cache"),
        ("SCCACHE_BASEDIRS", &paths),
        (
            "SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS",
            "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,OUT_DIR",
        ),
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

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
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
    assert_eq!((place.asked().len(), place.lines().len()), (0, 0));
    assert!(!world.target.join(MARK).exists());
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
// Catches the cache kept on for a task's later builds, which it slows, and one never given to the next task.
#[test]
fn the_run_s_end_writes_its_counts_and_the_task_s_next_run_has_no_cache() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let has = || {
        let shared = place.shared(&world.target);
        let env = place.told(&world, &shared, &["check"]);
        env.contains_key("L7R_COMPILE_CACHE")
    };
    place.told(&world, &world.shared, &["check"]);
    // a run killed before its end leaves the next one first
    assert!(has());
    world.shared.ended(&world);
    let last = place.asked();
    let end = ["--show-stats --stats-format json", "--stop-server"];
    assert_eq!(last[last.len() - 2..], end);
    let lines = place.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(
        (&lines[0]["hits"], &lines[0]["misses"]),
        (&json!(7), &json!(2))
    );
    assert!(!has(), "the same task's second run");
    place.held(&["S2"], "t2");
    assert!(has(), "the next task's first");
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
#[test]
fn a_tree_no_task_holds_and_one_with_the_cache_off_or_not_installed_have_none() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let has = || {
        let shared = place.shared(&world.target);
        let env = place.told(&world, &shared, &["check"]);
        env.contains_key("L7R_COMPILE_CACHE")
    };
    for tasks in [&[][..], &["lane"], &["check"]] {
        place.held(tasks, "t1");
        assert!(!has(), "{tasks:?}");
    }
    place.held(&["S1"], "t1");
    assert!(has());
    std::fs::write(place.home.join(FILE), "off\n").unwrap();
    assert!(!has());
    std::fs::write(place.home.join(FILE), "on\n").unwrap();
    std::fs::remove_file(&place.exe).unwrap();
    assert!(!has());
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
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
    assert!(place.lines().is_empty());
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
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
    let shared = place.shared(&world.target);
    let world = world.map(|w| World { shared, ..w });
    let reply = answer(&world, "test", &own(&["rust/a"]), false);
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    world.shared.ended(&world);
    let calls = std::fs::read_to_string(world.target.join("wrapped")).unwrap();
    let (built, ran): (Vec<&str>, Vec<&str>) = calls.lines().partition(|l| l.contains("--no-run"));
    assert!(!built.is_empty() && !ran.is_empty(), "{calls}");
    assert!(built.iter().all(|l| l.starts_with("true ")), "{calls}");
    assert!(ran.iter().all(|l| l.starts_with("false ")), "{calls}");
    let lines = place.lines();
    assert_eq!(
        (&lines[0]["hits"], &lines[0]["misses"]),
        (&json!(0), &json!(0))
    );
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
// Catches a library left with its tree's path in it, whose bytes then differ from every other tree's and miss for all built on it: by a
// later build that goes without the wrapper, by one made before there was a wrapper, or by a wrapper that drops the compiler's words.
#[test]
fn every_compile_of_a_held_tree_writes_one_path_and_older_libraries_are_given_up_once() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let prints = world.target.join("debug/.fingerprint");
    std::fs::create_dir_all(prints.join("serde-1")).unwrap();
    place.told(&world, &world.shared, &["check"]);
    assert!(!prints.exists() && world.target.join(ONE_PATH).exists());
    world.shared.ended(&world);

    std::fs::create_dir_all(&prints).unwrap();
    let later = place.shared(&world.target);
    let env = place.told(&world, &later, &["test", "--no-run"]);
    assert!(prints.exists(), "given up once");
    let wrapper = &env["RUSTC_WRAPPER"];
    let said = |cache: &str| {
        let mut call = std::process::Command::new(wrapper);
        let out = call.env("L7R_COMPILE_CACHE", cache).args(["echo", "a b"]);
        String::from_utf8(out.output().unwrap().stdout).unwrap()
    };
    let (root, target) = (place.root.display(), world.target.display());
    let want = format!("a b --remap-path-prefix={root}=. --remap-path-prefix={target}=./target\n");
    assert_eq!(said(""), want);
    assert_eq!(said("echo"), format!("echo {want}"), "through the cache");
}

// Asserts RUST_BUILD_SETTINGS.first_build_shared.
// Catches a build lost to a target directory that cannot be written.
#[test]
fn a_wrapper_that_cannot_be_written_leaves_the_build_plain() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let world = world.map(|w| World {
        target: place.root.join("rust/a/Cargo.toml/target"),
        ..w
    });
    assert!(place.told(&world, &world.shared, &["check"]).is_empty());
    assert!(place.asked().is_empty());
}
