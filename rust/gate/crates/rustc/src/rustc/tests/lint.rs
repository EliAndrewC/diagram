// The lint's passes (feature 451 T325): a crate that names itself in its `[dev-dependencies]` is linted a third time with none read.
// And their lanes (feature 451 T355): a pass told to compile its crate alone - its own key standing in the target directory and no
// input newer than it - takes the small lane and never waits for a wide build slot; since 461 T258 a pass told wide takes the lane
// too, its telling deciding only whether its key is kept.
// And the lints a red pass named (feature 462 T580): its `lint` line carries each clippy lint that fired with its count.

use std::path::Path;

use super::super::{check, names_itself};
use super::alone::{fixture, lane_world, put, since, A_BUILDS_FROM_B};
use super::phases::phases;
use super::slot::{quick, quiet};
use super::{answer, calls, kept_crates, two_crates, world_with};
use crate::checks::scratch;
use crate::rustc::kept::alone::DIR;
use crate::rustc::slot::{take, Taken};
use crate::rustc::World;

// A fake cargo whose clippy calls fail while a file `fail` lies beside it.
const FAILS: &str = "[ \"$1\" = clippy ] && [ -f \"$(dirname \"$0\")/fail\" ] && exit 101\nexit 0";
pub(super) const SMALL: [&str; 2] = ["slot-tell 0", "slot-small 0"];
// A pass told wide, in the lane all the same (461 T258).
pub(super) const TOLD_WIDE: [&str; 2] = ["slot-tell 1", "slot-small 0"];

// Both wide slots under `dir`, held: a wide call of a lane world then runs without one at its ceiling, a `slot-wait 1` line.
pub(super) fn both_held(dir: &Path) -> [Taken; 2] {
    let held = [(); 2].map(|()| take(&quick(dir, 2), "held\n", &mut quiet));
    assert!(held.iter().all(|t| t.hold.is_some()));
    held
}

// One lint of crate `a` after an edit of its own source (`text` makes its code new, so no kept result stands): how it ended and
// the slot lines it wrote, a moment's wait in the lane left out (a slot just let go may read held, `slot.rs`).
pub(super) fn lint(world: &World, root: &Path, text: &str) -> (i32, Vec<String>) {
    let before = phases(root).len();
    let code = format!("pub const N: &str = \"{text}\";\n");
    std::fs::write(root.join("rust/a/src/lib.rs"), code).unwrap();
    let code = answer(world, "lint", &["rust/a".to_owned()], false).code;
    let mut slots = since(root, before);
    slots.retain(|l| l != "slot-wait 0");
    (code, slots)
}

// The clippy calls a world's fake cargo noted, whole.
fn clippy(world: &World) -> Vec<String> {
    let mut said = calls(world);
    said.retain(|c| c.starts_with("clippy "));
    said
}

// `n` passes, each with the slot lines `each`.
pub(super) fn passes_of(n: usize, each: [&str; 2]) -> Vec<String> {
    each.repeat(n).iter().map(|l| (*l).to_owned()).collect()
}

// The clippy calls a world's fake cargo noted, each up to its manifest.
fn passes(world: &World) -> Vec<String> {
    let cut = |c: &String| c.split(" --manifest-path").next().map(str::to_owned);
    calls(world).iter().filter_map(cut).collect()
}

#[test]
fn a_crate_that_names_itself_is_linted_a_third_time_with_no_dev_dependency_read() {
    let (root, a, b) = two_crates();
    let itself = "[package]\nname = \"a\"\n\n[dev-dependencies]\nb = { path = \"../b\" }\na = { path = \".\", features = [\"kit\"] }\n\n[lints]\n";
    let another = "[package]\nname = \"b\"\n\n[dependencies]\nc = { path = \".\" }\n\n[dev-dependencies]\na = { path = \"../a\" }\n";
    std::fs::write(&a, itself).unwrap();
    std::fs::write(&b, another).unwrap();
    assert!(names_itself(&a));
    assert!(!names_itself(&b));
    assert!(!names_itself(&root.join("rust/none/Cargo.toml")));
    let world = world_with(&root, "exit 0");
    assert_eq!(check(&world, "lint", &b, false).code, 0);
    let two = [
        "clippy --quiet --all-targets --message-format=json-render-diagnostics",
        "clippy --quiet --all-targets --all-features --message-format=json-render-diagnostics",
    ];
    assert_eq!(passes(&world), two);
    assert_eq!(check(&world, "lint", &a, false).code, 0);
    assert_eq!(
        passes(&world)[2..],
        [
            two[0],
            two[1],
            "clippy --quiet --lib --message-format=json-render-diagnostics"
        ]
    );
    assert!(calls(&world)[4].ends_with("rust/a/Cargo.toml -- -D warnings --no-deps"));
    // a pass that fails is the answer, and no later pass runs
    let red = world_with(&root, "exit 1");
    assert_eq!(check(&red, "lint", &a, false).code, 1);
    assert_eq!(passes(&red), [two[0]]);
}

