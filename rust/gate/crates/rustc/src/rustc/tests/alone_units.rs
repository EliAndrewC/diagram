// THE EXPRESS LANE'S SHORT JOBS (489 T47): a crate whose changed dependency another crate's build already compiled is told alone; a
// build with nothing to compile takes no slot and no token; `check --dependents` is told as a test build is.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_base::poll::until;
use l7r_base::tempdir::TempDir;

use super::alone::{fixture, lane_world, put, since, A_BUILDS_FROM_B};
use super::phases::phases;
use super::pool::comes_to;
use super::slot::{quick, quiet};
use super::{calls, dispatch, Reads, World};
use crate::checks::scratch;
use crate::rustc::kept::alone::DIR;
use crate::rustc::slot::{take, Slots};
use crate::rustc::{Kept, Told};

const ARGS: [&str; 2] = ["test", "--no-run"];

// `a` and `c`, each building from `b`, `c` a crate of `a`'s family (`rust/a/`) as the gate's crates are of `rust/gate/`.
fn siblings() -> (TempDir, PathBuf, PathBuf) {
    let (root, a) = fixture();
    let c = beside(
        &root,
        "rust/a/c",
        &A_BUILDS_FROM_B.replace("../b", "../../b"),
    );
    (root, a, c)
}

// A crate at `dir` whose manifest is `text`.
fn beside(root: &Path, dir: &str, text: &str) -> PathBuf {
    std::fs::create_dir_all(root.join(dir).join("src")).unwrap();
    put(root, &format!("{dir}/Cargo.toml"), text);
    put(root, &format!("{dir}/src/lib.rs"), "//! beside\n");
    root.join(dir).join("Cargo.toml")
}

fn told(world: &World, m: &Path) -> Told {
    let kept = Kept::read(world, "test", Reads::Tests, &[m.to_path_buf()]);
    Told::of(world, "test", m, &kept, &ARGS)
}

fn build(world: &World, m: &Path) -> i32 {
    told(world, m).cargo(world, &ARGS, m).code
}

// `b` edited now, past every build before it.
fn edit_b(root: &Path, text: &str) {
    std::fs::write(root.join("rust/b/src/lib.rs"), text).unwrap();
}

#[test]
fn a_dependency_another_crate_s_build_compiled_is_fresh_for_the_next_crate() {
    let (root, a, c) = siblings();
    let dir = scratch("units-fresh");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!((build(&world, &a), build(&world, &c)), (0, 0));
    edit_b(&root, "pub const M: u8 = 1;\n");
    assert!(!told(&world, &a).alone() && !told(&world, &c).alone());
    // `a`'s build compiles `b` and `a`; `c`'s after it compiles `c` alone
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &c).alone());
    // `b` moved again, its content or its time alone: neither
    edit_b(&root, "pub const M: u8 = 2;\n");
    assert!(!told(&world, &c).alone());
    assert_eq!(build(&world, &a), 0);
    let b = std::fs::File::options()
        .write(true)
        .open(root.join("rust/b/src/lib.rs"))
        .unwrap();
    b.set_modified(SystemTime::now()).unwrap();
    assert!(!told(&world, &c).alone());
}

// 499 T45: what only `b`'s own tests compile and its notes no crate built on it compiles, so their move leaves `a` nothing to
// compile and `b` its own tests; a build script may read any file, so then every one counts.
#[test]
fn a_dependency_s_test_files_and_notes_move_no_dependent_s_telling() {
    let (root, a) = fixture();
    let b = root.join("rust/b/Cargo.toml");
    for (path, text) in [
        ("rust/b/src/lib.rs", "#[cfg(test)]\nmod tests;\n"),
        ("rust/b/src/tests.rs", "#[test]\nfn t() {}\n"),
        ("rust/b/tests/it.rs", "#[test]\nfn it() {}\n"),
        ("rust/b/CLAUDE.md", "# b\n"),
    ] {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        put(&root, path, text);
    }
    let dir = scratch("units-tests");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!((build(&world, &a), build(&world, &b)), (0, 0));
    assert!(!told(&world, &a).compiles() && !told(&world, &b).compiles());
    let moved = |path: &str| std::fs::write(root.join(path), "// moved\n").unwrap();
    for path in [
        "rust/b/src/tests.rs",
        "rust/b/tests/it.rs",
        "rust/b/CLAUDE.md",
    ] {
        moved(path);
    }
    assert!(!told(&world, &a).compiles());
    let own = told(&world, &b);
    assert!(own.compiles() && own.alone());
    // its library moved: `a`'s build compiles `b`
    edit_b(&root, "#[cfg(test)]\nmod tests;\npub const M: u8 = 1;\n");
    assert!(!told(&world, &a).alone());
    // a build script, beside the manifest or named in it
    for (path, text) in [
        ("rust/b/build.rs", "fn main() {}\n"),
        ("rust/b/Cargo.toml", "[package]\nbuild = \"gen.rs\"\n"),
    ] {
        put(&root, path, text);
        assert_eq!(build(&world, &a), 0);
        assert!(!told(&world, &a).compiles());
        moved("rust/b/CLAUDE.md");
        assert!(!told(&world, &a).alone());
        let _ = std::fs::remove_file(root.join("rust/b/build.rs"));
    }
}

