// The staging start's reasons; the handout's own start at `staging`'s tip is tested in the task crate's
// `builder_tree/tests/staging_start.rs`.

use std::path::{Path, PathBuf};

use super::*;
use l7r_os::tempdir::TempDir;

use crate::testkit::git;

fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let root = dir.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "start"]);
    (dir, root)
}

// `develop` one commit past the start, `staging` another holding `tasks` as the feature's tasks.md: `(develop, staging)`, the
// clone's HEAD left at the start.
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

// A commit on `parent` holding `tasks` as the feature's tasks.md, `staging` moved onto it, the clone's HEAD put back: its sha.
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

// A commit of `subject` on `staging`'s tip, `staging` moved onto it, the clone's HEAD put back: its sha.
fn on_staging(root: &Path, subject: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "--detach", STAGING]);
    git(root, &["commit", "-q", "--allow-empty", "-m", subject]);
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
    git(root, &["checkout", "-q", "--detach", &head]);
    sha
}

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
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

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_staging_only_commit_named_by_digits_alone_starts_at_staging_s_tip() {
    // about one sha in a hundred abbreviates to ten digits and no letter; a tag of digits stands in for it
    let (_dir, root) = world("staging-start-digits");
    let (_, staging) = three(&root, "- [ ] T02 another task\n");
    git(&root, &["update-ref", "refs/tags/1234567", &staging]);
    filed(&root, &staging, "- [ ] T01 finish what 1234567 began\n");
    assert_eq!(
        staging_start(&root, "9001", &["T01".to_owned()]),
        Some("T01's line names 1234567, which staging holds and develop lacks".to_owned())
    );
}

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_line_naming_a_task_whose_done_commit_only_staging_holds_starts_at_staging_s_tip() {
    // a task is followed to its done commit by the commit's subject or by its done ref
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
    // the task's own number on its line is no dependency
    filed(&root, &tip, "- [ ] T01 like T01 before it\n");
    assert_eq!(at(), None);
}

