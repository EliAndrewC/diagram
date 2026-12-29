use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::git;
use karo_os::tempdir::TempDir;

use super::super::super::pick::{pick, Lines, Picked};
use super::super::super::Rules;
use super::super::tests::{at, commit, task};
use super::onto;
use crate::held::bare;

const STUB: &str = "### S1 (<why>)\n\n- **Approach**: <what changes>.\n\n1. **The goal.** <the place>\n2. **The constraints.** <the rules>\n3. **The end.** <the exits>\n";

fn open(id: &str) -> String {
    format!("specs/open/standalone-tasks/{id}.md")
}

fn closed(id: &str) -> String {
    format!("specs/closed/standalone-tasks/{id}.md")
}

fn stub(id: &str) -> String {
    task(id, &format!("title: the work of {id}\ntype: Lane"), STUB)
}

// A repository whose base holds the open stubs of S1 and S2 and F498.T02's.
fn world(tag: &str) -> (TempDir, PathBuf, String) {
    based(bare(tag))
}

// [`world`] in the repository `dir`.
fn based(dir: TempDir) -> (TempDir, PathBuf, String) {
    let root = dir.path().to_path_buf();
    let feature = task("F498.T02", "title: two", "the section\n");
    let base = commit(
        &root,
        "base",
        &[
            (&open("S1"), &stub("S1")),
            (&open("S2"), &stub("S2")),
            // the folder goes on: git takes one that is emptied for a renamed folder
            (&open("S3"), &stub("S3")),
            ("specs/open/features/498-a/tasks/F498.T02.md", &feature),
            ("specs/open/features/498-a/spec.md", "# Spec\n"),
        ],
    );
    (dir, root, base)
}

type Files<'a> = [(&'a str, &'a str)];

// `work` and `later` each committed on `base`: the two commits, HEAD at `later`.
fn both(root: &Path, base: &str, work: &Files, later: &Files) -> (String, String) {
    git(root, &["checkout", "-q", "--detach", base]);
    let sha = commit(root, "the work", work);
    git(root, &["checkout", "-q", "--detach", base]);
    (sha, commit(root, "later", later))
}

// [`both`], the work then picked onto `later`: the paths it changed there, or those left in conflict.
fn picked(root: &Path, base: &str, work: &Files, later: &Files) -> Result<String, Vec<String>> {
    let (sha, tip) = both(root, base, work, later);
    match pick(root, &sha, Lines::Dropped, Rules::Every).unwrap() {
        Picked::Done { .. } => Ok(git(
            root,
            &["diff", "--name-status", "--no-renames", &tip, "HEAD"],
        )),
        Picked::Stopped { conflicted, .. } => {
            git(root, &["cherry-pick", "--abort"]);
            Err(conflicted)
        }
    }
}

// Would catch: a feature's task lost sight of where it closed alone, or with its feature.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn a_feature_s_task_is_followed_too() {
    let (_dir, root, base) = world("followed-feature");
    let was = "specs/open/features/498-a/tasks/F498.T02.md";
    let edited = at(&root, was).replace("the section", "the section, more");
    for now in [
        "specs/open/features/498-a/tasks/closed/F498.T02.md",
        "specs/closed/features/498-a/tasks/closed/F498.T02.md",
    ] {
        let done = task("F498.T02", "title: two\nverify: DONE.", "the section\n");
        let names = picked(&root, &base, &[(was, &edited)], &[(was, ""), (now, &done)]);
        assert_eq!(names.unwrap(), format!("M\t{now}"));
        assert_eq!(at(&root, now), done.replace("section", "section, more"));
    }
}

// Would catch: the base's edit of an open task lost, or left in an open copy, where the work finishes that task; and two edits of one
// line taken without a word, or stopped at another task's file.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn a_task_the_work_finishes_takes_the_base_s_edit_with_it() {
    let (_dir, root, base) = world("followed-ticked");
    let done = stub("S1").replace("type: Lane", "type: Lane\nverify: DONE.");
    let work: &Files = &[(&open("S1"), ""), (&closed("S1"), &done)];
    let noted = stub("S1").replace("<the exits>", "said at the base");
    let names = picked(&root, &base, work, &[(&open("S1"), &noted)]).unwrap();
    assert_eq!(names, format!("A\t{}\nD\t{}", closed("S1"), open("S1")));
    let want = done.replace("<the exits>", "said at the base");
    assert_eq!(at(&root, &closed("S1")), want);
    // the base did not change it
    let names = picked(&root, &base, work, &[("b", "1\n")]).unwrap();
    assert_eq!(names, format!("A\t{}\nD\t{}", closed("S1"), open("S1")));
    // both changed one line
    let other = stub("S1").replace("type: Lane", "type: Hook");
    let done = done.replace("type: Lane", "type: Map");
    let work: &Files = &[(&open("S1"), ""), (&closed("S1"), &done)];
    let stopped = picked(&root, &base, work, &[(&open("S1"), &other)]);
    assert_eq!(stopped, Err(vec![open("S1")]));
}

// Would catch: a merge made a commit of one parent, by which its copy could no longer be taken against its first.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn a_commit_whose_tasks_stand_and_a_merge_are_themselves() {
    let (_dir, root, base) = world("followed-same");
    let (sha, tip) = both(&root, &base, &[(&open("S2"), "x\n")], &[("b", "1\n")]);
    assert_eq!(onto(&root, &sha, &tip).unwrap(), sha);
    assert_eq!(onto(&root, &tip, &sha).unwrap(), tip);
    git(&root, &["merge", "-q", "--no-edit", &sha]);
    let merge = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(onto(&root, &merge, &base).unwrap(), merge);
}

mod e2e;