// A crate of another family builds `b` with features of its own (the guard's `test-env`), so `a`'s build of `b` is not its.
#[test]
fn a_dependency_another_family_s_build_compiled_is_not_fresh() {
    let (root, a, _) = siblings();
    let d = beside(&root, "rust/d", A_BUILDS_FROM_B);
    let dir = scratch("units-family");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!((build(&world, &a), build(&world, &d)), (0, 0));
    edit_b(&root, "pub const M: u8 = 1;\n");
    assert_eq!(build(&world, &a), 0);
    assert!(!told(&world, &d).alone());
    assert_eq!(build(&world, &d), 0);
    put(&root, "rust/d/src/lib.rs", "//! moved\n");
    assert!(told(&world, &d).alone());
}

#[test]
fn a_build_with_nothing_to_compile_takes_no_slot_while_every_place_is_held() {
    let (root, a, _) = siblings();
    let dir = scratch("units-current");
    let world = lane_world(&root, "echo jobs=$CARGO_BUILD_JOBS\nexit 0", &dir);
    assert_eq!(build(&world, &a), 0);
    let wide = quick(&dir, 2);
    let held = [
        take(&wide, "one\n", &mut quiet),
        take(&wide, "two\n", &mut quiet),
    ];
    assert!(held.iter().all(|t| t.hold.is_some()));
    let before = phases(&root).len();
    let ran = told(&world, &a).cargo(&world, &ARGS, &a);
    assert_eq!((ran.code, ran.stdout.as_str()), (0, "jobs=1\n"));
    assert_eq!(since(&root, before), ["slot-tell 2"]);
    // the crate's own edit: the lane
    put(&root, "rust/a/src/lib.rs", "//! moved\n");
    let before = phases(&root).len();
    assert_eq!(build(&world, &a), 0);
    assert_eq!(since(&root, before), ["slot-tell 0", "slot-small 0"]);
    // and that build kept the crate's own sources: nothing to compile again
    let before = phases(&root).len();
    assert_eq!(build(&world, &a), 0);
    assert_eq!(since(&root, before), ["slot-tell 2"]);
}

#[test]
fn a_dependent_s_check_takes_the_lane_once_another_s_compiled_what_moved() {
    let (root, _, _) = siblings();
    let dir = scratch("units-check");
    let world = lane_world(&root, "exit 0", &dir);
    let args = ["check", "--dependents", "--crate", "rust/b"].map(str::to_owned);
    let check = || {
        let before = phases(&root).len();
        let done = dispatch(&world, &args);
        assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
        since(&root, before)
    };
    // the first time neither crate has a build behind it: the first compiles `b` for both (497 T46)
    assert_eq!(check(), ["slot-tell 1", "slot-tell 0", "slot-small 0"]);
    edit_b(&root, "pub const M: u8 = 1;\n");
    assert_eq!(check(), ["slot-tell 1", "slot-tell 0", "slot-small 0"]);
    assert_eq!(
        calls(&world)
            .iter()
            .filter(|c| c.starts_with("check "))
            .count(),
        4
    );
}

