//! A HANDOUT AT `staging`'S TIP (468 T49): at start-base `develop`, a `[blocking]` task - one that repairs what `staging` holds - and
//! any task whose line names a commit `staging` holds and `develop` lacks are handed a tree at `staging`'s tip (main taken in first),
//! not at `develop`'s, which lacks the commits they repair (467 T52, T34, T35, T37 detached their trees there by hand); any other
//! task still starts at `develop`.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_shared::builder_pool::{self, Started};

use super::develop::at_develop;
use super::{words, world};
use crate::builder_tree::run;

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";
const BASE: &str = "refs/l7r/base/9001-T01";

/// `staging` one commit past `origin/main` holding `tasks` as the feature's tasks.md and a file `develop` lacks, `develop` one commit
/// past the start the other way: `(develop, staging)`, the clone's HEAD left at the start.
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

/// A commit on `parent` holding `tasks` as the feature's tasks.md and `scripts/staged.py`, `staging` moved onto it, the clone's
/// HEAD put back: its sha.
fn filed(root: &Path, parent: &str, tasks: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", parent]);
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(root.join("specs/9001-x/tasks.md"), tasks).unwrap();
    commit(root, "scripts/staged.py", "staged = 1\n");
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
}

fn started(root: &Path, tree: &Path) -> Option<Started> {
    builder_pool::started(&root.join(".git"), tree)
}

#[test]
fn a_blocking_task_or_one_naming_a_staging_only_commit_starts_at_staging_s_tip_any_other_at_develop(
) {
    let (dir, root) = world("pool-staging-start");
    let (develop, staging) = three(&root, "- [ ] T01 [blocking] staging is red: fix it\n");
    let e = at_develop(&dir, 0);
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
    // a line naming a commit develop holds, or none: develop's tip as before, main merged into its own base
    filed(
        &root,
        &only,
        &format!("- [ ] T01 finish what {} began\n", &develop[..10]),
    );
    let plain = take();
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    let base = git(&tree, &["rev-parse", "HEAD"]);
    assert!(tree.join("scripts/ran.py").exists(), "{}", plain.stderr);
    assert!(!plain.stderr.contains("staging's tip"), "{}", plain.stderr);
    assert_eq!(
        started(&root, &tree).map(|s| s.start),
        Some("develop".to_owned())
    );
    assert_eq!(git(&root, &["rev-parse", BASE]), base);
}

#[test]
fn a_start_reason_is_none_without_a_line_or_a_staging_branch() {
    let (_dir, root) = world("pool-staging-none");
    let tasks = ["T01".to_owned()];
    // no staging: nothing to read
    assert_eq!(
        crate::builder_tree::staging_start(&root, "9001", &tasks),
        None
    );
    let (_, staging) = three(&root, "- [ ] T02 [blocking] another task\n");
    // a line of another task's: none; a task of another feature named `<feature>:<task>`, read in its own feature
    assert_eq!(
        crate::builder_tree::staging_start(&root, "9001", &tasks),
        None
    );
    assert_eq!(
        crate::builder_tree::staging_start(&root, "9002", &["9001:T02".to_owned()]),
        Some("9001:T02's line is [blocking]".to_owned())
    );
    // a word that looks like a sha and names no commit, a number, a sha too short: none
    filed(
        &root,
        &staging,
        "- [ ] T01 deadbeefcafe 1234567890 abc12 g123456z\n",
    );
    assert_eq!(
        crate::builder_tree::staging_start(&root, "9001", &tasks),
        None
    );
}

#[test]
fn a_staging_only_commit_named_by_digits_alone_starts_at_staging_s_tip() {
    // r122 (check-593): about one sha in a hundred abbreviates to ten digits and no letter, and one in thirty to seven; the
    // all-digit word was passed over, so such a line started at develop. A tag of digits stands in for that abbreviation here.
    let (_dir, root) = world("pool-staging-digits");
    let (_, staging) = three(&root, "- [ ] T02 another task\n");
    git(&root, &["tag", "1234567", &staging]);
    filed(&root, &staging, "- [ ] T01 finish what 1234567 began\n");
    assert_eq!(
        crate::builder_tree::staging_start(&root, "9001", &["T01".to_owned()]),
        Some("T01's line names 1234567, which staging holds and develop lacks".to_owned())
    );
}