#[test]
fn a_lint_told_alone_takes_the_lane_at_each_pass_while_both_wide_slots_are_held() {
    let (root, a) = fixture();
    let dir = scratch("lint-lane");
    let world = lane_world(&root, "exit 0", &dir);
    let _held = both_held(&dir);
    // the first lint in a target directory: each pass told wide, in the lane all the same (461 T258), its key kept where it passes
    assert_eq!(lint(&world, &root, "one"), (0, passes_of(2, TOLD_WIDE)));
    let keys = world.target.join(DIR);
    assert!(keys.join("rust_a-lint--all-targets").is_file());
    assert!(keys
        .join("rust_a-lint--all-targets--all-features")
        .is_file());
    // the crate's own edit: each pass takes the lane and asks no wide slot, its words whole
    assert_eq!(lint(&world, &root, "two"), (0, passes_of(2, SMALL)));
    let signed = std::fs::read_to_string(dir.join("small-0")).unwrap();
    assert!(signed.ends_with("cargo clippy --quiet\n"));
    let said = clippy(&world);
    assert_eq!(said.len(), 4);
    assert!(said
        .iter()
        .all(|c| c.ends_with("rust/a/Cargo.toml -- -D warnings --no-deps")));
    assert_eq!(phases(&root).pop().unwrap()["step"], "lint");
    // a pass's key is its own words': the test build's key in the same directory tells a lint nothing
    std::fs::remove_dir_all(&keys).unwrap();
    assert!(a.is_file());
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    assert!(keys.join("rust_a-test").is_file());
    assert_eq!(lint(&world, &root, "three"), (0, passes_of(2, TOLD_WIDE)));
}

#[test]
fn a_lint_told_wide_takes_the_lane_and_never_a_wide_slot() {
    // 461 T258: a pass told wide (the first in a target directory) is still serial - 1.2 threads mean in 461 T249 - so it takes the
    // lane: with both wide slots held it writes no `slot-wait 1`, only its telling and its `slot-small 0`, and keeps its key
    let (root, _) = fixture();
    let dir = scratch("lint-told-wide");
    let world = lane_world(&root, "exit 0", &dir);
    let _held = both_held(&dir);
    assert_eq!(lint(&world, &root, "one"), (0, passes_of(2, TOLD_WIDE)));
    assert!(world
        .target
        .join(DIR)
        .join("rust_a-lint--all-targets")
        .is_file());
    let signed = std::fs::read_to_string(dir.join("small-0")).unwrap();
    assert!(signed.ends_with("cargo clippy --quiet\n"));
    // a lint `check` runs, told nothing: the lane too
    let manifest = root.join("rust/a/Cargo.toml");
    let before = phases(&root).len();
    assert_eq!(check(&world, "lint", &manifest, false).code, 0);
    let mut slots = since(&root, before);
    slots.retain(|l| l != "slot-wait 0");
    assert_eq!(slots, ["slot-small 0", "slot-small 0"]);
}

