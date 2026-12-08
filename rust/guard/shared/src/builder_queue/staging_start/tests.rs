//! 468 T49, 470 T34, r122, 463 T152: the staging start's reasons, moved here with the rule from the task crate's
//! `builder_tree/tests/staging_start.rs` (468 T186); the handout's own start at `staging`'s tip stays tested there.

use std::path::{Path, PathBuf};

use super::*;
use crate::tempdir::TempDir;

fn git(root: &Path, args: &[&str]) -> String {
    let o = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let root = dir.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "start"]);
    (dir, root)
}

/// `develop` one commit past the start, `staging` another holding `tasks` as the feature's tasks.md: `(develop, staging)`, the
/// clone's HEAD left at the start.
fn three(root: &Path, tasks: &str) -> (String, String) {
    let start = git(root, &["rev-parse", "HEAD"]);
    git(
        root,
        &["commit", "-q", "--allow-empty", "-m", "develop's own"],
    );
    let develop = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &develop]);
    git(root, &["checkout", "-q", "--detach", &start]);
    let staging = filed(root, &start, tasks);
    (develop, staging)
}

/// A commit on `parent` holding `tasks` as the feature's tasks.md, `staging` moved onto it, the clone's HEAD put back: its sha.
fn filed(root: &Path, parent: &str, tasks: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", parent]);
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(root.join("specs/9001-x/tasks.md"), tasks).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "filed"]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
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
fn a_start_reason_is_none_without_a_line_or_a_staging_branch() {
    let (_dir, root) = world("staging-start-none");
    let tasks = ["T01".to_owned()];
    // no staging: nothing to read
    assert_eq!(staging_start(&root, "9001", &tasks), None);
    let (develop, staging) = three(&root, "- [ ] T02 [blocking] another task\n");
    // a line of another task's: none; a task of another feature named `<feature>:<task>`, read in its own feature
    assert_eq!(staging_start(&root, "9001", &tasks), None);
    assert_eq!(
        staging_start(&root, "9002", &["9001:T02".to_owned()]),
        Some("9001:T02's line is [blocking]".to_owned())
    );
    // a word that looks like a sha and names no commit, a number, a sha too short: none
    filed(
        &root,
        &staging,
        "- [ ] T01 deadbeefcafe 1234567890 abc12 g123456z\n",
    );
    assert_eq!(staging_start(&root, "9001", &tasks), None);
    // a commit staging holds and develop lacks, named: its reason; one develop holds: none
    filed(
        &root,
        &staging,
        &format!("- [ ] T01 after {}\n", &staging[..10]),
    );
    assert_eq!(
        staging_start(&root, "9001", &tasks),
        Some(format!(
            "T01's line names {}, which staging holds and develop lacks",
            &staging[..10]
        ))
    );
    filed(
        &root,
        &staging,
        &format!("- [ ] T01 after {}\n", &develop[..10]),
    );
    assert_eq!(staging_start(&root, "9001", &tasks), None);
}

#[test]
fn a_staging_only_commit_named_by_digits_alone_starts_at_staging_s_tip() {
    // r122 (check-593): about one sha in a hundred abbreviates to ten digits and no letter; a tag of digits stands in for it
    let (_dir, root) = world("staging-start-digits");
    let (_, staging) = three(&root, "- [ ] T02 another task\n");
    git(&root, &["tag", "1234567", &staging]);
    filed(&root, &staging, "- [ ] T01 finish what 1234567 began\n");
    assert_eq!(
        staging_start(&root, "9001", &["T01".to_owned()]),
        Some("T01's line names 1234567, which staging holds and develop lacks".to_owned())
    );
}

#[test]
fn a_line_naming_a_task_whose_done_commit_only_staging_holds_starts_at_staging_s_tip() {
    // 470 T34: a task is followed to its done commit by the commit's subject or by its done ref
    let (_dir, root) = world("staging-start-task");
    let (develop, _) = three(&root, "- [ ] T02 another task\n");
    let at = || staging_start(&root, "9001", &["T01".to_owned()]);
    let says = |t: &str, sha: &str| {
        Some(format!(
            "T01's line names {t}, whose done commit {} staging holds and develop lacks",
            &sha[..10]
        ))
    };
    let done = on_staging(&root, "9001 T05, T06: the ranking holds back held work");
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
        filed(
            &root,
            &on_staging(&root, subject),
            &format!("- [ ] T01 after T07, try {i}\n"),
        );
        tip = git(&root, &["rev-parse", STAGING]);
        assert_eq!(at(), None, "{subject}");
    }
    // a done ref staging holds and develop lacks, whatever its subject; one develop holds too: none
    git(&root, &["update-ref", "refs/l7r/done/9001-T07", &tip]);
    assert_eq!(at(), says("9001 T07", &tip));
    git(&root, &["update-ref", "refs/l7r/done/9001-T07", &develop]);
    assert_eq!(at(), None);
    // the task's own number is never a dependency
    filed(&root, &tip, "- [ ] T01 like T01 before it\n");
    on_staging(&root, "9001 T01: an earlier part");
    assert_eq!(at(), None);
}

#[test]
fn a_line_naming_a_task_its_task_branch_keeps_at_a_staging_only_commit_starts_at_staging_s_tip() {
    // 463 T152: a done commit kept on its handout's task branch, here as its second task, is found as by its done ref
    let (_dir, root) = world("staging-start-branch");
    let (develop, _) = three(&root, "- [ ] T02 another task\n");
    let at = || staging_start(&root, "9001", &["T01".to_owned()]);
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
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T08+T09", &develop],
    );
    assert_eq!(at(), None);
}

