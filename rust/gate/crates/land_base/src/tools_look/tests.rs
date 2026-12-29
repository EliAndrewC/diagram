// The look at the shared tools: the coordinator's script, run for the coordinator's tree.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::{check, SCRIPT};
use crate::testkit::{coordinator, held};

// A clone held in memory, and its registry's coordinator.
fn world(tag: &str) -> (TempDir, PathBuf) {
    let (dir, root) = held::repo(tag);
    coordinator(&root);
    (dir, root)
}

// The script's stand-in: each call's words, a line in `<common>/looks`.
fn stand_in(root: &Path) -> PathBuf {
    let looks = root.join(".git/looks");
    let text = format!("echo \"$*\" >> '{}'\n", looks.display());
    put(root, SCRIPT, &text);
    looks
}

fn said(looks: &Path) -> String {
    std::fs::read_to_string(looks).unwrap_or_default()
}

// With no script in the clone, the running build's, for that clone; with none there either, no stop. Catches a project with no scripts of
// ours whose develop moves and whose own programs are then built by nobody.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_clone_with_no_script_is_looked_at_by_the_running_build_s() {
    let (_dir, root) = world("look-none");
    let tools = root.join(".git/tools");
    karo_text::env::set("KARO_TOOLS_DIR", &tools);
    check(&root.join(".git"));
    let looks = stand_in(&root);
    let kept = tools.join("good").join(SCRIPT);
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::rename(root.join(SCRIPT), kept).unwrap();
    check(&root.join(".git"));
    let clone = karo_text::layout::Layout::from_common(&root.join(".git")).switch_home();
    assert_eq!(said(&looks), format!("check {}\n", clone.display()));
}

// The script is the coordinator's tree's, given that tree - the switch home whose record `tools_check` reads - never the main
// checkout's.
#[test]
fn the_look_runs_the_coordinator_s_script_for_the_coordinator() {
    let (_dir, root) = world("look-coordinator");
    let looks = stand_in(&root);
    check(&root.join(".git"));
    let clone = karo_text::layout::Layout::from_common(&root.join(".git")).switch_home();
    assert_eq!(said(&looks), format!("check {}\n", clone.display()));
}