/// A commit of `subject` on `staging`'s tip, `staging` moved onto it, the clone's HEAD put back: its sha.
fn on_staging(root: &Path, subject: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", STAGING]);
    git(root, &["commit", "-q", "--allow-empty", "-m", subject]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
}

#[test]
fn a_line_naming_a_task_whose_done_commit_only_staging_holds_starts_at_staging_s_tip() {
    // 470 T34: 470 T30's line named T27, whose done commit 0f4218b702 sat on staging and not develop, and its tree was handed out
    // at develop's tip without it. A task is followed to its done commit by the commit's subject (`<feature> T<n>[, T<m>]: ...`)
    // or by its done ref.
    let (_dir, root) = world("pool-staging-task");
    let (develop, _) = three(&root, "- [ ] T02 another task\n");
    let at = || crate::builder_tree::staging_start(&root, "9001", &["T01".to_owned()]);
    let says = |t: &str, sha: &str| {
        Some(format!(
            "T01's line names {t}, whose done commit {} staging holds and develop lacks",
            &sha[..10]
        ))
    };
    let done = on_staging(&root, "9001 T05, T06: the ranking holds back held work");
    // named bare, the line's own feature
    filed(
        &root,
        &done,
        "- [ ] T01 filed by T06's builder, no blocks\n",
    );
    assert_eq!(at(), says("9001 T06", &done));
    // named with another feature's number: 9002 T06 is not 9001's
    let other = filed(&root, &done, "- [ ] T01 as 9002 T06 did\n");
    assert_eq!(at(), None);
    // as a done ref names it
    filed(
        &root,
        &other,
        "- [ ] T01 builds on refs/l7r/done/9001-T05\n",
    );
    assert_eq!(at(), says("9001 T05", &done));
    // a subject that only names a task (filed, tagged, ticked) is no done commit
    let mut tip = String::new();
    for (i, subject) in [
        "9001 T07 tagged blocking: why",
        "9001 T07 filed",
        "9002 T01, 9001 T07 ticked (the lane: the step)",
    ]
    .into_iter()
    .enumerate()
    {
        let line = format!("- [ ] T01 after T07, try {i}\n");
        filed(&root, &on_staging(&root, subject), &line);
        tip = git(&root, &["rev-parse", STAGING]);
        assert_eq!(at(), None, "{subject}");
    }
    // a done ref staging holds and develop lacks, whatever its subject
    git(&root, &["update-ref", "refs/l7r/done/9001-T07", &tip]);
    assert_eq!(at(), says("9001 T07", &tip));
    // a done commit develop holds too: none
    git(&root, &["update-ref", "refs/l7r/done/9001-T07", &develop]);
    assert_eq!(at(), None);
    // the task's own number is never a dependency
    filed(&root, &tip, "- [ ] T01 like T01 before it\n");
    on_staging(&root, "9001 T01: an earlier part");
    assert_eq!(at(), None);
}

#[test]
fn a_line_naming_a_task_its_task_branch_keeps_at_a_staging_only_commit_starts_at_staging_s_tip() {
    // 463 T152 (step 9, unit B2e): a done commit kept on its handout's task branch, here as its second task, is found as by its
    // done ref, whatever its subject says
    let (_dir, root) = world("pool-staging-branch");
    let (develop, _) = three(&root, "- [ ] T02 another task\n");
    let at = || crate::builder_tree::staging_start(&root, "9001", &["T01".to_owned()]);
    let done = on_staging(&root, "a hand-in");
    filed(&root, &done, "- [ ] T01 after T09\n");
    assert_eq!(at(), None);
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T08+T09", &done],
    );
    assert_eq!(
        at(),
        Some(format!(
            "T01's line names 9001 T09, whose done commit {} staging holds and develop lacks",
            &done[..10]
        ))
    );
    // a branch develop holds too: none
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T08+T09", &develop],
    );
    assert_eq!(at(), None);
}
