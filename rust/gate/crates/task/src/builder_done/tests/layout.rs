//! THE DEVELOP BRANCH LAYOUT (feature 463 T064, Step 3 unit T24; FR-008): `/diagram/.git` the common directory, every tree a linked
//! worktree under `/diagram/.worktrees/` (`.git` a FILE in each), the coordinator's tree the registry's entry. A builder's hand-in from
//! its `.worktrees/b1` is committed, kept and released as in the clone; the pool's log, the lane's log and the done refs it reads are
//! the common directory's, found by the layout resolver from any of the trees.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_shared::builder_pool::{self, COORDINATOR};
use serde_json::json;

use super::done;
use crate::builder_tree::tests::{env, world};
use crate::builder_tree::{self, Env};

/// A registry entry: `tree` held by `feature`'s `tasks`.
fn entry(tree: &Path, feature: &str, tasks: &[&str]) -> builder_pool::Tree {
    builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: "2026-11-26T12:00:00Z".to_owned(),
    }
}

/// The new layout: the main checkout, the coordinator's tree (the registry's entry) and a builder's tree `b1` held by 9001 T01,
/// both linked worktrees under `.worktrees/`; and the environment.
fn layout(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf, PathBuf, PathBuf, Env) {
    let (dir, m) = world(tag);
    commit(&m, ".gitignore", "*.profraw\n.worktrees/\n");
    for t in ["coordinator", "b1"] {
        git(
            &m,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &format!(".worktrees/{t}"),
            ],
        );
    }
    let (coord, b1) = (m.join(".worktrees/coordinator"), m.join(".worktrees/b1"));
    let trees = [
        entry(&coord, "", &[COORDINATOR]),
        entry(&b1, "9001", &["T01"]),
    ];
    builder_pool::write(&m.join(".git"), &trees).unwrap();
    let mut e = env(&dir);
    e.prewarm = false;
    (dir, m, coord, b1, e)
}

#[test]
fn in_the_develop_branch_layout_a_hand_in_from_a_worktree_is_kept_in_the_common_directory() {
    let (_dir, m, coord, b1, e) = layout("done-layout");
    assert!(b1.join(".git").is_file());
    let head = git(&coord, &["rev-parse", "HEAD"]);
    put(&b1, "scripts/a.py", "x = 2\n");
    let said = done(&b1, &e, "T01", "9001 T01: the reader reads", "");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    // the ref is the common directory's: every tree reads it
    let sha = git(&m, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_eq!(git(&coord, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    assert_eq!(git(&m, &["log", "-1", "--format=%P", &sha]), head);
    assert!(said
        .stdout
        .contains(&format!("make carry FROM={} COMMIT={sha}", b1.display())));
    // the pool's log and registry are the common directory's: the done line names b1, b1 is free, the coordinator's entry kept
    let log = std::fs::read_to_string(m.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains(&format!("\"commit\":\"{sha}\"")), "{log}");
    let all = builder_pool::read_all(&m.join(".git"));
    assert!(all.iter().any(|t| t.tree == b1 && t.free()));
    assert!(all.iter().any(|t| t.tree == coord && t.coordinator()));
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
}

#[test]
fn in_the_develop_branch_layout_the_done_lines_and_the_lane_s_log_are_read_from_the_common_directory(
) {
    let (_dir, m, coord, b1, _e) = layout("done-layout-logs");
    git(&m, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&b1, "scripts/b.py", "y = 1\n");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "9001 T01: the build half"]);
    let sha = git(&b1, &["rev-parse", "HEAD"]);
    git(&m, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    let line = json!({"event": "done", "tree": b1, "detail": "9001 T01", "commit": sha, "handed_in": true, "base": "start"});
    builder_tree::log_in(&m.join(".git"), &line);
    // the check, asked from the coordinator's tree, reads the done line under /diagram/.git
    assert!(
        super::super::off_staging(&coord).contains(&format!(
            "  refs/l7r/done/9001-T01 {} (a build half) - waits on its closing half",
            &sha[..10]
        )),
        "{}",
        super::super::off_staging(&coord)
    );
    // carried into the coordinator's tree, then ejected by the lane: the lane's log is the common directory's
    let tasks = vec!["T01".to_owned()];
    assert_eq!(
        super::super::to_carry(&coord, "9001", &tasks)
            .unwrap()
            .len(),
        1
    );
    git(&coord, &["cherry-pick", &sha]);
    assert!(super::super::to_carry(&coord, "9001", &tasks)
        .unwrap()
        .is_empty());
    let eject = json!({"batch": "check-1", "change": sha, "repair": "r1", "why": "red"});
    l7r_shared::lane_log::write::append(&m.join(".git"), "2026-11-28T00:00:00Z", "eject", &eject)
        .unwrap();
    assert_eq!(
        super::super::to_carry(&coord, "9001", &tasks)
            .unwrap()
            .len(),
        1
    );
}
