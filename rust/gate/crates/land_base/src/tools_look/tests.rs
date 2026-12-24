// The look at the shared tools: the coordinator's script, run for the coordinator's tree.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::STAGING;
use super::{check, SCRIPT};
use crate::testkit::{coordinator, repo};

// A clone, its registry's coordinator, and `staging` at its commit, the last.
fn world(tag: &str) -> (TempDir, PathBuf, String) {
    let (dir, root) = repo(tag);
    coordinator(&root);
    let at = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &at]);
    (dir, root, at)
}

// The script's stand-in: each call's words and `staging`'s tip as it ran, a line in `<common>/looks`.
fn stand_in(root: &Path) -> PathBuf {
    let looks = root.join(".git/looks");
    let text = format!(
        "echo \"$1 $2 $(git -C \"$2\" rev-parse staging)\" >> '{}'\n",
        looks.display()
    );
    put(root, SCRIPT, &text);
    looks
}

fn said(looks: &Path) -> String {
    std::fs::read_to_string(looks).unwrap_or_default()
}

// With no script in the clone, no stop.
#[test]
fn a_clone_with_no_script_is_no_stop() {
    let (_dir, root, _) = world("look-none");
    check(&root.join(".git"));
}

// The script is the coordinator's tree's, given that tree - the switch home whose record `tools_check` reads - never the main
// checkout's.
#[test]
fn the_look_runs_the_coordinator_s_script_for_the_coordinator() {
    let (_dir, root, old) = world("look-coordinator");
    let looks = stand_in(&root);
    check(&root.join(".git"));
    let clone = l7r_base::layout::Layout::from_common(&root.join(".git")).switch_home();
    assert_eq!(said(&looks), format!("check {} {old}\n", clone.display()));
}