// A task whose code was handed in under the id it had before a move is found by its new id: named on the line, by the commit's subject
// or its done ref, or a sibling in the crate the task's queue entry names.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_moved_task_is_found_by_the_commit_that_names_its_old_id() {
    let (_dir, root) = world("staging-start-moved");
    let line = "- [ ] T01 after T05\n- [ ] T02 a user\n- [ ] T05 the moved\n";
    let (_, staging) = three(&root, line);
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(
        root.join(l7r_records::features::moved::MAP),
        "8001 T622\t9001 T05\t2026-12-18\n",
    )
    .unwrap();
    let at = || staging_start(&root, "9001", &["T01".to_owned()]);
    let says = |sha: &str| {
        Some(format!(
            "T01's line names 9001 T05, whose done commit {} staging holds and develop lacks",
            &sha[..10]
        ))
    };
    assert_eq!(at(), None);
    let done = on_staging(&root, "8001 T622: the wait cut");
    assert_eq!(at(), says(&done));
    git(&root, &["update-ref", STAGING, &staging]);
    let bare = on_staging(&root, "a subject naming no task");
    assert_eq!(at(), None);
    git(&root, &["update-ref", "refs/l7r/done/8001-T622", &bare]);
    assert_eq!(at(), says(&bare));
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    // a sibling's hand-in in the crate its entry names, and its own earlier part, each under an old id; a standalone task by its own
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T02 fix crates=rust/a files=rust/a/src/x.rs\nT05 fix crates=rust/a files=rust/a/src/x.rs\n",
    )
    .unwrap();
    let begun = |t: &str| staging_start(&root, "9001", &[t.to_owned()]);
    let old = touching(&root, "8001 T622: a helper", "rust/a/src/x.rs");
    let named = format!("which 9001 T05's hand-in {} changed", &old[..10]);
    assert!(begun("T02").unwrap().contains(&named), "{:?}", begun("T02"));
    let own = format!("T05's own earlier hand-in {} staging", &old[..10]);
    let why = begun("T05").unwrap();
    assert!(why.starts_with(&own), "{why}");
    let lone = now(&root, STANDALONE, "S7");
    assert_eq!(lone, (STANDALONE.to_owned(), "S7".to_owned()));
}

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_line_naming_a_task_its_task_branch_keeps_at_a_staging_only_commit_starts_at_staging_s_tip() {
    // a done commit kept on its handout's task branch, here as its second task, is found as by its done ref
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

// A commit of `subject` on `staging`'s tip writing the file `path`, `staging` moved onto it, the clone's HEAD put back: its sha.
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

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_same_crate_sibling_s_staging_only_hand_in_starts_at_staging_s_tip() {
    // a line seldom names the sibling whose test helper it needs, handed in onto staging just before: started at develop, its builder
    // would write the helper again
    let (_dir, root) = world("staging-start-sibling");
    let (develop, _) = three(&root, "- [ ] T04 a helper\n- [ ] T05 the helper's user\n");
    std::fs::create_dir_all(root.join("specs/9001-x")).unwrap();
    std::fs::write(
        root.join("specs/9001-x/queue.txt"),
        "T04 fix crates=rust/a files=rust/a/src/x.rs\nT05 fix crates=rust/b,rust/a files=rust/a/src/y.rs\n",
    )
    .unwrap();
    let at = || staging_start(&root, "9001", &["T05".to_owned()]);
    // a hand-in of another crate, and another feature's in this crate: none
    touching(&root, "9001 T03: elsewhere", "rust/c/src/z.rs");
    touching(&root, "9002 T04: another feature's", "rust/a/src/w.rs");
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

// Would catch: a closing half handed develop's tip without its own build half's code (529 T01, 2026-12-26).
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_task_whose_own_build_half_only_staging_holds_starts_at_staging_s_tip() {
    let (_dir, root) = world("staging-start-own");
    let (develop, _) = three(&root, "- [ ] T01 in two halves\n- [ ] T02 another\n");
    let start = |t: &str| staging_start(&root, "9001", &[t.to_owned()]);
    let says = |t: &str, sha: &str| {
        Some(format!(
            "{t}'s own earlier hand-in {} staging holds and develop lacks",
            &sha[..10]
        ))
    };
    // a filing that names it, another feature's task of its number, and its branch left at the commit a released tree started from: none
    on_staging(&root, "9001 T01 filed");
    let tip = on_staging(&root, "9002 T01: another feature's");
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &tip]);
    assert_eq!(start("T01"), None);
    // its build half: its reason, and none for a task that is no part of it
    let half = on_staging(&root, "9001 T01: the build half");
    assert_eq!(start("T01"), says("T01", &half));
    assert_eq!(start("T02"), None);
    // a bundle's hand-in is each of its tasks' own, the newest named
    let both = on_staging(&root, "9001 T01, T02: a second part");
    assert_eq!(start("T01"), says("T01", &both));
    assert_eq!(start("T02"), says("T02", &both));
    // develop holding it: none
    git(&root, &["update-ref", DEVELOP, &both]);
    assert_eq!(start("T01"), None);
    git(&root, &["update-ref", DEVELOP, &develop]);
    // a standalone task's, whose hand-in names no feature
    let lone = on_staging(&root, "S7: the build half");
    assert_eq!(
        own_part(&root, STANDALONE, "S7").as_deref(),
        Some(&lone[..10])
    );
}

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_task_its_queue_entry_waits_on_whose_hand_in_only_staging_holds_starts_at_staging_s_tip() {
    // a line that says only "after (a)" names no task a tool can read, so the queue entry's waits= is what brings T10's work into the tree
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

// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn an_unlisted_task_briefed_with_waits_on_a_task_only_staging_holds_starts_at_staging_s_tip() {
    // the task has no queue entry, and its line says only "after (a)", so the brief's WAITS= is all that names T10
    let (_dir, root) = world("staging-start-brief-waits");
    let (develop, _) = three(
        &root,
        "- [ ] T10 split (a)\n- [ ] T11 split (b), after (a)\n",
    );
    let done = on_staging(&root, "9001 T10: split (a)");
    let tasks = ["T11".to_owned()];
    // no queue entry and no WAITS=: none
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

// A task filed onto `staging` alone and put first waits for no promotion; one past the first of the list, or off it, does.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn a_prioritized_task_starts_at_staging_and_one_not_among_the_first_does_not() {
    let (_dir, root) = world("staging-start-first");
    three(&root, "- [ ] T01 plain\n- [ ] T02 plain\n");
    let common = root.join(".git");
    let mut list: Vec<String> = (10..18).map(|n| format!("9001 T{n}")).collect();
    list.push("9001 T02".to_owned());
    list[0] = "9001 T01".to_owned();
    l7r_lane::pool_hold::run::write_priority(&common, &list, "u").unwrap();
    let start = |t: &str| staging_start(&root, "9001", &[t.to_owned()]);
    let why = start("T01").unwrap();
    let first = why.starts_with("T01 is among the first of the priority");
    assert!(first, "{why}");
    assert_eq!(start("T02"), None);
}

// Would catch: a line indexed under another task than the one that asks for it alone, or the last of two in place of the first.
// Asserts WORK_COMPARED_WITH_DEVELOP.staging_start.
#[test]
fn every_task_s_line_read_at_once_is_the_line_each_is_given_alone() {
    let all = "# T9\n- [ ] T1 one\n  - [x] S2 two\n- [ ] T1 again\n- [\nT3 no box\n- [ ]\n";
    let lines = task_lines(all);
    let ids = ["T1", "S2", "T3", "T9"];
    let each = ids.map(|t| task_line(all, t));
    assert_eq!(ids.map(|t| lines.get(t).cloned()), each);
    assert_eq!(each[0].as_deref(), Some("- [ ] T1 one"));
    assert_eq!(lines.len(), 2);
}
