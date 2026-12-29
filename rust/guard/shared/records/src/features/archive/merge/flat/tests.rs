// The done files' merge on scratch repositories: two branches ticking into a feature's flat `tasks-done.md` and `plan-done.md`
// (no archive yet), main's merge stopped on both; the incoming side's entries kept, the stopped side's added after them; a file
// both sides created; a task ticked on both sides kept once; an edit of an older entry and a deletion left.

use std::path::{Path, PathBuf};

use super::super::resolve;
use super::RULE;
use karo_os::tempdir::TempDir;

const D: &str = "specs/open/features/465-x";
const TASKS: &str = "specs/open/features/465-x/tasks-done.md";
const PLAN: &str = "specs/open/features/465-x/plan-done.md";
const TASKS_HEAD: &str = "# 465-x - the ticked tasks, archived by `make tick`\n\n";
const PLAN_HEAD: &str = "# 465-x - the plan's finished sections\n\n";

fn git(root: &Path, args: &[&str]) -> (bool, String) {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    (said.ok(), said.out.trim().to_owned())
}

fn ok(root: &Path, args: &[&str]) -> String {
    let (done, out) = git(root, args);
    assert!(done, "git {args:?}");
    out
}

// A tick's box in tasks-done.md, as `make tick` writes it.
fn entry(t: &str, by: &str) -> String {
    format!("- [x] {t} ticked on {by}\n      research: rendering\n      verify: DONE. {by}\n")
}

// A tick's sections in plan-done.md, as the archive step writes them: its lead-in mark, the section and its Approach.
fn section(t: &str) -> String {
    format!(
        "<!-- plan-archive: archived 2026-12-01 -->\n### {t} (why)\n\n- **Approach**: {t}'s.\n\n### {t} Approach (checklist part A)\n\n1. **The goal.** {t}'s.\n\n"
    )
}

fn tasks(ts: &[(&str, &str)]) -> String {
    TASKS_HEAD.to_owned() + &ts.iter().map(|(t, by)| entry(t, by)).collect::<String>()
}

fn plan(ts: &[&str]) -> String {
    PLAN_HEAD.to_owned() + &ts.iter().map(|t| section(t)).collect::<String>()
}

// Each `(path, text)` written (a text of `None` removed) and committed on the branch checked out.
fn commit(root: &Path, files: &[(&str, Option<String>)]) {
    for (rel, text) in files {
        let at = root.join(rel);
        match text {
            Some(text) => {
                std::fs::create_dir_all(at.parent().unwrap()).unwrap();
                std::fs::write(at, text).unwrap();
            }
            None => {
                ok(root, &["rm", "-q", "--", rel]);
            }
        }
    }
    ok(root, &["add", "-A"]);
    ok(root, &["commit", "-q", "--allow-empty", "-m", "a tick"]);
}

