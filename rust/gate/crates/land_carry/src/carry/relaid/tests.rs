use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;

use super::super::pick::{pick, Lines, Picked};
use super::super::Rules;
use super::{onto, store};
use crate::held::bare;

const TASKS: &str = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 [kind: docs/tooling] two\n      research: rendering\n- [ ] T03 three\n";
const PLAN: &str = "# Plan\n\nhead\n\n### T01 (one)\n\nfirst\n\n### T02 (two)\n\nstub\n";
const HOME: &str = "specs/open/features/498-a";

pub(super) fn commit(tree: &Path, subject: &str, files: &[(&str, &str)]) -> String {
    for (path, text) in files {
        if text.is_empty() {
            git(tree, &["rm", "-q", "--ignore-unmatch", "--", path]);
        } else {
            put(tree, path, text);
        }
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", subject]);
    git(tree, &["rev-parse", "HEAD"])
}

pub(super) fn task(id: &str, fields: &str, text: &str) -> String {
    format!("---\nid: {id}\n{fields}\n---\n\n{text}")
}

// A repository whose base has feature 498, open, and 312, closed, in the old layout.
fn world(tag: &str) -> (TempDir, PathBuf, String) {
    let dir = bare(tag);
    let root = dir.path().to_path_buf();
    let base = commit(
        &root,
        "base",
        &[
            ("specs/498-a/tasks.md", TASKS),
            ("specs/498-a/plan.md", PLAN),
            ("specs/498-a/spec.md", "# Spec\n\nsee specs/312-b/spec.md\n"),
            ("specs/312-b/spec.md", "# B\n"),
            ("docs/a.md", "one\n\nof specs/498-a/spec.md\n\ntwo\n"),
        ],
    );
    (dir, root, base)
}

// The move, by hand: T01 becomes a standalone task, T02 and T03 files of their own.
fn moved(root: &Path, base: &str) -> String {
    git(root, &["checkout", "-q", "--detach", base]);
    git(root, &["rm", "-rq", "specs"]);
    let two = task(
        "F498.T02",
        "title: two\ntype: Check\nkind: docs/tooling\nresearch: rendering",
        "### T02 (two)\n\nstub\n",
    );
    let files = [
        (
            "specs/open/standalone-tasks/S5.md".to_owned(),
            task("S5", "title: one\ntype: Check", "### T01 (one)\n\nfirst\n"),
        ),
        (format!("{HOME}/tasks/F498.T02.md"), two),
        (
            format!("{HOME}/tasks/F498.T03.md"),
            task("F498.T03", "title: three\ntype: Check", ""),
        ),
        (format!("{HOME}/tasks.md"), "# Tasks\n".to_owned()),
        (format!("{HOME}/plan.md"), "# Plan\n\nhead\n".to_owned()),
        (
            format!("{HOME}/spec.md"),
            "# Spec\n\nsee F312/spec.md\n".to_owned(),
        ),
        (
            "specs/closed/features/312-b/spec.md".to_owned(),
            "# B\n".to_owned(),
        ),
        (
            "specs/task-map.tsv".to_owned(),
            "498 T01\tS5\t2026-12-24\n".to_owned(),
        ),
        (
            "docs/a.md".to_owned(),
            "one\n\nof F498/spec.md\n\ntwo\n".to_owned(),
        ),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    commit(root, "the move", &files)
}

// `work` committed on `base`, then picked onto the moved tip: the paths it left there with their texts' reader.
fn carried(root: &Path, base: &str, work: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", base]);
    let sha = commit(root, "the work", work);
    let tip = moved(root, base);
    let picked = pick(root, &sha, Lines::Dropped, Rules::Every).unwrap();
    assert!(matches!(picked, Picked::Done { .. }));
    let flat = git(root, &["ls-tree", "--name-only", "HEAD", "specs/"]);
    assert_eq!(flat, "specs/closed\nspecs/open\nspecs/task-map.tsv");
    assert_eq!(git(root, &["log", "-1", "--format=%s"]), "the work");
    git(
        root,
        &["diff", "--name-status", "--no-renames", &tip, "HEAD"],
    )
}

pub(super) fn at(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn a_tip_without_the_move_or_work_cut_after_it_is_picked_as_it_is() {
    let (_dir, root, base) = world("relaid-none");
    let sha = commit(&root, "w", &[("x", "1\n")]);
    assert_eq!(onto(&root, &sha, &base).unwrap(), sha);
    moved(&root, &base);
    let after = commit(&root, "w2", &[("x", "2\n")]);
    assert_eq!(onto(&root, &after, "HEAD").unwrap(), after);
    // a first commit has no parent to be written again
    let first = git(&root, &["rev-list", "--max-parents=0", "HEAD"]);
    assert_eq!(onto(&root, &first, "HEAD").unwrap(), first);
    // the same commit each time, on the builder's words and times
    let laid = onto(&root, &sha, "HEAD").unwrap();
    assert_ne!(laid, sha);
    assert_eq!(onto(&root, &sha, "HEAD").unwrap(), laid);
    assert_eq!(onto(&root, &laid, "HEAD").unwrap(), laid);
    let said = |c: &str| git(&root, &["show", "-s", "--format=%an %at %ct %B", c]);
    assert_eq!(said(&laid), said(&sha));
}

#[test]
fn each_change_of_a_feature_arrives_in_its_file() {
    let (_dir, root, base) = world("relaid-lists");
    let tasks = "# Tasks\n\n- [ ] T01 one more\n- [ ] T02 [kind: docs/tooling] two (specs/312-b/spec.md)\n      research: rendering\n- [ ] T03 three\n- [ ] T04 [kind: speed/tooling] (waits: T03 lands) four\n";
    let plan = PLAN.replace("stub", "filled, as specs/312-b/spec.md has it")
        + "\n### T04 (four)\n\nfourth\n";
    let names = carried(
        &root,
        &base,
        &[
            ("specs/498-a/tasks.md", tasks),
            (
                "specs/498-a/plan.md",
                &plan.replace("head\n", "head, more\n"),
            ),
            ("specs/498-a/note.md", "new, of specs/498-a/plan.md\n"),
            ("specs/312-b/spec.md", "# B\n\nas specs/498-a/ was\n"),
            ("specs/700-new/tasks.md", "# T\n\n- [ ] T01 a\n"),
            (
                "docs/a.md",
                "one\n\nof specs/498-a/spec.md\n\ntwo\nand specs/<feature>/plan.md\n",
            ),
            ("rust/a.bin", "specs/498-a\n"),
        ],
    );
    assert_eq!(names, format!("M\tdocs/a.md\nA\trust/a.bin\nM\tspecs/closed/features/312-b/spec.md\nA\t{HOME}/note.md\nM\t{HOME}/plan.md\nM\t{HOME}/tasks/F498.T02.md\nA\t{HOME}/tasks/F498.T04.md\nA\tspecs/open/features/700-new/tasks.md\nA\tspecs/open/features/700-new/tasks/F700.T01.md\nM\tspecs/open/standalone-tasks/S5.md"));
    assert_eq!(
        at(&root, "docs/a.md"),
        "one\n\nof F498/spec.md\n\ntwo\nand specs/open/features/<feature>/plan.md\n"
    );
    // of a closed feature by the path alone
    assert_eq!(
        at(&root, "specs/closed/features/312-b/spec.md"),
        "# B\n\nas specs/498-a/ was\n"
    );
    assert_eq!(
        at(&root, &format!("{HOME}/note.md")),
        "new, of F498/plan.md\n"
    );
    assert_eq!(
        at(&root, &format!("{HOME}/plan.md")),
        "# Plan\n\nhead, more\n"
    );
    // the label the move added stands
    assert_eq!(
        at(&root, "specs/open/standalone-tasks/S5.md"),
        task(
            "S5",
            "title: one more\ntype: Check",
            "### T01 (one)\n\nfirst\n"
        )
    );
    assert_eq!(
        at(&root, &format!("{HOME}/tasks/F498.T02.md")),
        task(
            "F498.T02",
            "title: two (F312/spec.md)\ntype: Check\nkind: docs/tooling\nresearch: rendering",
            "### T02 (two)\n\nfilled, as F312/spec.md has it\n"
        )
    );
    assert_eq!(
        at(&root, &format!("{HOME}/tasks/F498.T04.md")),
        task(
            "F498.T04",
            "title: four\ntype: Speed-up\nwaits-on: F498.T03\nkind: speed/tooling",
            "### T04 (four)\n\nfourth\n"
        )
    );
}

#[test]
fn a_tick_closes_the_task_s_file_and_the_archive_keeps_what_it_held() {
    let (_dir, root, base) = world("relaid-tick");
    let open = "# Tasks\n\n- [ ] T03 three\n";
    let pointer = karo_records::features::tasks::POINTER;
    let done = "# 498-a - the ticked tasks\n\n- [x] T01 one\n      verify: DONE. a\n- [x] T02 [kind: docs/tooling] two\n      research: rendering\n      verify: DONE. b\n";
    let names = carried(
        &root,
        &base,
        &[
            (
                "specs/498-a/tasks.md",
                &open.replace("# Tasks\n", &format!("# Tasks\n\n{pointer}\n")),
            ),
            ("specs/498-a/tasks-done.md", done),
            (
                "specs/498-a/plan.md",
                "# Plan\n\nhead\n\n### T01 (one)\n\nfirst\n",
            ),
            ("specs/498-a/plan-done.md", "# p\n\n### T02 (two)\n\nstub\n"),
        ],
    );
    assert_eq!(names, format!("A\tspecs/closed/standalone-tasks/S5.md\nD\t{HOME}/tasks/F498.T02.md\nA\t{HOME}/tasks/closed/F498.T02.md\nD\tspecs/open/standalone-tasks/S5.md"));
    assert_eq!(
        at(&root, &format!("{HOME}/tasks/closed/F498.T02.md")),
        task(
            "F498.T02",
            "title: two\ntype: Check\nkind: docs/tooling\nresearch: rendering\nverify: DONE. b",
            "### T02 (two)\n\nstub\n"
        )
    );
    assert_eq!(
        at(&root, "specs/closed/standalone-tasks/S5.md"),
        task(
            "S5",
            "title: one\ntype: Check\nverify: DONE. a",
            "### T01 (one)\n\nfirst\n"
        )
    );
}

#[test]
fn a_task_filed_as_a_file_or_taken_out_or_filed_already_is_met() {
    let (_dir, root, base) = world("relaid-files");
    let filed = task("F498.T09", "title: nine of specs/312-b", "x\n");
    // T03 taken out; a task's file and a malformed one added
    let names = carried(
        &root,
        &base,
        &[
            (
                "specs/498-a/tasks.md",
                &TASKS.replace("- [ ] T03 three\n", ""),
            ),
            ("specs/498-a/tasks/F498.T09.md", &filed),
            ("specs/498-a/tasks/F498.T10.md", "no header\n"),
        ],
    );
    assert_eq!(
        names,
        format!(
            "D\t{HOME}/tasks/F498.T03.md\nA\t{HOME}/tasks/F498.T09.md\nA\t{HOME}/tasks/F498.T10.md"
        )
    );
    assert_eq!(
        at(&root, &format!("{HOME}/tasks/F498.T09.md")),
        task("F498.T09", "title: nine of F312", "x\n")
    );
}

// `work` picked onto the moved tip with `later` landed on it: the paths left in conflict.
fn stopped(root: &Path, base: &str, work: &[(&str, &str)], later: &[(&str, &str)]) -> Vec<String> {
    git(root, &["checkout", "-q", "--detach", base]);
    let sha = commit(root, "the work", work);
    moved(root, base);
    commit(root, "later", later);
    match pick(root, &sha, Lines::Dropped, Rules::Every).unwrap() {
        Picked::Done { .. } => Vec::new(),
        Picked::Stopped { conflicted, .. } => conflicted,
    }
}

#[test]
fn two_edits_of_one_field_conflict_and_a_task_filed_twice_is_one() {
    let (_dir, root, base) = world("relaid-conflict");
    let three = format!("{HOME}/tasks/F498.T03.md");
    let work = TASKS.replace("three", "trois");
    let theirs = task("F498.T03", "title: tres\ntype: Check", "");
    assert_eq!(
        stopped(
            &root,
            &base,
            &[("specs/498-a/tasks.md", &work)],
            &[(&three, &theirs)]
        ),
        [three.clone()]
    );
    git(&root, &["cherry-pick", "--abort"]);
    // the same task filed at the tip already
    let four = format!("{HOME}/tasks/F498.T04.md");
    let work = format!("{TASKS}- [ ] T04 four\n");
    let same = task("F498.T04", "title: four\ntype: bug", "");
    let none: [String; 0] = [];
    assert_eq!(
        stopped(
            &root,
            &base,
            &[("specs/498-a/tasks.md", &work), ("x", "1\n")],
            &[(&four, &same)]
        ),
        none
    );
    assert_eq!(at(&root, &four), same);
    // another task under its id
    let other = task("F498.T04", "title: another\ntype: bug", "");
    assert_eq!(
        stopped(
            &root,
            &base,
            &[("specs/498-a/tasks.md", &work)],
            &[(&four, &other)]
        ),
        [four]
    );
}

#[test]
fn a_task_closed_at_the_tip_stays_closed_and_a_reopened_one_opens() {
    let (_dir, root, base) = world("relaid-closed");
    let (three, closed) = (
        format!("{HOME}/tasks/F498.T03.md"),
        format!("{HOME}/tasks/closed/F498.T03.md"),
    );
    let done = task("F498.T03", "title: three\ntype: Check\nverify: DONE.", "");
    let work = TASKS.replace("three", "three more");
    let later = [(three.as_str(), ""), (closed.as_str(), done.as_str())];
    let none: [String; 0] = [];
    assert_eq!(
        stopped(&root, &base, &[("specs/498-a/tasks.md", &work)], &later),
        none
    );
    assert_eq!(at(&root, &closed), done.replace("three", "three more"));
    assert!(!root.join(&three).exists());
    // the base had it ticked in its list, and the work opens it
    git(&root, &["checkout", "-q", "--detach", &base]);
    let ticked = commit(
        &root,
        "ticked",
        &[("specs/498-a/tasks.md", &TASKS.replace("[ ] T03", "[x] T03"))],
    );
    assert_eq!(
        stopped(&root, &ticked, &[("specs/498-a/tasks.md", TASKS)], &later),
        none
    );
    assert!(root.join(&three).exists() && !root.join(&closed).exists());
}

#[test]
fn a_task_the_tip_has_as_no_file_is_a_file_of_the_work_s() {
    let (_dir, root, base) = world("relaid-lost");
    let work = TASKS.replace("three", "three more");
    let three = format!("{HOME}/tasks/F498.T03.md");
    let lines = format!("{HOME}/tasks.md");
    // still a line at the tip: the work's own file stops as an edit of what is not there
    let later = [
        (three.as_str(), ""),
        (lines.as_str(), "# Tasks\n\n- [ ] T03 three\n"),
    ];
    assert_eq!(
        stopped(&root, &base, &[("specs/498-a/tasks.md", &work)], &later),
        [three]
    );
}

#[test]
fn two_features_of_one_number_keep_their_names_and_a_line_the_move_left_stays() {
    let (_dir, root, base) = world("relaid-shared");
    git(&root, &["checkout", "-q", "--detach", &base]);
    let doc = "left specs/498-a/x\n\nb\n";
    let base = commit(
        &root,
        "more",
        &[
            ("specs/196-x/spec.md", "x\n"),
            ("specs/196-y/spec.md", "y\n"),
            ("docs/b.md", doc),
        ],
    );
    let work = format!("{doc}\nsee specs/196-x/spec.md\n");
    let later = [
        ("specs/closed/features/196-x/spec.md", "x\n"),
        ("specs/closed/features/196-y/spec.md", "y\n"),
    ];
    let none: [String; 0] = [];
    assert_eq!(stopped(&root, &base, &[("docs/b.md", &work)], &later), none);
    assert_eq!(
        at(&root, "docs/b.md"),
        "left specs/498-a/x\n\nb\n\nsee 196-x/spec.md\n"
    );
}

#[test]
fn a_git_that_fails_is_said() {
    let (_dir, root, base) = world("relaid-git");
    let store = store::Store::new(&root);
    let err = store
        .line(&["rev-parse", "--verify", "no-such"])
        .unwrap_err();
    let want = "git rev-parse --verify no-such failed: ";
    assert!(err.starts_with(want), "{err}");
    assert_eq!(store.text(&base, "none"), None);
}

// Would catch: an author, a time, an encoding or a message lost, or a signature kept that no longer signs the commit.
#[test]
fn a_commit_written_again_keeps_all_but_its_tree_its_parent_and_its_signature() {
    let head = b"tree 1\nparent 2\nauthor A <a@b> 5 +0100\ncommitter C <c@d> 6 +0000\n";
    let rest = b"encoding ISO-8859-1\ngpgsig -----BEGIN\n author x\n -----END\n\nun \xe9t\xe9\n\nauthor y\n";
    let raw = [&head[..], rest].concat();
    let kept = b"tree 8\nparent 9\nauthor A <a@b> 5 +0100\ncommitter C <c@d> 6 +0000\nencoding ISO-8859-1\n\n";
    let own = [&kept[..], b"un \xe9t\xe9\n\nauthor y\n"].concat();
    assert_eq!(store::again(&raw, "8", "9", None), own);
    let given = [&kept[..], b"why\n"].concat();
    assert_eq!(store::again(&raw, "8", "9", Some("why\n")), given);
}

mod copies;

// Would catch: a task filed before the move that arrives with no type, or a line without what it touches; and an edit or a tick of a
// standalone task's file, to which the move gave a type, that conflicts with that or loses it.
#[test]
fn a_task_filed_before_the_move_arrives_typed_and_a_standalone_one_s_file_is_laid_over_the_tip_s() {
    let (_dir, root, base) = world("relaid-types");
    let path = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let shut = "specs/closed/standalone-tasks/S9.md";
    let [eight, nine, ten, eleven] = ["S8", "S9", "S10", "S11"].map(path);
    let plain = |id: &str| task(id, "title: a thing", "Why.\n");
    let typed = |id: &str| task(id, "title: a thing\ntype: Map", "Why.\n");
    git(&root, &["checkout", "-q", "--detach", &base]);
    let base = commit(
        &root,
        "two",
        &[(&eight, &plain("S8")), (&nine, &plain("S9"))],
    );
    let edited = plain("S8").replace("Why.", "As specs/312-b/spec.md says.");
    let ticked = task("S9", "title: a thing\nverify: DONE. seen", "Why.\n");
    let lines = format!("{TASKS}- [ ] T04 a hook, rust/x/a.rs, specs/498-a/plan.md\n");
    let sha = commit(
        &root,
        "the work",
        &[
            (&eight, &edited),
            (&nine, ""),
            (shut, &ticked),
            (&ten, &task("S10", "title: a flaky test", "")),
            (&eleven, "no header\n"),
            ("specs/498-a/tasks.md", &lines),
        ],
    );
    moved(&root, &base);
    commit(
        &root,
        "the move's types",
        &[(&eight, &typed("S8")), (&nine, &typed("S9"))],
    );
    let picked = pick(&root, &sha, Lines::Dropped, Rules::Every).unwrap();
    assert!(matches!(picked, Picked::Done { .. }));
    assert_eq!(
        at(&root, &eight),
        typed("S8").replace("Why.", "As F312/spec.md says.")
    );
    assert!(!root.join(&nine).exists());
    let fields = "title: a thing\ntype: Map\nverify: DONE. seen";
    assert_eq!(at(&root, shut), task("S9", fields, "Why.\n"));
    assert_eq!(
        at(&root, &ten),
        task("S10", "title: a flaky test\ntype: Check", "")
    );
    assert_eq!(at(&root, &eleven), "no header\n");
    let four =
        "title: a hook, rust/x/a.rs, F498/plan.md\ntype: Hook\ntouches: rust/x/a.rs, F498/plan.md";
    assert_eq!(
        at(&root, &format!("{HOME}/tasks/F498.T04.md")),
        task("F498.T04", four, "")
    );
}
