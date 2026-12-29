// A hand-in stopped on another's work, its conflict resolved and the builder's own checks then red: the call again is refused, `staging`
// left where that work put it, until the checks are green.

use std::path::Path;
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING, WORK};

const WRITER: &str = "scripts/gates/builder-green.sh";

// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_stopped_hand_in_does_not_go_on_over_the_builder_s_own_red() {
    let w = World::new("flow-hand-in-red");
    let gates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/gates");
    let from = git(&w.root, &["rev-parse", STAGING]);
    git(&w.tree, &["checkout", "-q", "--detach", &from]);
    let theirs = w.root.parent().unwrap().join("theirs");
    let at = theirs.to_string_lossy().into_owned();
    git(&w.root, &["worktree", "add", "-q", "--detach", &at, &from]);
    put(&theirs, WORK, "another's work\n");
    git(&theirs, &["add", "-A"]);
    git(&theirs, &["commit", "-qm", "another's"]);
    let tip = git(&theirs, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    // the tree's own scripts, its first hand-in asked no green
    let keeper = std::fs::read_to_string(gates.join("last-run.sh")).unwrap();
    put(&w.tree, "scripts/gates/last-run.sh", &keeper);
    let said = w.hand_in();
    assert!(said.stderr.contains("STOPPED"), "{}", said.stderr);
    let writer = std::fs::read_to_string(gates.join("builder-green.sh")).unwrap();
    karo_gate_core::write_executable(&w.tree.join(WRITER), &writer);
    git(&w.tree, &["add", "-A"]);
    put(&w.tree, WORK, "the flow's work\n");
    checked(&w, 1);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = "is red over exactly what it holds";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), tip);
    // mended, and green
    put(&w.tree, "notes/mend.txt", "mended\n");
    checked(&w, 0);
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let on = w.tip(STAGING);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{on}^")]), tip);
}

// `make builder-checks` in the held tree, ended with `code`, its output kept as a builder's own run is.
fn checked(w: &World, code: u8) {
    let rules = w.common.join("rules.mk");
    std::fs::write(&rules, format!("builder-checks:\n\t@exit {code}\n")).unwrap();
    let mut c = Command::new("bash");
    c.args(["scripts/gates/last-run.sh", "builder-checks"]);
    c.current_dir(&w.tree);
    // whoever runs the test hands down names that make, git and the script read
    c.env_clear().env("PATH", std::env::var_os("PATH").unwrap());
    let out = c.env("MAKEFILES", &rules).output().unwrap();
    assert_eq!(out.status.success(), code == 0);
}