#[test]
fn a_changed_dependency_tells_the_lint_wide_and_a_red_pass_told_alone_keeps_its_key() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide");
    let world = lane_world(&root, FAILS, &dir);
    let _held = both_held(&dir);
    assert_eq!(lint(&world, &root, "one"), (0, passes_of(2, TOLD_WIDE)));
    assert_eq!(lint(&world, &root, "two"), (0, passes_of(2, SMALL)));
    // a dependency's content: told wide, and the lint after it told alone again
    std::fs::write(root.join("rust/b/src/lib.rs"), "pub const M: u8 = 1;\n").unwrap();
    assert_eq!(lint(&world, &root, "three"), (0, passes_of(2, TOLD_WIDE)));
    assert_eq!(lint(&world, &root, "four"), (0, passes_of(2, SMALL)));
    // a dependency's time alone, its content as it was (a file put back)
    std::fs::write(root.join("rust/b/src/lib.rs"), "pub const M: u8 = 1;\n").unwrap();
    assert_eq!(lint(&world, &root, "five"), (0, passes_of(2, TOLD_WIDE)));
    // a red pass told alone stops the lint and keeps its key: no dependency moved, so the next lint is told alone again
    std::fs::write(world.target.join("fail"), "").unwrap();
    assert_eq!(lint(&world, &root, "six"), (1, passes_of(1, SMALL)));
    std::fs::remove_file(world.target.join("fail")).unwrap();
    assert_eq!(lint(&world, &root, "seven"), (0, passes_of(2, SMALL)));
    // a red pass told wide keeps no key of its own: the next lint's first pass is told wide still
    put(
        &root,
        "rust/a/Cargo.toml",
        &format!("{A_BUILDS_FROM_B}serde = \"1\"\n"),
    );
    std::fs::write(world.target.join("fail"), "").unwrap();
    assert_eq!(lint(&world, &root, "eight"), (1, passes_of(1, TOLD_WIDE)));
    std::fs::remove_file(world.target.join("fail")).unwrap();
    assert_eq!(lint(&world, &root, "nine"), (0, passes_of(2, TOLD_WIDE)));
    // a fresh run's lint is told like any other: cargo's fingerprints know nothing of it
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    assert_eq!(lint(&fresh, &root, "ten"), (0, passes_of(2, SMALL)));
}

#[test]
fn all_three_passes_of_a_crate_that_names_itself_take_the_lane_each_by_its_own_key() {
    let (root, _) = fixture();
    let itself = format!(
        "{A_BUILDS_FROM_B}\n[dev-dependencies]\na = {{ path = \".\", features = [\"kit\"] }}\n"
    );
    put(&root, "rust/a/Cargo.toml", &itself);
    let dir = scratch("lint-three");
    let world = lane_world(&root, "exit 0", &dir);
    let _held = both_held(&dir);
    assert_eq!(lint(&world, &root, "one"), (0, passes_of(3, TOLD_WIDE)));
    assert_eq!(lint(&world, &root, "two"), (0, passes_of(3, SMALL)));
    let said = clippy(&world);
    assert!(said[5].starts_with(
        "clippy --quiet --lib --message-format=json-render-diagnostics --manifest-path"
    ));
    // each pass by its own keys: with the third's gone, the first two are told alone and the third wide
    let keys = world.target.join(DIR);
    let third = keys.join("rust_a-lint--lib");
    std::fs::remove_file(&third).unwrap();
    for key in std::fs::read_dir(keys.join("units")).unwrap().flatten() {
        if key.path().display().to_string().ends_with("-lint--lib") {
            std::fs::remove_file(key.path()).unwrap();
        }
    }
    let mixed = [passes_of(2, SMALL), passes_of(1, TOLD_WIDE)].concat();
    assert_eq!(lint(&world, &root, "three"), (0, mixed));
    assert!(third.is_file());
}

#[test]
fn a_lint_outside_a_repository_is_told_nothing_and_takes_the_lane() {
    let (root, _, _) = two_crates();
    let dir = scratch("lint-no-repository");
    let world = lane_world(&root, "exit 0", &dir);
    let _held = both_held(&dir);
    // no content id is read there, so a key would hold no file and stand whatever moved
    let lane: Vec<String> = vec!["slot-small 0".to_owned(); 2];
    assert_eq!(lint(&world, &root, "one"), (0, lane.clone()));
    assert_eq!(lint(&world, &root, "two"), (0, lane));
    assert!(!world.target.join(DIR).exists());
}

// A fake cargo whose clippy calls print the file `said` beside it on stderr and fail.
const SAYS: &str =
    "[ \"$1\" = clippy ] && { cat \"$(dirname \"$0\")/said\" >&2; exit 101; }\nexit 0";

// A red pass's stderr as clippy 0.1.87 rendered it under `--quiet --message-format=json-render-diagnostics` (observed 2026-11-28 on a
// scratch crate, cut to the lines that matter): five clippy diagnostics of three lints, each with its link; a lint of the compiler's
// own, which has none. Put in by hand: one link under a release's path where clippy wrote `master`, and three lines that are no
// clippy link - a source line quoting one, a help line with no anchor, an anchor with no name.
const RED: &str = r"error: binding's name is too similar to existing binding
 --> src/lib.rs:6:23
  |
6 |     let coat = 1; let cost = 2; // https://rust-lang.github.io/rust-clippy/master/index.html#quoted
  |                       ^^^^
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#similar_names
  = note: `-D clippy::similar-names` implied by `-D clippy::pedantic`
  = help: to override `-D clippy::pedantic` add `#[allow(clippy::similar_names)]`

