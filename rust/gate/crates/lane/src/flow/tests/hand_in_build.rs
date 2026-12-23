// What a hand-in builds: it starts the shared build of the tip it made, and compiles nothing of its own work.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, STAGING};

// A hand-in that moves `staging` starts the look that builds its tools into the store, once, at the tip it left, so that a repair's tree
// made there finds them instead of building them itself.
#[test]
fn a_hand_in_starts_the_shared_build_of_staging_s_new_tip() {
    let w = World::new("flow-hand-in-tools-look");
    let looks = w.common.join("looks");
    put(
        &w.coordinator,
        "scripts/hooks/lib/tool-source.sh",
        &format!(
            "echo \"$1 $(git -C \"$2\" rev-parse staging)\" >> '{}'\n",
            looks.display()
        ),
    );
    put(&w.common, l7r_gate_land_base::tools_look::STAND_IN, "");
    put(&w.tree, "rust/a/src/new.rs", "fn new() {}\n");
    handed(&w.hand_in());
    let said = std::fs::read_to_string(&looks).unwrap();
    assert_eq!(said, format!("check {}\n", w.tip(STAGING)));
}

// A hand-in compiles nothing of its work: `staging` renamed a function that the work's new code calls, and the hand-in goes on. Such a
// pair is the promotion's to refuse.
#[test]
fn a_hand_in_whose_code_meets_staging_s_change_compiles_nothing() {
    let w = World::new("flow-hand-in-no-compile");
    let ran = w.common.join("compiled");
    let check = "scripts/gates/rust-compiles.sh";
    put(&w.tree, "rust/c/Cargo.toml", "[package]\nname = \"c\"\n");
    put(&w.tree, "rust/c/src/lib.rs", "pub fn old() {}\n");
    put(&w.tree, check, "");
    l7r_gate_core::write_executable(
        &w.tree.join(check),
        &format!("#!/bin/sh\necho ran >> '{}'\nexit 1\n", ran.display()),
    );
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "a crate"]);
    let base = git(&w.tree, &["rev-parse", "HEAD"]);
    let at = w.root.join("../renamer");
    let to = at.to_string_lossy().into_owned();
    git(&w.root, &["worktree", "add", "-q", "--detach", &to, &base]);
    put(&at, "rust/c/src/lib.rs", "pub fn renamed() {}\n");
    git(&at, &["commit", "-qam", "renamed"]);
    let tip = git(&at, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    put(&w.tree, "rust/c/src/new.rs", "fn n() { crate::old() }\n");
    handed(&w.hand_in());
    assert_eq!(git(&w.root, &["rev-parse", &format!("{STAGING}^")]), tip);
    assert!(!ran.exists());
}
