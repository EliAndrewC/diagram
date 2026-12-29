// A handout at `staging`'s tip. A `[blocking]` task, which repairs what `staging` holds, and any task
// whose line names a commit that `staging` holds and `develop` lacks are handed a tree at `staging`'s tip, since `develop`'s lacks
// the commits they repair. A close-out's fix round starts there too, on what its close-out filed. Any other task still starts at
// `develop`.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git};
use karo_text::builder_pool::{self, Started};

use super::develop::at_develop;
use super::{common_of, layout_world, words};
use crate::builder_tree::run;

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";
const BASE: &str = "refs/karo/base/9001-T01";

// `staging` one commit past `origin/main` holding `tasks` as the feature's tasks.md and a file `develop` lacks, `develop` one commit
// past the start the other way: `(develop, staging)`, the clone's HEAD left at the start.
fn three(root: &Path, tasks: &str) -> (String, String) {
    commit(root, "scripts/ran.py", "ran = 1\n");
    let develop = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &develop]);
    git(root, &["reset", "-q", "--hard", "HEAD~1"]);
    let start = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", MAIN, &start]);
    let staging = filed(root, &start, tasks);
    (develop, staging)
}

// A commit on `parent` holding `tasks` as the feature's tasks.md and `scripts/staged.py`, `staging` moved onto it, the clone's
// HEAD put back: its sha.
fn filed(root: &Path, parent: &str, tasks: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", parent]);
    std::fs::create_dir_all(root.join("specs/open/features/9001-x")).unwrap();
    task_files(&root.join("specs/open/features/9001-x"), tasks);
    commit(root, "scripts/staged.py", "staged = 1\n");
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
}

fn started(root: &Path, tree: &Path) -> Option<Started> {
    builder_pool::started(&common_of(root), tree)
}

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_blocking_task_or_one_naming_a_staging_only_commit_starts_at_staging_s_tip_any_other_at_develop(
) {
    let (dir, root) = layout_world("pool-staging-start");
    let (develop, staging) = three(&root, "- [ ] T01 [blocking] staging is red: fix it\n");
    let e = at_develop(&dir);
    let take = || run(&words(&["take", "T01", "9001"]), &root, &e);
    let release = || run(&words(&["release", "T01", "9001"]), &root, &e);
    // [blocking]: the tree at staging's tip, said and recorded so, its base kept; develop and staging unmoved
    let blocking = take();
    assert_eq!(blocking.code, 0, "{}", blocking.stderr);
    let tree = PathBuf::from(blocking.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert!(tree.join("scripts/staged.py").exists() && !tree.join("scripts/ran.py").exists());
    assert!(
        blocking.stderr.contains(&format!(
            "builder-tree: the tree stands at staging's tip {} (T01's line is [blocking], 468 T49)",
            &staging[..10]
        )),
        "{}",
        blocking.stderr
    );
    assert_eq!(
        started(&root, &tree),
        Some(Started {
            start: "staging".to_owned(),
            base: staging.clone()
        })
    );
    // and why, in the pool's log, by which the cases are counted
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let starts: Vec<serde_json::Value> = log
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|e: &serde_json::Value| e["event"] == "staging-start")
        .collect();
    assert_eq!(starts.len(), 1, "{log}");
    assert_eq!(starts[0]["why"], "T01's line is [blocking]");
    assert_eq!(starts[0]["detail"], "9001 T01");
    assert_eq!(git(&root, &["rev-parse", BASE]), staging);
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), develop);
    assert_eq!(git(&root, &["rev-parse", STAGING]), staging);
    release();
    // a line naming a commit staging holds and develop lacks: at staging's tip too
    let only = filed(
        &root,
        &staging,
        &format!("- [ ] T01 finish what {} began\n", &staging[..10]),
    );
    let named = take();
    assert_eq!(named.code, 0, "{}", named.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), only);
    assert!(
        named.stderr.contains(&format!(
            "(T01's line names {}, which staging holds and develop lacks, 468 T49)",
            &staging[..10]
        )),
        "{}",
        named.stderr
    );
    release();
    // a line naming a commit develop holds, or none: develop's tip
    filed(
        &root,
        &only,
        &format!("- [ ] T01 finish what {} began\n", &develop[..10]),
    );
    let plain = take();
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), develop);
    assert!(tree.join("scripts/ran.py").exists(), "{}", plain.stderr);
    assert!(!plain.stderr.contains("staging's tip"), "{}", plain.stderr);
    assert_eq!(
        started(&root, &tree).map(|s| s.start),
        Some("develop".to_owned())
    );
    assert_eq!(git(&root, &["rev-parse", BASE]), develop);
    release();
    // the same line's close-out fix round, at staging's tip, on what its close-out filed there
    let round = crate::builder_tree::Env {
        close_out: true,
        ..at_develop(&dir)
    };
    let closing = run(&words(&["take", "T01", "9001"]), &root, &round);
    assert_eq!(closing.code, 0, "{}", closing.stderr);
    let staged = git(&root, &["rev-parse", STAGING]);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staged);
    let why = crate::builder_tree::CLOSE_OUT_START;
    assert!(closing.stderr.contains(why), "{}", closing.stderr);
}

// The start reason's own cases (none, digits, a task named, a task branch) are the shared crate's
// `builder_queue/staging_start/tests.rs`.