error: unused variable: `unused`
 --> src/lib.rs:5:9
  = note: `-D unused-variables` implied by `-D warnings`
  = help: for further information visit https://doc.rust-lang.org/no-anchor
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#

error: this function could have a `#[must_use]` attribute
 --> src/lib.rs:2:1
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#must_use_candidate
  = note: `-D clippy::must-use-candidate` implied by `-D clippy::pedantic`

error: casting to the same type is unnecessary (`u32` -> `u32`)
 --> src/lib.rs:7:5
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.87.0/index.html#unnecessary_cast

error: casting to the same type is unnecessary (`u32` -> `u32`)
 --> src/lib.rs:7:5
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#unnecessary_cast

error: this function could have a `#[must_use]` attribute
 --> src/lib.rs:9:1
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#must_use_candidate

error: could not compile `a` (lib) due to 6 previous errors
";

#[test]
fn a_red_lints_line_names_each_clippy_lint_that_fired_with_its_count() {
    let (root, ..) = kept_crates();
    let world = world_with(&root, SAYS);
    let line = |text: &str| {
        let code = lint(&world, &root, text).0;
        let last = phases(&root).pop().unwrap();
        assert_eq!(last["step"], "lint");
        (code, last["lints"].clone())
    };
    std::fs::write(world.target.join("said"), RED).unwrap();
    let named =
        serde_json::json!({"must_use_candidate": 2, "similar_names": 1, "unnecessary_cast": 2});
    assert_eq!(line("one"), (1, named));
    // a red pass that names no clippy lint - a compile error, a lint of the compiler's own - says so with an empty list
    let hard = "error[E0308]: mismatched types\nerror: could not compile `a` (lib) due to 1 previous error\n";
    std::fs::write(world.target.join("said"), hard).unwrap();
    assert_eq!(line("two"), (1, serde_json::json!({})));
    // a function too long is told how it is mended, which clippy's words do not say (497 T37), and no other lint is
    std::fs::write(
        world.target.join("said"),
        "= help: for further information visit https://x/index.html#too_many_lines\n",
    )
    .unwrap();
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "pub const N: &str = \"long\";\n",
    )
    .unwrap();
    let said = answer(&world, "lint", &["rust/a".to_owned()], false);
    let said = format!("{}{}", said.stdout, said.stderr);
    assert!(
        said.contains("too_many_lines: 1 function(s) too long: name its steps"),
        "{said}"
    );
    std::fs::write(world.target.join("said"), RED).unwrap();
    let said = answer(&world, "lint", &["rust/a".to_owned()], false);
    assert!(!said.stderr.contains("too long"), "{}", said.stderr);
    // a green lint's line carries no list
    let green = world_with(&root, "exit 0");
    assert_eq!(lint(&green, &root, "three").0, 0);
    assert_eq!(
        phases(&root).pop().unwrap()["lints"],
        serde_json::Value::Null
    );
}

// A fake clippy over crate `a` built on a red `b` (468 T109): asked for the dependencies' lints too (no `--no-deps` after `--`), it
// stops at `b`'s own denials as clippy 0.1.87 did (observed 2026-12-03 on a scratch workspace: `b` under `[lints.clippy] pedantic =
// deny` with a `doc_markdown`, `a` with a seeded `needless_return`), and `a`'s lint is never reached; with the crate alone, `a`'s own.
const BEHIND_A_RED_ROOT: &str = r#"[ "$1" = clippy ] || exit 0
case " $* " in
  *" -- "*" --no-deps "*) printf '%s\n' 'error: unneeded `return` statement' '  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#needless_return' 'error: could not compile `a` (lib) due to 1 previous error' >&2 ;;
  *) printf '%s\n' 'error: item in documentation is missing backticks' '  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#doc_markdown' 'error: could not compile `b` (lib) due to 1 previous error' >&2 ;;
esac
exit 101"#;

#[test]
fn a_crate_s_lint_names_its_own_lints_while_a_crate_it_builds_on_is_red() {
    // lane-124: ~40 crates 'could not compile' behind l7r_shared's own denials, and a seeded needless_return never showed
    let (root, ..) = kept_crates();
    let world = world_with(&root, BEHIND_A_RED_ROOT);
    assert_eq!(lint(&world, &root, "one").0, 1);
    let last = phases(&root).pop().unwrap();
    assert_eq!(last["lints"], serde_json::json!({"needless_return": 1}));
    // the dependency's lints are its own lint's to name, never its dependents'
    assert!(clippy(&world)
        .iter()
        .all(|c| c.ends_with("rust/a/Cargo.toml -- -D warnings --no-deps")));
}
