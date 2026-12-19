// THE START BASE AT `develop` (feature 461 T134, plan D18; 494 T83): the handed-out tree at `develop`'s tip, kept at
// `refs/l7r/base/<feature>-<tasks>` until its release, nothing of main asked, neither `develop` nor `staging` moved, and the registry
// recording the start and the base.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::{self, Started};
use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_gate_core::write_executable;

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::{run, Env};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";
const BASE: &str = "refs/l7r/base/9001-T01";

// The stand-in for the gate binary's `land` doors: `--file-onto-staging <sha>` moves `staging` to that sha (464 T130); any other
// door - the taking of main, its merge onto `develop` - is one no handout runs (494 T83), and fails.
pub(super) fn doors(dir: &Path) -> Vec<String> {
    let script = dir.join("land-doors");
    write_executable(
        &script,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] || {{ echo \"a door no handout runs: $2\" >&2; exit 2; }}\ngit update-ref {STAGING} \"$3\"; echo \"file-staged: filed $3\"\n"
        ),
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

// The clone with `develop` one commit past its HEAD and `origin/main` one commit past it the other way: their shas.
fn branches(root: &Path) -> (String, String) {
    git(root, &["update-ref", STAGING, "HEAD"]);
    commit(root, "scripts/ran.py", "ran = 1\n");
    let develop = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &develop]);
    git(root, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(root, "scripts/filed.py", "filed = 1\n");
    let main = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", MAIN, &main]);
    (develop, main)
}

pub(super) fn at_develop(dir: &Path) -> Env {
    Env {
        develop: true,
        land: doors(dir),
        ..env(dir)
    }
}

fn started(root: &Path, tree: &Path) -> Option<Started> {
    builder_pool::started(&common_of(root), tree)
}

#[test]
fn a_develop_handout_stands_at_develop_s_tip_until_released() {
    let (dir, root) = layout_world("pool-develop");
    let (develop, _) = branches(&root);
    let staging = git(&root, &["rev-parse", STAGING]);
    let e = at_develop(&dir);
    let take = |t: &str| run(&words(&["take", t, "9001"]), &root, &e);
    // cold: a new tree at develop's tip, kept at its own ref; main's commit not in it, develop and staging unmoved
    let cold = take("T01");
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    let tree = PathBuf::from(cold.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&root, &["rev-parse", BASE]), develop);
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
    assert_eq!(git(&root, &["rev-parse", STAGING]), staging);
    assert!(tree.join("scripts/ran.py").exists() && !tree.join("scripts/filed.py").exists());
    assert!(
        cold.stderr.contains(&format!(
            "the tree's own base {} kept at {BASE} until its release (develop is not moved)",
            &develop[..10]
        )),
        "{}",
        cold.stderr
    );
    let want = Some(Started {
        start: "develop".to_owned(),
        base: develop.clone(),
    });
    assert_eq!(started(&root, &tree), want);
    // released: the ref and the record gone
    run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
    assert_eq!(started(&root, &tree), None);
    // warm: the same tree, said to stand at develop's tip, on the same base again
    let warm = take("T01");
    assert_eq!(warm.stdout, cold.stdout);
    assert!(
        warm.stderr.contains(&format!(
            "held by 9001 T01, at develop's tip ({})",
            &develop[..10]
        )),
        "{}",
        warm.stderr
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&root, &["rev-parse", BASE]), develop);
    assert_eq!(started(&root, &tree), want);
}

#[test]
fn a_develop_handout_is_refused_where_develop_is_missing_or_its_checkout_fails() {
    let (dir, root) = layout_world("pool-develop-refused");
    git(&root, &["update-ref", MAIN, "HEAD"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // no develop: refused before any tree is made
    let e = at_develop(&dir);
    let none = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr
            .contains("start-base is develop and refs/heads/develop does not exist in"),
        "{}",
        none.stderr
    );
    assert!(pool_of(&root).is_empty());
    // a checkout git refuses (another git's index lock in the tree): refused naming it, no base kept
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let p = crate::builder_tree::pool(&root).unwrap();
    let lock = root.join(git(&root, &["rev-parse", "--git-path", "index.lock"]));
    std::fs::write(&lock, "").unwrap();
    let tasks = words(&["T01"]);
    let locked =
        crate::builder_tree::base::develop(&p, &root, &tasks, "9001", None, &e).unwrap_err();
    std::fs::remove_file(&lock).unwrap();
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert!(
        locked.contains(&format!("git checkout --detach {} failed", &head[..10])),
        "{locked}"
    );
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
}

// The filing door (464 T130) with no binary known, or one that cannot be started: the handout refused naming it.
#[test]
fn a_handout_whose_filing_door_cannot_run_is_refused_naming_it() {
    let (dir, root) = layout_world("pool-develop-door");
    for r in [MAIN, STAGING, DEVELOP] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    commit(&root, "specs/9001-x/spec.md", "# 9001\n");
    let gone = dir.join("no-such-gate").to_string_lossy().into_owned();
    let could_not = format!("{gone} could not run: ");
    for (land, want) in [
        (Vec::new(), "the gate binary is not known"),
        (vec![gone, "land".to_owned()], could_not.as_str()),
    ] {
        let e = Env {
            origin: true,
            staged: true,
            land,
            ..at_develop(&dir)
        };
        let said = run(&words(&["take", "T01", "9001"]), &root, &e);
        assert_eq!(said.code, 2, "{}", said.stderr);
        assert!(said.stderr.contains(want), "{}", said.stderr);
        assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    }
}

#[test]
fn a_start_on_a_tree_no_entry_holds_is_said_not_recorded() {
    let (dir, root) = layout_world("pool-unrecorded");
    let p = crate::builder_tree::pool(&root).unwrap();
    let said =
        crate::builder_tree::base::record(&p, &env(&dir), &dir.join("nowhere"), "origin", "abc");
    assert!(
        said.starts_with("builder-tree: the start is not recorded: "),
        "{said}"
    );
    assert!(said.contains("is held in no entry of the pool"), "{said}");
}

#[test]
fn an_origin_handout_records_its_start_at_the_clone_s_head() {
    let (dir, root) = layout_world("pool-origin-start");
    let e = env(&dir);
    let took = run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(
        started(&root, &tree),
        Some(Started {
            start: "origin".to_owned(),
            base: head
        })
    );
    assert!(crate::git(&root, &["rev-parse", "-q", "--verify", BASE]).0 != Some(0));
}

// RED FIRST (494 T83): on 2026-12-19 fix-up r642 on `origin/main` did not merge, and no tree was handed out from 13:19Z until
// `develop` took its repair. A handout at `develop` asks nothing of main: the tree stands at `develop`'s tip, `staging` unmoved.
#[test]
fn a_main_that_merges_onto_neither_branch_holds_no_handout() {
    let (dir, root) = layout_world("pool-develop-main-conflict");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let staging = git(&root, &["rev-parse", STAGING]);
    commit(&root, "scripts/both.py", "a = 1\n");
    let develop = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", DEVELOP, &develop]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(&root, "scripts/both.py", "a = 2\n");
    git(&root, &["update-ref", MAIN, "HEAD"]);
    let took = run(&words(&["take", "T01", "9001"]), &root, &at_develop(&dir));
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert_eq!(git(&root, &["rev-parse", STAGING]), staging);
}