#[test]
fn a_lane_build_starts_on_a_token_no_long_build_takes() {
    let home = scratch("units-express");
    let dir = home.join(".cache/l7r-build-slots");
    let (wide, small) = (Slots::of(&|_| None, &home), Slots::small(&|_| None, &home));
    let (wide, small) = (wide.pool.unwrap(), small.pool.unwrap());
    // the long builds take every token they may: four, the critical path's two and the lane's two kept back
    let long: Vec<_> = std::iter::from_fn(|| wide.take_free()).collect();
    assert_eq!(long.len(), 4);
    // a build in each of the lane's places starts at once on one kept for it; a third waits, and none grows by them
    let first = [small.take_first(None).0, small.take_first(None).0];
    assert!(first.iter().all(Option::is_some));
    assert!(small.take_first(None).0.is_none());
    drop(first);
    // (a lock let go can read held a moment more, `comes_to`)
    assert!(comes_to(&dir, 8, 4));
    assert!(small.take_free().is_none() && wide.take_first(None).0.is_none());
    // with a common token free the lane's first is that one, its own left for the next
    drop(long);
    assert!(comes_to(&dir, 8, 0));
    let first = small.take_first(None).0;
    assert!(first.is_some());
    // a common token held a moment more, as a child another test forks holds a copy of a look's lock until its exec, let go 50 ms
    // on: the long builds have their three only then (the correctness tier's check-3342 red, repair r654)
    let copy = wide.take_free();
    assert!(copy.is_some());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        drop(copy);
    });
    let mut rest = Vec::new();
    assert!(until(
        Duration::from_secs(5),
        Duration::from_millis(5),
        || {
            rest.extend(wide.take_free());
            rest.len() == 3
        }
    ));
    assert!(wide.take_free().is_none());
    assert!(small.take_first(None).0.is_some());
}

// A build that passes with its keys' directory dropped under it (a healed link's, `stale.rs`) keeps none, its dependencies' either.
#[test]
fn a_passing_build_whose_keys_were_dropped_under_it_keeps_none() {
    let (root, a, _) = siblings();
    let dir = scratch("units-dropped");
    let world = lane_world(&root, "exit 0", &dir);
    let keys = world.target.join(DIR);
    let done = told(&world, &a).keeping("new", || {
        assert!(keys.join("rust_a-test.new").is_file());
        std::fs::remove_dir_all(&keys).unwrap();
        ("built", true)
    });
    assert_eq!(done, "built");
    assert!(!keys.exists());
    assert!(!told(&world, &a).alone());
}

// The last telling's line: its code, and why it was told wide.
fn last_tell(root: &Path) -> (i64, Vec<String>) {
    let tell = phases(root)
        .into_iter()
        .rfind(|l| l["step"] == "slot-tell")
        .unwrap();
    let why = tell["wide"].as_array().map_or(Vec::new(), |w| {
        w.iter().map(|v| v.as_str().unwrap().to_owned()).collect()
    });
    (tell["code"].as_i64().unwrap(), why)
}

// 497 T46: a crate with no build of its own behind it, or whose own key a workspace file's move left behind, is told by what the
// family's builds compiled since.
#[test]
fn a_crate_with_no_standing_key_of_its_own_is_told_by_its_family_s_builds() {
    let (root, a, c) = siblings();
    let dir = scratch("units-no-record");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &c).alone());
    assert_eq!(build(&world, &c), 0);
    // the lockfile moved: neither stands until one of the two is built
    put(&root, "rust/Cargo.lock", "moved\n");
    assert!(!told(&world, &a).alone() && !told(&world, &c).alone());
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &c).alone());
    // rewritten at the same content: the same
    std::fs::write(root.join("rust/Cargo.lock"), "moved\n").unwrap();
    assert!(!told(&world, &c).alone());
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &c).alone());
}

// An outside crate no build of the family compiled is no crate alone; one a sibling named by the same words is.
#[test]
fn an_outside_crate_is_fresh_only_where_the_family_built_it_by_the_same_words() {
    let (root, a, c) = siblings();
    let dir = scratch("units-outside");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!(build(&world, &a), 0);
    let named = |dir: &str, b: &str, outside: &str| {
        let text = format!(
            "[package]\n[dependencies]\nb = {{ path = \"{b}\" }}\n\n# its own\n{outside}\n"
        );
        put(&root, &format!("{dir}/Cargo.toml"), &text);
    };
    named("rust/a/c", "../../b", "serde = \"1\"");
    assert!(!told(&world, &c).alone());
    assert_eq!(
        last_tell(&root),
        (1, vec!["serde = \"1\": no record".to_owned()])
    );
    named("rust/a", "../b", "serde = \"1\"");
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &c).alone());
    // other features are another build of it
    named(
        "rust/a/c",
        "../../b",
        "serde = { version = \"1\", features = [\"rc\"] }",
    );
    assert!(!told(&world, &c).alone());
    // a table of its own is its name and its words
    named(
        "rust/a/c",
        "../../b",
        "[dependencies.serde]\nversion = \"1\"",
    );
    assert!(!told(&world, &c).alone());
}