#[test]
fn a_task_line_is_found_by_its_id_whatever_its_mark() {
    let all = "- [ ] T1 open\n  - [x] T2 done\n- [ ] T10 ten\nprose T1\n";
    assert_eq!(task_line(all, "T1").as_deref(), Some("- [ ] T1 open"));
    assert_eq!(task_line(all, "T2").as_deref(), Some("  - [x] T2 done"));
    assert_eq!(task_line(all, "T3"), None);
    assert!(is_task("T12a") && !is_task("T12ab") && !is_task("T") && !is_task("Tx"));
}

/// A commit of `subject` on `staging`'s tip writing the file `path`, `staging` moved onto it, the clone's HEAD put back: its sha.
fn touching(root: &Path, subject: &str, path: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", STAGING]);
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, subject).unwrap();
    git(root, &["add", "--", path]);
    git(root, &["commit", "-q", "-m", subject]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
}

#[test]
fn a_same_crate_sibling_s_staging_only_hand_in_starts_at_staging_s_tip() {
    // 477 T17: 476 T33, T35 and T41's lines named no sibling, yet each needed a test helper its same-crate sibling (T32, T34, T40)
    // had handed in onto staging minutes before - their trees started at develop, and each builder improvised
    let (_dir, root) = world("staging-start-sibling");
    let (develop, _) = three(&root, "- [ ] T04 a helper\n- [ ] T05 the helper's user\n");
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T04 fix crates=rust/a files=rust/a/src/x.rs\nT05 fix crates=rust/b,rust/a files=rust/a/src/y.rs\n",
    )
    .unwrap();
    let at = || staging_start(&root, "9001", &["T05".to_owned()]);
    // a hand-in of another crate, another feature's in this crate, and the task's own: none
    touching(&root, "9001 T03: elsewhere", "rust/c/src/z.rs");
    touching(&root, "9002 T04: another feature's", "rust/a/src/w.rs");
    touching(&root, "9001 T05: its own earlier part", "rust/a/src/y.rs");
    touching(&root, "a filing, no hand-in", "rust/a/src/v.rs");
    assert_eq!(at(), None);
    // a sibling's hand-in in a crate its entry names: its reason
    let sibling = touching(&root, "9001 T04: a helper", "rust/a/src/x.rs");
    assert_eq!(
        at(),
        Some(format!(
            "T05's queue entry names crate rust/a, which 9001 T04's hand-in {} changed - staging holds it and develop lacks it",
            &sibling[..10]
        ))
    );
    // develop holding it: none
    git(&root, &["update-ref", DEVELOP, &sibling]);
    assert_eq!(at(), None);
    git(&root, &["update-ref", DEVELOP, &develop]);
    // a task no queue entry names, or an entry with no crate: none
    assert_eq!(staging_start(&root, "9001", &["T06".to_owned()]), None);
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T05 fix crates=- files=-\n",
    )
    .unwrap();
    assert_eq!(at(), None);
}

#[test]
fn a_task_its_queue_entry_waits_on_whose_hand_in_only_staging_holds_starts_at_staging_s_tip() {
    // 477 T167: 484 T11's line said only "after (a)", its wait on T10 (6b5c607486, on staging alone) declared nowhere a line is
    // read; its tree started at develop and its builder laid staging in by hand, resolving 36 hand-in conflicts
    let (_dir, root) = world("staging-start-waits");
    let (develop, _) = three(
        &root,
        "- [ ] T10 split (a)\n- [ ] T11 split (b), after (a)\n",
    );
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T10 fix crates=- files=-\nT11 fix crates=- files=- waits=T10\n",
    )
    .unwrap();
    let at = || staging_start(&root, "9001", &["T11".to_owned()]);
    // nothing handed in yet: none
    assert_eq!(at(), None);
    let done = on_staging(&root, "9001 T10: split (a)");
    assert_eq!(
        at(),
        Some(format!(
            "T11's queue entry waits on 9001 T10, whose done commit {} staging holds and develop lacks",
            &done[..10]
        ))
    );
    // develop holding it: none
    git(&root, &["update-ref", DEVELOP, &done]);
    assert_eq!(at(), None);
    git(&root, &["update-ref", DEVELOP, &develop]);
    // an entry waiting on no task: none
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T11 fix crates=- files=- waits=GM\n",
    )
    .unwrap();
    assert_eq!(at(), None);
}

#[test]
fn an_unlisted_task_briefed_with_waits_on_a_task_only_staging_holds_starts_at_staging_s_tip() {
    // 477 T169: 484 T11 had no queue entry (its queue-add WAITS=T10 failed, unread) and was briefed unlisted on SCHED_OK, its
    // line saying only "after (a)": nothing a tool reads named T10, so its tree started at develop
    let (_dir, root) = world("staging-start-brief-waits");
    let (develop, _) = three(
        &root,
        "- [ ] T10 split (a)\n- [ ] T11 split (b), after (a)\n",
    );
    let done = on_staging(&root, "9001 T10: split (a)");
    let tasks = ["T11".to_owned()];
    // no queue entry and no WAITS=: none, as before
    assert_eq!(staging_start(&root, "9001", &tasks), None);
    // written as a brief takes it, more than one task and a word not a task
    let at = || staging_start_waiting(&root, "9001", &tasks, "GM, T10");
    assert_eq!(
        at(),
        Some(format!(
            "T11's brief waits on 9001 T10 (WAITS=), whose done commit {} staging holds and develop lacks",
            &done[..10]
        ))
    );
    // develop holding it: none
    git(&root, &["update-ref", DEVELOP, &done]);
    assert_eq!(at(), None);
    git(&root, &["update-ref", DEVELOP, &develop]);
    // a wait on no task, or on itself: none
    assert_eq!(staging_start_waiting(&root, "9001", &tasks, "GM"), None);
    assert_eq!(staging_start_waiting(&root, "9001", &tasks, "T11"), None);
}
