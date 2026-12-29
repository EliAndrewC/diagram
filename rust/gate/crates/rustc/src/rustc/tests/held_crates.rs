// The crates whose work is held: while the clone's record reads their knob `off`, a run of them builds and tests nothing, a line naming the
// knob says so, and `on` restores them. The project, its crates and its list are made up.

use std::path::Path;

use super::{answer, calls, two_crates, world_with};
use crate::rustc::held_crates::kept;

// `rust/a`, `rust/b` and two crates the project lists as held by `validation`, in a clone with its own git directory whose record holds that knob at `state`.
fn clone(state: &str) -> karo_os::tempdir::TempDir {
    let (root, ..) = two_crates();
    for dir in ["rust/drawn", "rust/rolled"] {
        std::fs::create_dir_all(root.join(dir).join("src")).unwrap();
        std::fs::write(root.join(dir).join("Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(root.join(dir).join("src/lib.rs"), "// x\n").unwrap();
    }
    super::fakes::held(&root);
    let body = format!("{{\"validation\": {{\"state\": \"{state}\", \"why\": \"w\"}}}}");
    karo_os::testkit::knobs::write(&root, &body);
    list(
        &root,
        "\"validation rust/drawn\", \"validation rust/rolled\"",
    );
    root
}

// The project's list of held crates, `lines` its texts.
fn list(root: &Path, lines: &str) {
    let text = format!("[lists]\nheld-crates = [{lines}]\n");
    karo_gate_core::ci::fixtures::put(root, karo_project::FILE, &text);
}

fn named(dirs: &[&str]) -> Vec<String> {
    dirs.iter().map(|d| (*d).to_owned()).collect()
}

// Asserts HELD_CODE_LEFT_UNCHECKED.held_code_left_out.
#[test]
fn a_change_of_held_crates_alone_builds_and_tests_nothing_while_off() {
    let root = clone("off");
    let world = world_with(&root, "exit 0");
    let done = answer(
        &world,
        "test",
        &named(&["rust/drawn", "rust/rolled"]),
        false,
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains(
            "rust-checks: validation off: the Rust checks of rust/drawn, rust/rolled skipped"
        ),
        "{}",
        done.stdout
    );
    // no cargo was asked anything: nothing built, nothing tested
    assert!(calls(&world).is_empty(), "{:?}", calls(&world));
    // every crate: the others alone
    let all = answer(&world, "dead", &[], false);
    assert!(
        all.stdout.contains("dead clean on 2 crate(s)"),
        "{}",
        all.stdout
    );
    assert!(
        all.stdout.contains("rust/drawn, rust/rolled skipped"),
        "{}",
        all.stdout
    );
}

// Asserts HELD_CODE_LEFT_UNCHECKED.held_code_left_out.
#[test]
fn on_restores_the_held_crates() {
    let root = clone("on");
    let world = world_with(&root, "exit 0");
    let done = answer(&world, "dead", &named(&["rust/drawn"]), false);
    assert!(
        done.stdout.contains("dead clean on 1 crate(s)"),
        "{}",
        done.stdout
    );
    assert!(!done.stdout.contains("validation"), "{}", done.stdout);
    let all = answer(&world, "dead", &[], false);
    assert!(
        all.stdout.contains("dead clean on 4 crate(s)"),
        "{}",
        all.stdout
    );
}

// Catches the folders held in this code again, where the project names them; a crate left out by a knob that is another's, or by one that cannot be read.
// Asserts HELD_CODE_LEFT_UNCHECKED.held_code_left_out.
// Asserts HELD_CODE_LEFT_UNCHECKED.no_record_is_on.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn each_crate_is_left_out_by_its_own_knob_alone() {
    let root = clone("off");
    let found = |dirs: &[&str]| -> Vec<_> {
        let manifest = |d: &&str| root.join(d).join("Cargo.toml");
        dirs.iter().map(manifest).collect()
    };
    let all = ["rust/a", "rust/drawn", "rust/rolled", "rust/b"];
    let (left, said) = kept(&root, found(&all));
    assert_eq!(left, found(&["rust/a", "rust/b"]));
    assert!(said.contains("of rust/drawn, rust/rolled skipped (make tiers SET=validation=on"));
    // the one crate behind another knob, which is on, and behind a word that is no knob
    list(
        &root,
        "\"validation rust/drawn\", \"no-such-knob rust/rolled\"",
    );
    assert_eq!(
        kept(&root, found(&all)).0,
        found(&["rust/a", "rust/rolled", "rust/b"])
    );
    // a clone that holds none
    list(&root, "");
    assert_eq!(kept(&root, found(&all)), (found(&all), String::new()));
}