// A crate's own build compiles the library its dependents link, so the first of them after its edit is told alone.
#[test]
fn a_crate_s_own_build_compiles_its_library_for_its_dependents() {
    let (root, a) = fixture();
    let inner = beside(&root, "rust/a/inner", "[package]\n");
    let from_inner = "[package]\n[dependencies]\ninner = { path = \"inner\" }\n";
    put(&root, "rust/a/Cargo.toml", from_inner);
    let dir = scratch("units-own-library");
    let world = lane_world(&root, "exit 0", &dir);
    assert_eq!(build(&world, &a), 0);
    std::fs::write(
        root.join("rust/a/inner/src/lib.rs"),
        "pub const M: u8 = 1;\n",
    )
    .unwrap();
    assert!(!told(&world, &a).alone());
    assert_eq!(build(&world, &inner), 0);
    assert!(told(&world, &a).alone());
}

#[test]
fn a_wide_telling_says_which_key_did_not_stand_and_how() {
    let (root, a, _) = siblings();
    let dir = scratch("units-why");
    let world = lane_world(&root, "exit 0", &dir);
    let says = |why: &str| {
        assert!(!told(&world, &a).alone());
        assert_eq!(last_tell(&root), (1, vec![format!("rust/b: {why}")]));
    };
    assert!(!told(&world, &a).alone());
    let (code, why) = last_tell(&root);
    assert_eq!(
        (code, why[0].as_str(), why.len()),
        (1, "rust/b: no record", 2)
    );
    assert_eq!(build(&world, &a), 0);
    assert!(told(&world, &a).alone());
    assert_eq!(last_tell(&root), (2, Vec::new()));
    edit_b(&root, "pub const M: u8 = 1;\n");
    says("its sources moved");
    assert_eq!(build(&world, &a), 0);
    edit_b(&root, "pub const M: u8 = 1;\n");
    says("a file's time");
    assert_eq!(build(&world, &a), 0);
    put(&root, "rust/Cargo.lock", "x\n");
    assert!(!told(&world, &a).alone());
    let moved = "a workspace file, the compiler or the build's words moved";
    assert_eq!(last_tell(&root).1[0], format!("rust/b: {moved}"));
}

// Past three, the line counts the rest.
#[test]
fn a_wide_telling_names_three_keys_and_counts_the_rest() {
    let (root, a) = fixture();
    let outside =
        "[package]\n[dependencies]\nu = \"1\"\nv = \"1\"\nw = \"1\"\nx = \"1\"\ny = \"1\"\n";
    put(&root, "rust/a/Cargo.toml", outside);
    let dir = scratch("units-why-many");
    let world = lane_world(&root, "exit 0", &dir);
    assert!(!told(&world, &a).alone());
    let (_, why) = last_tell(&root);
    assert_eq!((why.len(), why[3].as_str()), (4, "2 more"));
}

// An outside crate a dependency alone names is kept by the build that compiled it, so a sibling that comes to name it by the same
// words is told alone.
#[test]
fn an_outside_crate_a_dependency_names_is_kept_for_the_family() {
    let (root, a, c) = siblings();
    let dir = scratch("units-dependency-outside");
    let world = lane_world(&root, "exit 0", &dir);
    let outside = "serde = \"1\"\n";
    let b = format!("[package]\n[dependencies]\n{outside}");
    put(&root, "rust/b/Cargo.toml", &b);
    assert_eq!(build(&world, &a), 0);
    let own = A_BUILDS_FROM_B.replace("../b", "../../b");
    put(&root, "rust/a/c/Cargo.toml", &format!("{own}{outside}"));
    assert!(told(&world, &c).alone(), "{:?}", last_tell(&root));
}
