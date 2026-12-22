// The look at the shared tools as a branch moves (464 T71, 501 T73): the coordinator's script, asked at `staging`'s moves alone and by the
// gate's programs alone.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::{advance, Swap, DEVELOP, STAGING};
use super::{check, runs_here, SCRIPT, STAND_IN};
use crate::testkit::{coordinator, repo};

// A clone, its registry's coordinator, both branches at its commit, and the commit's child, on no branch.
fn world(tag: &str) -> (TempDir, PathBuf, String, String) {
    let (dir, root) = repo(tag);
    coordinator(&root);
    let old = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &old]);
    git(&root, &["update-ref", DEVELOP, &old]);
    put(&root, "next.txt", "next\n");
    git(&root, &["add", "next.txt"]);
    git(&root, &["commit", "-qm", "next"]);
    let new = git(&root, &["rev-parse", "HEAD"]);
    (dir, root, old, new)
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
    let (_dir, root, _, _) = world("look-none");
    check(&root.join(".git"));
}

// The script is the coordinator's tree's, given that tree - the switch home whose record `tools_check` reads - never the main
// checkout's (463 T068).
#[test]
fn the_look_runs_the_coordinator_s_script_for_the_coordinator() {
    let (_dir, root, old, _) = world("look-coordinator");
    let looks = stand_in(&root);
    check(&root.join(".git"));
    let clone = l7r_base::layout::Layout::from_common(&root.join(".git")).switch_home();
    assert_eq!(said(&looks), format!("check {} {old}\n", clone.display()));
}

// A move of `staging` starts one look, the branch moved already; `develop`'s, a lost swap and a process that is no gate program none.
#[test]
fn a_move_of_staging_starts_the_look_and_no_other_does() {
    let (_dir, root, old, new) = world("look-moves");
    let looks = stand_in(&root);
    // this test's own binary is no gate program
    assert_eq!(advance(&root, STAGING, &new, &old), Ok(Swap::Moved));
    assert_eq!(said(&looks), "");
    git(&root, &["update-ref", STAGING, &old]);
    put(&root, &format!(".git/{STAND_IN}"), "");
    assert_eq!(advance(&root, DEVELOP, &new, &old), Ok(Swap::Moved));
    assert_eq!(said(&looks), "");
    assert_eq!(advance(&root, STAGING, &new, &old), Ok(Swap::Moved));
    assert!(said(&looks).ends_with(&format!(" {new}\n")));
    assert_eq!(
        advance(&root, STAGING, &new, &old),
        Ok(Swap::Lost(new.clone()))
    );
    assert_eq!(said(&looks).lines().count(), 1);
}

#[test]
fn the_gate_and_its_areas_programs_start_the_look() {
    let (_dir, root, _, _) = world("look-exe");
    let common = root.join(".git");
    assert!(runs_here(Path::new("/t/tool/l7r-gate"), &common));
    assert!(runs_here(Path::new("/t/tool/l7r-gate-task"), &common));
    assert!(!runs_here(
        Path::new("/t/debug/l7r_gate_land-0a1b"),
        &common
    ));
    assert!(!runs_here(Path::new("/"), &common));
}