// A repository: `base` on main, `ours` on a branch from it, `theirs` on main after it, `ours` checked out and main's merge stopped:
// the root and the unmerged paths.
fn stopped(
    t: &TempDir,
    base: &[(&str, Option<String>)],
    ours: &[(&str, Option<String>)],
    theirs: &[(&str, Option<String>)],
) -> (PathBuf, Vec<String>) {
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    ok(&root, &["init", "-q", "-b", "main"]);
    ok(&root, &["config", "user.email", "t@t"]);
    ok(&root, &["config", "user.name", "t"]);
    commit(&root, &[("README", Some("x\n".to_owned()))]);
    commit(&root, base);
    ok(&root, &["checkout", "-q", "-b", "ours"]);
    commit(&root, ours);
    ok(&root, &["checkout", "-q", "main"]);
    commit(&root, theirs);
    ok(&root, &["checkout", "-q", "ours"]);
    let (done, _) = git(&root, &["merge", "-q", "--no-edit", "main"]);
    assert!(!done);
    let unmerged = ok(&root, &["diff", "--name-only", "--diff-filter=U"]);
    (root, unmerged.lines().map(str::to_owned).collect())
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

// Three tasks ticked before the branches parted, then one by the session on staging and two by the lane on main, so both done
// files stop the merge. Main's entries are kept as published, the session's after them, each plan section whole with no heading
// of one task between another's, and no archive is made.
#[test]
fn two_branches_ticks_in_the_unarchived_done_files_are_united_the_incoming_sides_first() {
    let t = TempDir::new("flat-merge-case");
    let three = [("T01", "base"), ("T02", "base"), ("T03", "base")];
    let base = [
        (TASKS, Some(tasks(&three))),
        (PLAN, Some(plan(&["T01", "T02", "T03"]))),
    ];
    let mut mine = three.to_vec();
    mine.push(("T09", "staging"));
    let ours = [
        (TASKS, Some(tasks(&mine))),
        (PLAN, Some(plan(&["T01", "T02", "T03", "T09"]))),
    ];
    let mut main = three.to_vec();
    main.extend([("T04", "main"), ("T05", "main")]);
    let theirs = [
        (TASKS, Some(tasks(&main))),
        (PLAN, Some(plan(&["T01", "T02", "T03", "T04", "T05"]))),
    ];
    let (root, unmerged) = stopped(&t, &base, &ours, &theirs);
    assert_eq!(unmerged, [PLAN, TASKS]);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(
        done,
        [
            (PLAN.to_owned(), RULE.to_owned()),
            (TASKS.to_owned(), RULE.to_owned())
        ]
    );
    assert_eq!(ok(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    let mut want = main.clone();
    want.push(("T09", "staging"));
    assert_eq!(read(&root, TASKS), tasks(&want));
    assert_eq!(
        read(&root, PLAN),
        plan(&["T01", "T02", "T03", "T04", "T05", "T09"])
    );
    assert!(!root.join(D).join("archive").exists());
    ok(&root, &["commit", "-q", "--no-edit"]);
}

// Three hand-ins of one feature, as 528's on 2026-12-25: the second's section was put before the first's, so the file the third is laid
// on no longer opens with the third's base. Its section joins them all the same, none lost and none twice. Would catch the stop each of
// those hand-ins was joined by hand for.
#[test]
fn a_section_put_before_the_bases_last_one_still_unites() {
    let t = TempDir::new("flat-merge-between");
    let of = |ts: &[&str]| {
        let boxes: Vec<(&str, &str)> = ts.iter().map(|t| (*t, "x")).collect();
        [(TASKS, Some(tasks(&boxes))), (PLAN, Some(plan(ts)))]
    };
    let (root, unmerged) = stopped(
        &t,
        &of(&["T01", "T15"]),
        &of(&["T01", "T17", "T15", "T19"]),
        &of(&["T01", "T15", "T09"]),
    );
    assert_eq!(unmerged, [PLAN, TASKS]);
    assert_eq!(resolve(&root, &unmerged, "MERGE_HEAD").unwrap().len(), 2);
    for (path, text) in of(&["T01", "T15", "T09", "T17", "T19"]) {
        assert_eq!(read(&root, path), text.unwrap());
    }
}

// The additions found by section, where one stands before the base's last: a task both sides ticked is the incoming side's alone and
// named; a design section, which names no task, is kept once where both hold it and kept where one does; an opening line or an older
// section edited, or one removed, leaves the file.
#[test]
fn additions_found_by_section_keep_each_once_and_leave_an_edit() {
    let base = plan(&["T01", "T15"]);
    let merged =
        |ours: &str, theirs: &str| super::merged("plan-done.md", Some(&base), ours, theirs);
    assert_eq!(
        merged(
            &plan(&["T01", "T17", "T15", "T19"]),
            &plan(&["T01", "T15", "T17"])
        ),
        Some((plan(&["T01", "T15", "T17", "T19"]), vec!["T17".to_owned()]))
    );
    let design = |n: &str| {
        format!("<!-- plan-archive: archived 2026-12-01 -->\n### {n} The rerun (T01)\n\nText of {n}.\n\n")
    };
    let (d1, d2) = (design("D1"), design("D2"));
    let ours = format!("{}{d1}{d2}{}", plan(&["T01"]), section("T15"));
    let theirs = plan(&["T01", "T15"]) + &d1;
    assert_eq!(
        merged(&ours, &theirs),
        Some((format!("{theirs}{d2}"), vec![]))
    );
    let moved = plan(&["T01", "T17", "T15"]);
    assert_eq!(merged(&moved.replace("T15's", "reworded"), &theirs), None);
    assert_eq!(merged(&moved.replace("the plan's", "its"), &theirs), None);
    assert_eq!(merged(&plan(&["T17", "T15"]), &theirs), None);
}

// A new feature's first tick on each branch: both create tasks-done.md (an add/add conflict, no base) - the header once, main's
// entry then the stopped side's.
#[test]
fn a_done_file_both_sides_created_keeps_one_header() {
    let t = TempDir::new("flat-merge-added");
    let ours = [(TASKS, Some(tasks(&[("T09", "staging")])))];
    let theirs = [(TASKS, Some(tasks(&[("T04", "main")])))];
    let (root, unmerged) = stopped(&t, &[], &ours, &theirs);
    assert_eq!(unmerged, [TASKS]);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(done, [(TASKS.to_owned(), RULE.to_owned())]);
    assert_eq!(
        read(&root, TASKS),
        tasks(&[("T04", "main"), ("T09", "staging")])
    );
}

// A task ticked on both branches, before an archive: main's copy alone kept, its plan section's lead-in mark with it; the
// stopped side's other tick added after.
#[test]
fn a_task_ticked_on_both_sides_keeps_the_incoming_sides_entry_alone() {
    let t = TempDir::new("flat-merge-twice");
    let base = [
        (TASKS, Some(tasks(&[("T01", "base")]))),
        (PLAN, Some(plan(&["T01"]))),
    ];
    let ours = [
        (
            TASKS,
            Some(tasks(&[
                ("T01", "base"),
                ("T05", "staging"),
                ("T09", "staging"),
            ])),
        ),
        (PLAN, Some(plan(&["T01", "T05", "T09"]))),
    ];
    let theirs = [
        (
            TASKS,
            Some(tasks(&[("T01", "base"), ("T04", "main"), ("T05", "main")])),
        ),
        (PLAN, Some(plan(&["T01", "T04", "T05"]))),
    ];
    let (root, unmerged) = stopped(&t, &base, &ours, &theirs);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let what = format!("{RULE}; folded into the incoming side's T05 (ticked on both sides)");
    assert_eq!(
        done,
        [(PLAN.to_owned(), what.clone()), (TASKS.to_owned(), what)]
    );
    assert_eq!(
        read(&root, TASKS),
        tasks(&[
            ("T01", "base"),
            ("T04", "main"),
            ("T05", "main"),
            ("T09", "staging")
        ])
    );
    assert_eq!(read(&root, PLAN), plan(&["T01", "T04", "T05", "T09"]));
}

// The stopped side's change that is no addition (an older entry edited), and a side that removed the file, are
// left to the merge's own resolution: nothing written, the path still unmerged.
#[test]
fn an_older_entry_edited_or_a_removed_file_is_left() {
    let t = TempDir::new("flat-merge-left");
    let base = [
        (TASKS, Some(tasks(&[("T01", "base")]))),
        (PLAN, Some(plan(&["T01"]))),
    ];
    let ours = [
        (
            TASKS,
            Some(tasks(&[("T01", "staging, reworded"), ("T09", "staging")])),
        ),
        (PLAN, None),
    ];
    let theirs = [
        (TASKS, Some(tasks(&[("T01", "base"), ("T04", "main")]))),
        (PLAN, Some(plan(&["T01", "T04"]))),
    ];
    let (root, unmerged) = stopped(&t, &base, &ours, &theirs);
    assert_eq!(unmerged, [PLAN, TASKS]);
    let before = read(&root, TASKS);
    assert_eq!(resolve(&root, &unmerged, "MERGE_HEAD").unwrap(), []);
    assert_eq!(read(&root, TASKS), before);
    assert_eq!(
        ok(&root, &["diff", "--name-only", "--diff-filter=U"]),
        format!("{PLAN}\n{TASKS}")
    );
}

// A path is a flat done file only under a named feature: `specs//tasks-done.md` is none.
#[test]
fn a_done_file_of_no_feature_is_no_record() {
    assert_eq!(super::record_of(TASKS), Some("tasks-done.md"));
    assert_eq!(super::record_of("specs//tasks-done.md"), None);
    let moved = "specs/open/features/1-a/plan-done.md";
    assert_eq!(super::record_of(moved), Some("plan-done.md"));
}

// The merged text's joins: no shared header with no base (the incoming side's last line unended, so a newline is put before
// the additions); a stopped side with nothing added (the incoming side's text as it stands); additions opening with the stopped
// side's own separator (the incoming side's trailing blank lines dropped for it); and a twice-ticked section after a kept one,
// its lead-in mark cut with it.
#[test]
fn the_merged_text_joins_the_two_sides_each_way() {
    let t = "tasks-done.md";
    let (e4, e9) = (entry("T04", "main"), entry("T09", "staging"));
    let theirs = e4.trim_end();
    assert_eq!(
        super::merged(t, None, &e9, theirs),
        Some((format!("{theirs}\n{e9}"), vec![]))
    );
    let base = tasks(&[("T01", "base")]);
    let main = tasks(&[("T01", "base"), ("T04", "main")]);
    assert_eq!(
        super::merged(t, Some(&base), &base, &main),
        Some((main.clone(), vec![]))
    );
    let ours = format!("{base}\n{e9}");
    assert_eq!(
        super::merged(t, Some(&base), &ours, &format!("{main}\n")),
        Some((format!("{}\n{e9}", main.trim_end()), vec![]))
    );
    let p = "plan-done.md";
    let base = plan(&["T01"]);
    let (ours, theirs) = (plan(&["T01", "T09", "T05"]), plan(&["T01", "T05"]));
    assert_eq!(
        super::merged(p, Some(&base), &ours, &theirs),
        Some((theirs.clone() + &section("T09"), vec!["T05".to_owned()]))
    );
}
