// GUARD_EDIT_OK: feature 463 T012 - fixing a guard for the new layout: RED FIRST, clone-sync's derivations in the develop branch layout
//! THE DEVELOP BRANCH LAYOUT (feature 463 T012, unit H2; plan D2, D3; FR-008): once the registry names the coordinator's tree
//! (`/diagram/.worktrees/coordinator`, whose `.git` is a FILE naming `/diagram/.git`), the prompt finds that tree without a claim,
//! reads the lane's lines and its hold from the common directory, says the mid-task notice once from a record there, and a dirty
//! tree's test run behind main is told so - each of which joined `.git` onto the tree, or asked `.git` to be a directory, before.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{git, World};
use crate::protocol::Answer;
use crate::shared::builder_pool::{self, Tree, COORDINATOR};

/// The world switched to the new layout: a coordinator worktree under `<main>/.worktrees/coordinator`, its sync fake in place, and
/// the registry's reserved entry for it in `<main>/.git` (step 8's write).
fn switched(w: &World) -> PathBuf {
    let common = w.main.join(".git");
    std::fs::write(
        common.join("info/exclude"),
        ".worktrees/\nscripts/\n.claude/settings.local.json\n",
    )
    .unwrap();
    let tree = w.main.join(".worktrees/coordinator");
    let t = tree.to_string_lossy();
    assert!(git(&w.main, &["worktree", "add", "-q", "--detach", &t]).ok());
    super::script(
        &tree.join("scripts/sync-with-main.sh"),
        "echo 'sync-with-main: NOTE kept'",
    );
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    tree
}

fn solo(w: &World) {
    std::fs::create_dir_all(w.tree.join("scripts/hooks/lib")).unwrap();
    std::fs::write(w.tree.join("scripts/hooks/lib/solo"), "").unwrap();
}

#[test]
fn the_coordinators_tree_is_found_and_its_lane_read_from_the_common_directory() {
    let w = World::new("layout-lane");
    let tree = switched(&w);
    solo(&w);
    // no claim: the registry's coordinator tree is the session's (D3), so no unnamed-session notice and no lane yet
    assert!(w.prompt("s", "").is_empty());
    let lane = w.main.join(".git/l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(
        lane.join("lane.jsonl"),
        "{\"event\": \"owed\", \"batch\": \"463-1\", \"line\": \"lane: batch 463-1 landed\"}\n",
    )
    .unwrap();
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:00Z\", \"reason\": \"the cutover\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    let said = w.prompt("s", "");
    assert!(
        said.starts_with("lane: batch 463-1 landed\nlane: the lane is HELD"),
        "{said}"
    );
    assert!(
        said.ends_with(&format!("make -C {} lane-release", tree.display())),
        "{said}"
    );
    // the tree gains the exclusion of the main checkout's CLAUDE.md, its `.git` a file
    let local = std::fs::read_to_string(tree.join(".claude/settings.local.json")).unwrap();
    let mirror = w.main.canonicalize().unwrap().join("CLAUDE.md");
    assert!(local.contains(mirror.to_string_lossy().as_ref()), "{local}");
    // a claim naming another tree still loses to the registry's word
    w.claim("t", &w.clone);
    assert!(w.prompt("t", "").starts_with("lane: the lane is HELD"));
}

#[test]
fn the_coordinators_mid_task_notice_is_said_once_and_its_test_run_told_behind_main() {
    let w = World::new("layout-midtask");
    let tree = switched(&w);
    std::fs::write(tree.join("wip.txt"), "mid-task").unwrap();
    let full = w.prompt("s", "");
    assert!(
        full.contains(&format!(
            "clone-sync: {} has uncommitted work (mid-task)",
            tree.display()
        )),
        "{full}"
    );
    let again = w.prompt("s", "");
    assert!(
        again.starts_with("clone-sync: still mid-task since "),
        "{again}"
    );
    assert!(w.main.join(".git/l7r-said").is_dir());
    // main moves on: the dirty coordinator tree's test run is told it is behind
    std::fs::write(w.main.join("b.txt"), "x").unwrap();
    git(&w.main, &["add", "b.txt"]);
    git(&w.main, &["commit", "-q", "-m", "two"]);
    git(&w.main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let got = w.run(
        "PreToolUse",
        json!({"session_id": "s", "tool_name": "Bash", "tool_input": {"command": "make quick"}}),
    );
    assert!(
        matches!(&got[..], [Answer::Notice(n)] if n.contains("main has 1 commit(s)")),
        "{got:?}"
    );
}

#[test]
fn a_pool_tree_is_no_sessions_tree_in_either_layout() {
    let w = World::new("layout-pool");
    let b1 = w.main.join(".clones/mine-b1");
    let b = b1.to_string_lossy();
    assert!(git(&w.clone, &["worktree", "add", "-q", "--detach", &b]).ok());
    assert!(!super::super::home(&b1));
    assert!(super::super::home(&w.clone));
    assert!(super::super::home(&w.main));
    assert!(!super::super::home(&w.main.join(".clones/ghost")));
    let tree = switched(&w);
    assert!(super::super::home(&tree));
    assert!(!super::super::home(Path::new("/")));
}

#[test]
fn a_tree_with_no_git_above_it_keeps_its_own_git_dir() {
    let bare = crate::shared::tempdir::TempDir::new("guard-cs-nogit");
    let at = bare.join("t");
    assert_eq!(super::super::common(&at), at.join(".git"));
    assert!(!super::super::home(&at));
}
