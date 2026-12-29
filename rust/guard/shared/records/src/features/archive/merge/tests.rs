// The archive's merge rule on scratch repositories: two ticks' parts numbered alike, the incoming side's kept and the stopped
// side's renumbered after them; a note alone unmerged written again; a side that is not JSON refused.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::{feature_of, merged, rename, resolve, run, seq, spawn_failed, RULE};
use crate::features::archive::{fold, INDEX, NOTE};
use karo_os::tempdir::TempDir;

const D: &str = "specs/open/features/461-x";

fn sh(root: &Path, args: &[&str]) -> (bool, String) {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    (said.ok(), said.out.trim().to_owned())
}

fn git(root: &Path, args: &[&str]) -> String {
    let (ok, out) = sh(root, args);
    assert!(ok, "git {args:?}");
    out
}

// Each of `ticks` folded into its own part on `branch` (created at `from` where given), committed.
fn tick(root: &Path, branch: &str, from: Option<&str>, ticks: &[&str]) {
    match from {
        Some(f) => git(root, &["checkout", "-q", "-b", branch, f]),
        // an unborn branch has nothing to check out
        None => sh(root, &["checkout", "-q", branch]).1,
    };
    let d = root.join(D);
    std::fs::create_dir_all(&d).unwrap();
    for t in ticks {
        std::fs::write(
            d.join("tasks-done.md"),
            format!("# 461-x - ticked\n\n- [x] {t} ticked\n"),
        )
        .unwrap();
        fold(&d, true).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "tick"]);
}

// A repository whose `main` holds parts 001 and 002, `ours` one tick and `main` two ticks after it, `ours` checked out with
// `main`'s merge stopped: the unmerged paths.
fn stopped(t: &TempDir) -> (std::path::PathBuf, Vec<String>) {
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1", "T2"]);
    tick(&root, "ours", Some("main"), &["T92"]);
    tick(&root, "main", None, &["T240", "T193"]);
    git(&root, &["checkout", "-q", "ours"]);
    let (ok, _) = sh(&root, &["merge", "-q", "--no-edit", "main"]);
    assert!(!ok);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    (root, unmerged.lines().map(str::to_owned).collect())
}

// Asserts PLAN_READ_BY_SECTION.part_numbers.
#[test]
fn two_ticks_parts_numbered_alike_merge_with_the_stopped_sides_part_renumbered_after_the_incoming_sides(
) {
    let t = TempDir::new("archive-merge-case");
    let (root, unmerged) = stopped(&t);
    assert_eq!(unmerged, [format!("{D}/{NOTE}"), format!("{D}/{INDEX}")]);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let what = format!("{RULE}; renumbered tasks-done/003-T92-T92.md -> tasks-done/005-T92-T92.md");
    assert_eq!(
        done,
        [
            (format!("{D}/{INDEX}"), what.clone()),
            (format!("{D}/{NOTE}"), what)
        ]
    );
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(D).join(INDEX)).unwrap()).unwrap();
    let parts = [
        "001-T1-T1",
        "002-T2-T2",
        "003-T240-T240",
        "004-T193-T193",
        "005-T92-T92",
    ];
    let want: Vec<String> = parts.iter().map(|p| format!("tasks-done/{p}.md")).collect();
    assert_eq!(index["parts"]["tasks-done.md"], json!(want));
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T92"],
        json!(["tasks-done/005-T92-T92.md"])
    );
    let part =
        std::fs::read_to_string(root.join(D).join("archive/tasks-done/005-T92-T92.md")).unwrap();
    assert!(part.starts_with("# 461-x - tasks-done.md, part 5 (T92 to T92)"));
    assert!(!root
        .join(D)
        .join("archive/tasks-done/003-T92-T92.md")
        .exists());
    let note = std::fs::read_to_string(root.join(D).join(NOTE)).unwrap();
    assert!(note.contains("`tasks-done/005-T92-T92.md`") && !note.contains("003-T92"));
    // the note alone unmerged: written again from the index as it stands, nothing renumbered
    std::fs::write(root.join(D).join(NOTE), "stale\n").unwrap();
    let again = resolve(
        &root,
        &[format!("{D}/{NOTE}"), "rust/lib.rs".to_owned()],
        "MERGE_HEAD",
    )
    .unwrap();
    assert_eq!(again, [(format!("{D}/{NOTE}"), RULE.to_owned())]);
    assert_eq!(
        std::fs::read_to_string(root.join(D).join(NOTE)).unwrap(),
        note
    );
}

#[test]
fn a_side_that_is_not_json_is_refused_and_a_path_of_no_archive_is_left() {
    let t = TempDir::new("archive-merge-bad");
    let (root, unmerged) = stopped(&t);
    let index = format!("{D}/{INDEX}");
    karo_os::testkit::git::stage(&root, &index, [Some("{}"), Some("not json"), Some("{}")]);
    let why = resolve(&root, &unmerged, "MERGE_HEAD").unwrap_err();
    assert!(why.starts_with(&format!("{D}/{INDEX} (stage 2 is not JSON")));
    assert_eq!(
        resolve(
            &root,
            &["specs/open/features/461-x/plan.md".to_owned()],
            "MERGE_HEAD"
        ),
        Ok(Vec::new())
    );
    assert_eq!(
        feature_of("specs/open/features/461-x/sub/archive/index.json"),
        None
    );
    assert_eq!(feature_of("other/461-x/archive/INDEX.md"), None);
    let moved = "specs/closed/features/461-x";
    let index = format!("{moved}/archive/index.json");
    assert_eq!(feature_of(&index), Some(moved));
    assert_eq!(seq("tasks-done/x-T1.md"), 0);
}

// Asserts PLAN_READ_BY_SECTION.part_numbers.
#[test]
fn a_record_only_one_side_added_to_keeps_its_names_and_a_key_only_the_stopped_side_holds_is_kept() {
    let base = json!({"parts": {"plan-done.md": ["plan-done/001-T1-T1.md"]}});
    let ours = json!({
        "parts": {"plan-done.md": ["plan-done/001-T1-T1.md", "plan-done/002-T9-T9.md"]},
        "tasks": {"plan-done.md": {"T9": ["plan-done/002-T9-T9.md"]}},
        "kept": 1
    });
    let theirs = json!({"parts": {"plan-done.md": ["plan-done/001-T1-T1.md"]}, "bound": 2});
    let (out, renamed, _) = merged(&base, &ours, &theirs);
    assert!(renamed.is_empty());
    assert_eq!(out["parts"]["plan-done.md"], ours["parts"]["plan-done.md"]);
    assert_eq!(
        out["tasks"]["plan-done.md"]["T9"],
        json!(["plan-done/002-T9-T9.md"])
    );
    assert_eq!(
        (out["kept"].clone(), out["bound"].clone()),
        (json!(1), json!(2))
    );
}

#[test]
fn a_git_call_that_fails_is_none_where_it_may_and_else_named_and_a_non_object_side_is_merged_as_is()
{
    let t = TempDir::new("archive-merge-run");
    assert_eq!(run(&t, &["show", ":9:nowhere"], true), Ok(None));
    let why = run(&t, &["show", ":9:nowhere"], false).unwrap_err();
    assert!(why.starts_with("git show :9:nowhere failed: "));
    assert_eq!(spawn_failed(std::io::Error::other("gone")), "gone");
    let (out, renamed, _) = merged(&json!({}), &Value::Null, &Value::Null);
    assert_eq!((out, renamed.len()), (Value::Null, 0));
}

// A renamed part whose first line is no part header is moved as it is, its text untouched.
#[test]
fn a_renamed_part_with_no_part_header_is_moved_unchanged() {
    let t = TempDir::new("archive-merge-rename");
    let root = t.join("repo");
    let dir = root.join(D).join(super::DIR);
    std::fs::create_dir_all(&dir).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(dir.join("001-a.md"), "no header\n").unwrap();
    git(&root, &["add", "-A"]);
    assert_eq!(rename(&root, D, "001-a.md", "002-a.md"), Ok(()));
    assert_eq!(
        std::fs::read_to_string(dir.join("002-a.md")).unwrap(),
        "no header\n"
    );
}

// One task ticked on both branches (the session's tick on staging, the lane's on main), each archiving its own part. The
// stopped side's copy is folded into the incoming side's: its part removed, the index naming the incoming part alone, so the
// feature's tasks read as one hold the task's line once, as the duplicate-id check asks.
#[test]
fn a_task_ticked_on_both_sides_keeps_the_incoming_sides_part_and_drops_the_stopped_sides() {
    let t = TempDir::new("archive-merge-twice");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1", "T2"]);
    tick(&root, "ours", Some("main"), &["T163", "T170"]);
    tick(&root, "main", None, &["T5", "T163"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert!(done[0]
        .1
        .contains("tasks-done/003-T163-T163.md (T163, ticked on both sides)"));
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(D).join(INDEX)).unwrap()).unwrap();
    let parts = [
        "001-T1-T1",
        "002-T2-T2",
        "003-T5-T5",
        "004-T163-T163",
        "005-T170-T170",
    ];
    let want: Vec<String> = parts.iter().map(|p| format!("tasks-done/{p}.md")).collect();
    assert_eq!(index["parts"]["tasks-done.md"], json!(want));
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T163"],
        json!(["tasks-done/004-T163-T163.md"])
    );
    let dir = root.join(D);
    assert!(!dir.join("archive/tasks-done/003-T163-T163.md").exists());
    assert_eq!(
        git(
            &root,
            &[
                "ls-files",
                "--",
                &format!("{D}/archive/tasks-done/003-T163-T163.md")
            ]
        ),
        ""
    );
    let all = crate::features::tasks::done_text(&dir).unwrap();
    assert_eq!(crate::features::tasks::taken(&all), Vec::<String>::new());
    assert_eq!(all.matches("- [x] T163").count(), 1);
}

// A stopped side's part holding a task the incoming side archived AND one it did not keeps the other task alone, renumbered.
#[test]
fn a_part_holding_a_twice_ticked_task_and_another_keeps_the_other_alone() {
    let base = json!({"parts": {"tasks-done.md": ["tasks-done/001-T1-T1.md"]}});
    let mixed = "tasks-done/002-T163-T170.md";
    let ours = json!({
        "parts": {"tasks-done.md": ["tasks-done/001-T1-T1.md", mixed]},
        "tasks": {"tasks-done.md": {"T163": [mixed], "T170": [mixed]}}
    });
    let theirs = json!({
        "parts": {"tasks-done.md": ["tasks-done/001-T1-T1.md", "tasks-done/002-T163-T163.md"]},
        "tasks": {"tasks-done.md": {"T163": ["tasks-done/002-T163-T163.md"]}}
    });
    let (out, renamed, folded) = merged(&base, &ours, &theirs);
    assert_eq!(renamed[mixed], "tasks-done/003-T163-T170.md");
    assert_eq!(folded, [(mixed.to_owned(), vec!["T163".to_owned()], false)]);
    assert_eq!(
        out["tasks"]["tasks-done.md"]["T163"],
        json!(["tasks-done/002-T163-T163.md"])
    );
    assert_eq!(
        out["tasks"]["tasks-done.md"]["T170"],
        json!(["tasks-done/003-T163-T170.md"])
    );
    let head = "# 461-x - tasks-done.md, part 2 (T163 to T170)\n\n";
    let text = format!("{head}- [x] T163 ticked\n  note\n- [x] T170 ticked\n");
    let got = super::strip("tasks-done.md", &text, &["T163".to_owned()]);
    assert_eq!(got, format!("{head}- [x] T170 ticked\n"));
    // a part with no header line is cut all the same
    let got = super::strip(
        "tasks-done.md",
        "- [x] T163 a\n- [x] T170 b\n",
        &["T163".to_owned()],
    );
    assert_eq!(got, "- [x] T170 b\n");
}

// The stopped side ticked two tasks in one part and the incoming side one of them: the other stays, in its renumbered part, and
// the twice-ticked one's line is cut from it on disk.
// Asserts PLAN_READ_BY_SECTION.part_numbers.
#[test]
fn a_shared_part_is_cut_on_disk_and_renumbered() {
    let t = TempDir::new("archive-merge-shared");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1"]);
    git(&root, &["checkout", "-q", "-b", "ours"]);
    let d = root.join(D);
    std::fs::write(
        d.join("tasks-done.md"),
        "# 461-x - ticked\n\n- [x] T163 ticked\n- [x] T170 ticked\n",
    )
    .unwrap();
    fold(&d, true).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tick"]);
    tick(&root, "main", None, &["T163"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert!(done[0]
        .1
        .contains("renumbered tasks-done/002-T163-T170.md -> tasks-done/003-T163-T170.md"));
    git(&root, &["commit", "-q", "--no-edit"]);
    let part = std::fs::read_to_string(d.join("archive/tasks-done/003-T163-T170.md")).unwrap();
    assert!(part.ends_with("\n\n- [x] T170 ticked\n"), "{part}");
    let all = crate::features::tasks::done_text(&d).unwrap();
    assert_eq!(all.matches("- [x] T163").count(), 1);
    assert_eq!(all.matches("- [x] T170").count(), 1);
}

// A repository with `main` at part 001, `ours` ticking `mine` and `main` ticking `incoming`, each tick's line worded by its
// branch (so two parts of one name differ), `ours` checked out with `main`'s merge stopped: the root and the unmerged paths.
fn stopped_worded(
    t: &TempDir,
    mine: &[&[&str]],
    incoming: &[&[&str]],
) -> (std::path::PathBuf, Vec<String>) {
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1"]);
    git(&root, &["branch", "ours"]);
    let d = root.join(D);
    for (branch, ticks) in [("ours", mine), ("main", incoming)] {
        git(&root, &["checkout", "-q", branch]);
        for group in ticks {
            let lines: String = group.iter().fold(String::new(), |mut out, t| {
                let _ = writeln!(out, "- [x] {t} ticked on {branch}");
                out
            });
            std::fs::write(
                d.join("tasks-done.md"),
                format!("# 461-x - ticked\n\n{lines}"),
            )
            .unwrap();
            fold(&d, true).unwrap();
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "tick"]);
    }
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    (root, unmerged.lines().map(str::to_owned).collect())
}

// Both branches tick the same task as their next part, so both add a part of one name (an add/add conflict on the part itself),
// and each ticks one more task as part 003. The same-name part is folded into the incoming side's, the other renumbered,
// nothing left unmerged for the caller.
#[test]
fn a_same_name_part_both_sides_added_is_folded_into_the_incoming_sides_and_resolved() {
    let t = TempDir::new("archive-merge-same-name");
    let (root, unmerged) = stopped_worded(&t, &[&["T5"], &["T9"]], &[&["T5"], &["T8"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T5.md");
    assert!(unmerged.contains(&part), "{unmerged:?}");
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let left = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(left, "");
    let said = &done.iter().find(|(p, _)| *p == part).unwrap().1;
    let fold = "002-T5-T5.md (T5, ticked on both sides)";
    assert!(said.contains(fold), "{said}");
    git(&root, &["commit", "-q", "--no-edit"]);
    let dir = root.join(D);
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(INDEX)).unwrap()).unwrap();
    let want: Vec<String> = ["001-T1-T1", "002-T5-T5", "003-T8-T8", "004-T9-T9"]
        .iter()
        .map(|p| format!("tasks-done/{p}.md"))
        .collect();
    assert_eq!(index["parts"]["tasks-done.md"], json!(want));
    let kept = std::fs::read_to_string(root.join(&part)).unwrap();
    assert!(kept.contains("- [x] T5 ticked on main"), "{kept}");
    assert!(!kept.contains("<<<"), "{kept}");
    let all = crate::features::tasks::done_text(&dir).unwrap();
    assert_eq!(all.matches("- [x] T5").count(), 1, "{all}");
    assert_eq!(all.matches("- [x] T9").count(), 1, "{all}");
}

// The same-name part alone conflicts (both indexes alike, so neither the index nor the note is unmerged): the incoming
// side's copy is kept and the part reported resolved.
#[test]
fn a_same_name_part_alone_unmerged_keeps_the_incoming_sides_copy() {
    let t = TempDir::new("archive-merge-same-alone");
    let (root, unmerged) = stopped_worded(&t, &[&["T5"]], &[&["T5"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T5.md");
    assert_eq!(unmerged, [part.clone()]);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let left = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(left, "");
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].0, part);
    assert!(std::fs::read_to_string(root.join(&part))
        .unwrap()
        .contains("ticked on main"));
}

// A same-name part whose stopped-side copy holds a task the incoming side's does not keeps the incoming copy at the name, and
// the stopped side's other task, its twice-ticked pieces cut, is renumbered after.
// Asserts PLAN_READ_BY_SECTION.part_numbers.
#[test]
fn a_same_name_part_holding_another_task_keeps_it_renumbered() {
    let t = TempDir::new("archive-merge-same-mixed");
    let (root, unmerged) = stopped_worded(&t, &[&["T5", "T6", "T7"]], &[&["T5", "T7"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T7.md");
    assert!(unmerged.contains(&part), "{unmerged:?}");
    resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let left = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(left, "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let dir = root.join(D);
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(INDEX)).unwrap()).unwrap();
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T6"],
        json!(["tasks-done/003-T5-T7.md"])
    );
    assert_eq!(
        index["tasks"]["tasks-done.md"]["T5"],
        json!(["tasks-done/002-T5-T7.md"])
    );
    let moved = std::fs::read_to_string(dir.join("archive/tasks-done/003-T5-T7.md")).unwrap();
    let head = "# 461-x - tasks-done.md, part 3 (T5 to T7)";
    assert!(moved.starts_with(head), "{moved}");
    assert!(moved.contains("- [x] T6 ticked on ours"), "{moved}");
    assert!(!moved.contains("T5 ticked"), "{moved}");
    let all = crate::features::tasks::done_text(&dir).unwrap();
    for id in ["T5", "T6", "T7"] {
        let n = all.matches(&format!("- [x] {id} ")).count();
        assert_eq!(n, 1, "{id}");
    }
}

// A same-name part both sides added whose incoming side's index newly names none of its tasks (its `tasks` entry gone):
// nothing folds, so the stopped side's copy is split out whole, renumbered after the incoming copy, which keeps the name.
#[test]
fn a_same_name_part_with_nothing_ticked_twice_is_split_out_whole() {
    let t = TempDir::new("archive-merge-same-uncut");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1"]);
    tick(&root, "ours", Some("main"), &["T5"]);
    git(&root, &["checkout", "-q", "main"]);
    let d = root.join(D);
    std::fs::write(
        d.join("tasks-done.md"),
        "# 461-x - ticked\n\n- [x] T5 ticked on main\n",
    )
    .unwrap();
    fold(&d, true).unwrap();
    let mut index: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join(INDEX)).unwrap()).unwrap();
    index["tasks"]["tasks-done.md"]
        .as_object_mut()
        .unwrap()
        .remove("T5");
    std::fs::write(d.join(INDEX), index.to_string()).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tick"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    let kept = std::fs::read_to_string(d.join("archive/tasks-done/002-T5-T5.md")).unwrap();
    assert!(kept.contains("- [x] T5 ticked on main\n"));
    let moved = std::fs::read_to_string(d.join("archive/tasks-done/003-T5-T5.md")).unwrap();
    assert!(moved.starts_with("# 461-x - tasks-done.md, part 3 ("));
    assert!(moved.ends_with("- [x] T5 ticked\n"));
}

// A part the base held and one side renamed away (an earlier merge's renumbering) leaves the merged index; the side that still
// holds it unchanged does not bring it back, which would leave the index naming a part with no file.
#[test]
fn a_part_one_side_renamed_away_leaves_the_merged_index() {
    let (p96, p97, p98) = (
        "plan-done/096-T151-T151.md",
        "plan-done/097-T343-T343.md",
        "plan-done/098-T151-T151.md",
    );
    let (p97b, p99) = ("plan-done/097-T342-T342.md", "plan-done/099-T343-T343.md");
    let base = json!({
        "parts": {"plan-done.md": [p96, p97]},
        "tasks": {"plan-done.md": {"T151": [p96], "T343": [p97]}}
    });
    // the stopped side took main's 097 and renamed its own 097 to 099
    let ours = json!({
        "parts": {"plan-done.md": [p96, p97b, p99]},
        "tasks": {"plan-done.md": {"T151": [p96], "T342": [p97b], "T343": [p99]}}
    });
    // the incoming side kept 097 as the base had it and added 098
    let theirs = json!({
        "parts": {"plan-done.md": [p96, p97, p98]},
        "tasks": {"plan-done.md": {"T151": [p96, p98], "T343": [p97]}}
    });
    let (out, renamed, _) = merged(&base, &ours, &theirs);
    let (to97, to99) = (&renamed[p97b], &renamed[p99]);
    assert_eq!(out["parts"]["plan-done.md"], json!([p96, p98, to97, to99]));
    assert_eq!(out["tasks"]["plan-done.md"]["T343"], json!([to99]));
    // the other way about: the incoming side renamed the base's part away, and the stopped side's index still names it
    let (out, _, _) = merged(&base, &theirs, &ours);
    assert_eq!(
        out["parts"]["plan-done.md"],
        json!([p96, p97b, p99, "plan-done/100-T151-T151.md"])
    );
    assert_eq!(out["tasks"]["plan-done.md"]["T343"], json!([p99]));
}

// A part one side dropped with its task (an eject's untick) takes the task's entry with it, whichever side dropped it; an entry
// naming no part to begin with stands.
#[test]
fn a_part_one_side_dropped_with_its_task_takes_the_tasks_entry_with_it() {
    let (p1, p2, p3) = (
        "tasks-done/001-T1-T1.md",
        "tasks-done/002-T2-T2.md",
        "tasks-done/003-T3-T3.md",
    );
    let base = json!({
        "parts": {"tasks-done.md": [p1, p2]},
        "tasks": {"tasks-done.md": {"T0": [], "T1": [p1], "T2": [p2]}}
    });
    let ejected = json!({
        "parts": {"tasks-done.md": [p1]},
        "tasks": {"tasks-done.md": {"T0": [], "T1": [p1]}}
    });
    let ticked = json!({
        "parts": {"tasks-done.md": [p1, p2, p3]},
        "tasks": {"tasks-done.md": {"T0": [], "T1": [p1], "T2": [p2], "T3": [p3]}}
    });
    for (ours, theirs) in [(&ejected, &ticked), (&ticked, &ejected)] {
        let (out, _, _) = merged(&base, ours, theirs);
        assert_eq!(out["parts"]["tasks-done.md"], json!([p1, p3]));
        let tasks = out["tasks"]["tasks-done.md"].as_object().unwrap();
        assert_eq!(tasks.keys().collect::<Vec<_>>(), ["T0", "T1", "T3"]);
        assert_eq!(tasks["T0"], json!([]));
    }
}

// The incoming side archived a task into a part the base held, adding no part (so nothing collides), and the stopped side
// ticked that task and another into a new part of its own. That part is judged by the incoming side's index, not the merged
// one, which names the stopped side's unrenamed part too: the twice-ticked task's piece is cut from it in place, its name kept,
// and the task stands once.
#[test]
fn a_twice_ticked_task_in_a_part_the_incoming_side_never_added_is_cut_in_place() {
    let t = TempDir::new("archive-merge-in-place");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1"]);
    git(&root, &["checkout", "-q", "-b", "ours"]);
    let d = root.join(D);
    std::fs::write(
        d.join("tasks-done.md"),
        "# 461-x - ticked\n\n- [x] T163 ticked\n- [x] T170 ticked\n",
    )
    .unwrap();
    fold(&d, true).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tick"]);
    git(&root, &["checkout", "-q", "main"]);
    let first = d.join("archive/tasks-done/001-T1-T1.md");
    let text = std::fs::read_to_string(&first).unwrap();
    std::fs::write(&first, format!("{text}- [x] T163 ticked on main\n")).unwrap();
    let mut index: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join(INDEX)).unwrap()).unwrap();
    index["tasks"]["tasks-done.md"]["T163"] = json!(["tasks-done/001-T1-T1.md"]);
    std::fs::write(d.join(INDEX), index.to_string()).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tick"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    assert!(unmerged.contains(&format!("{D}/{INDEX}")), "{unmerged:?}");
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    assert!(done[0]
        .1
        .contains("002-T163-T170.md (T163, ticked on both sides)"));
    git(&root, &["commit", "-q", "--no-edit"]);
    let part = std::fs::read_to_string(d.join("archive/tasks-done/002-T163-T170.md")).unwrap();
    assert!(part.ends_with("\n\n- [x] T170 ticked\n"), "{part}");
    let all = crate::features::tasks::done_text(&d).unwrap();
    assert_eq!(all.matches("- [x] T163").count(), 1, "{all}");
    assert_eq!(all.matches("- [x] T170").count(), 1, "{all}");
}

// An archive part the incoming side deleted (by an eject's revert, say) and the stopped side holds, listed in the merged index:
// a modify/delete conflict with no stage 3, on which `checkout --theirs` fails. The stopped side's copy is kept, since the
// ejected change comes back through its repair. A part with no side left to check out is left unresolved, its caller naming it
// as a stop, never an error that stops the rest.
#[test]
fn a_part_the_incoming_side_deleted_keeps_the_stopped_sides_copy_and_one_with_no_side_is_left() {
    let t = TempDir::new("archive-merge-deleted");
    let root = t.join("repo");
    let d = root.join(D);
    std::fs::create_dir_all(d.join("archive/tasks-done")).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let part = "tasks-done/091-T141-T141.md";
    let at = format!("{D}/archive/{part}");
    std::fs::write(
        root.join(&at),
        "# 461-x - tasks-done.md, part 91 (T141 to T141)\n\nA\n",
    )
    .unwrap();
    std::fs::write(d.join(INDEX), "{\"parts\": {}, \"tasks\": {}}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["checkout", "-q", "-b", "ours"]);
    std::fs::write(
        root.join(&at),
        "# 461-x - tasks-done.md, part 91 (T141 to T141)\n\nB\n",
    )
    .unwrap();
    let index =
        json!({"parts": {"tasks-done.md": [part]}, "tasks": {"tasks-done.md": {"T141": [part]}}});
    std::fs::write(d.join(INDEX), index.to_string()).unwrap();
    git(&root, &["commit", "-qam", "repair"]);
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["rm", "-q", &at]);
    git(&root, &["commit", "-qm", "eject revert"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = vec![at.clone()];
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), at);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    let what = format!("{RULE}; folded into the incoming side's {part} (the incoming side deleted it: the stopped side's copy kept)");
    assert_eq!(done, [(at.clone(), what)]);
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    assert!(std::fs::read_to_string(root.join(&at))
        .unwrap()
        .ends_with("B\n"));
    // the same stop with its stopped side's stage gone too: no side to check out, the part left unmerged and unnamed
    git(&root, &["merge", "--abort"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    karo_os::testkit::git::stage(&root, &at, [Some("A\n"), None, None]);
    let staged = |root: &Path| git(root, &["ls-files", "-u", "--", &at]);
    assert!(staged(&root).ends_with(&format!(" 1\t{at}")));
    assert_eq!(resolve(&root, &unmerged, "MERGE_HEAD"), Ok(Vec::new()));
    assert!(staged(&root).ends_with(&format!(" 1\t{at}")));
}

// A part the stopped side added that is itself unmerged: the incoming side carries a stray copy at its name, not in its index,
// as where a hand-in's scratch commit holds an earlier base's copy of a part. Git refuses to move a conflicted path, so the
// stopped side's copy is taken first, then moved to the next number.
#[test]
fn a_part_the_stopped_side_added_that_is_itself_unmerged_is_taken_and_renumbered() {
    let t = TempDir::new("archive-merge-unmerged-part");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1"]);
    tick(&root, "ours", Some("main"), &["T92"]);
    let ours =
        std::fs::read_to_string(root.join(D).join("archive/tasks-done/002-T92-T92.md")).unwrap();
    tick(&root, "main", None, &["T240"]);
    let stray = format!("{D}/archive/tasks-done/002-T92-T92.md");
    std::fs::write(root.join(&stray), "# a stray copy an earlier base left\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a stray copy"]);
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "main"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    assert!(unmerged.contains(&stray), "{unmerged:?}");
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert!(done[0]
        .1
        .ends_with("renumbered tasks-done/002-T92-T92.md -> tasks-done/003-T92-T92.md"));
    // the moved part's old path is named resolved too, so the carry's other rules stop on nothing the rule settled
    assert!(done.iter().any(|(p, _)| *p == stray), "{done:?}");
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let moved =
        std::fs::read_to_string(root.join(D).join("archive/tasks-done/003-T92-T92.md")).unwrap();
    assert_eq!(moved, ours.replacen("part 2 (", "part 3 (", 1));
    assert!(!root.join(&stray).exists());
}

// A part of the base moved by BOTH sides (each an earlier carry's renumbering) beside a part each added. The stopped side's
// moved copy folds into the incoming side's, whether the two moved it to one name or two, and is never renumbered as a part of
// its own, which would archive its task twice.
#[test]
fn a_base_part_both_sides_moved_folds_into_the_incoming_sides_copy() {
    let (p1, p2) = ("tasks-done/001-T1-T1.md", "tasks-done/002-T45-T45.md");
    let (p85, p89, p4) = (
        "tasks-done/003-T85-T85.md",
        "tasks-done/003-T89-T89.md",
        "tasks-done/004-T45-T45.md",
    );
    let base = json!({
        "parts": {"tasks-done.md": [p1, p2]},
        "tasks": {"tasks-done.md": {"T1": [p1], "T45": [p2]}}
    });
    let ours = json!({
        "parts": {"tasks-done.md": [p1, p85, p4]},
        "tasks": {"tasks-done.md": {"T1": [p1], "T85": [p85], "T45": [p4]}}
    });
    let theirs = json!({
        "parts": {"tasks-done.md": [p1, p89, p4]},
        "tasks": {"tasks-done.md": {"T1": [p1], "T89": [p89], "T45": [p4]}}
    });
    let (out, renamed, folded) = merged(&base, &ours, &theirs);
    let p85to = "tasks-done/005-T85-T85.md";
    assert_eq!(out["parts"]["tasks-done.md"], json!([p1, p89, p4, p85to]));
    assert_eq!(out["tasks"]["tasks-done.md"]["T45"], json!([p4]));
    assert_eq!(renamed.keys().collect::<Vec<_>>(), [p85]);
    assert_eq!(folded, [(p4.to_owned(), vec!["T45".to_owned()], true)]);
    // moved to two names: the stopped side's 004 folds, the incoming side's 005 alone names its task
    let p5 = "tasks-done/005-T45-T45.md";
    let theirs = json!({
        "parts": {"tasks-done.md": [p1, p89, p5]},
        "tasks": {"tasks-done.md": {"T1": [p1], "T89": [p89], "T45": [p5]}}
    });
    let (out, _, folded) = merged(&base, &ours, &theirs);
    assert_eq!(out["tasks"]["tasks-done.md"]["T45"], json!([p5]));
    assert!(!super::listed(&out, p4));
    assert_eq!(folded, [(p4.to_owned(), vec!["T45".to_owned()], true)]);
    // one side alone moved it: the other still holds the base's part, so nothing folds
    let theirs = json!({
        "parts": {"tasks-done.md": [p1, p2, p89]},
        "tasks": {"tasks-done.md": {"T1": [p1], "T89": [p89], "T45": [p2]}}
    });
    assert!(merged(&base, &ours, &theirs).2.is_empty());
}

// `from` moved to `to` in the archive on the branch checked out, its index and header with it, committed.
fn move_part(root: &Path, from: &str, to: &str) {
    let d = root.join(D);
    let index = std::fs::read_to_string(d.join(INDEX)).unwrap();
    std::fs::write(d.join(INDEX), index.replace(from, to)).unwrap();
    let (a, b) = (format!("{D}/archive/{from}"), format!("{D}/archive/{to}"));
    git(root, &["mv", "--", &a, &b]);
    let text = std::fs::read_to_string(root.join(&b)).unwrap();
    std::fs::write(root.join(&b), super::renumbered(&text, from, to).unwrap()).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "move"]);
}

// The same on a repository: both branches moved one part of the base to 004 beside their own 003; the stopped merge resolves
// with its task archived once, at 004, and the stopped side's 003 renumbered after it.
#[test]
fn a_part_both_sides_moved_alike_is_archived_once_after_the_merge() {
    let t = TempDir::new("archive-merge-moved-both");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1", "T45"]);
    let (p2, p4) = ("tasks-done/002-T45-T45.md", "tasks-done/004-T45-T45.md");
    for (branch, task) in [("ours", "T85"), ("theirs", "T89")] {
        tick(&root, branch, Some("main"), &[task]);
        move_part(&root, p2, p4);
    }
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, &["merge", "-q", "--no-edit", "theirs"]).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let dir = root.join(D);
    let index: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(INDEX)).unwrap()).unwrap();
    assert_eq!(index["tasks"]["tasks-done.md"]["T45"], json!([p4]));
    let files = git(
        &root,
        &["ls-files", "--", &format!("{D}/archive/tasks-done/")],
    );
    assert_eq!(files.matches("-T45-T45.md").count(), 1, "{files}");
    assert!(files.contains("005-T85-T85.md"), "{files}");
    let all = crate::features::tasks::done_text(&dir).unwrap();
    assert_eq!(all.matches("- [x] T45").count(), 1);
}

// The stopped merge of `theirs`, both branches having moved `old` to a name of its own, as git leaves it: `old` with its base stage
// alone, and one text, the two headers between conflict markers, the stage of both new names. git's merge in memory follows no
// rename, so the stages are set as `carry/tests/e2e.rs` shows the real git leaves them. The unmerged paths.
fn moved_apart(root: &Path, old: &str, mine: &str, kept: &str) -> Vec<String> {
    assert!(!sh(root, &["merge", "-q", "--no-edit", "theirs"]).0);
    let at = |part: &str| format!("{D}/archive/{part}");
    let text = "<<<<<<<< HEAD\n# 461-x - tasks-done.md, part 4 (\n========\n# 461-x - tasks-done.md, part 5 (\n>>>>>>>> theirs\n";
    karo_os::testkit::git::stage(root, &at(old), [Some("the base's\n"), None, None]);
    karo_os::testkit::git::stage(root, &at(mine), [None, Some(text), None]);
    karo_os::testkit::git::stage(root, &at(kept), [None, None, Some(text)]);
    let unmerged = git(root, &["diff", "--name-only", "--diff-filter=U"]);
    let unmerged: Vec<String> = unmerged.lines().map(str::to_owned).collect();
    for part in [old, mine, kept] {
        assert!(unmerged.contains(&at(part)), "{unmerged:?}");
    }
    unmerged
}

// The two branches moved one part of the base to two names. git then leaves the old name with neither side's copy, and writes one text,
// the two headers between conflict markers, as both new names' stages. The incoming side's part stands as its commit has it, the old
// name is resolved, and nothing in the merge's commit holds a marker.
// Asserts PLAN_READ_BY_SECTION.part_numbers.
#[test]
fn a_part_the_two_sides_renumbered_apart_keeps_the_incoming_commits_own_copy() {
    let t = TempDir::new("archive-merge-moved-apart");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1", "T45"]);
    let old = "tasks-done/002-T45-T45.md";
    let (mine, kept) = ("tasks-done/004-T45-T45.md", "tasks-done/005-T45-T45.md");
    for (branch, task, to) in [("ours", "T85", mine), ("theirs", "T89", kept)] {
        tick(&root, branch, Some("main"), &[task]);
        move_part(&root, old, to);
    }
    git(&root, &["checkout", "-q", "ours"]);
    let at = |part: &str| format!("{D}/archive/{part}");
    let unmerged = moved_apart(&root, old, mine, kept);
    let done = resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    for part in [old, mine, kept] {
        assert!(done.iter().any(|(p, _)| *p == at(part)), "{done:?}");
    }
    let said = format!("taken out, neither side holding it: {old}");
    assert!(done[0].1.contains(&said), "{done:?}");
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    git(&root, &["commit", "-q", "--no-edit"]);
    let of = |rev: &str| git(&root, &["show", &format!("{rev}:{}", at(kept))]);
    assert_eq!(of("HEAD"), of("theirs"));
    let files = git(&root, &["ls-files", "--", &at("tasks-done/")]);
    assert_eq!(files.matches("-T45-T45.md").count(), 1, "{files}");
}

// The stopped side's part, renumbered from the base's and holding another task beside it, is no copy of the incoming side's: it is
// renumbered again, from its own commit's text and not from the stage git wrote the two headers into.
#[test]
fn a_renumbered_part_the_stopped_side_keeps_is_moved_from_its_own_commits_copy() {
    let t = TempDir::new("archive-merge-moved-kept");
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    tick(&root, "main", None, &["T1", "T45"]);
    let old = "tasks-done/002-T45-T45.md";
    let (mine, theirs) = ("tasks-done/004-T45-T45.md", "tasks-done/005-T45-T45.md");
    for (branch, task, to) in [("ours", "T85", mine), ("theirs", "T89", theirs)] {
        tick(&root, branch, Some("main"), &[task]);
        move_part(&root, old, to);
    }
    // the stopped side's index names a second task in the part, so the two copies are not alike
    git(&root, &["checkout", "-q", "ours"]);
    let index = root.join(D).join(INDEX);
    let mut held: Value = serde_json::from_str(&std::fs::read_to_string(&index).unwrap()).unwrap();
    held["tasks"]["tasks-done.md"]["T46"] = json!([mine]);
    std::fs::write(&index, held.to_string()).unwrap();
    git(&root, &["commit", "-qam", "a second task"]);
    let unmerged = moved_apart(&root, old, mine, theirs);
    resolve(&root, &unmerged, "MERGE_HEAD").unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    let to = "tasks-done/006-T45-T45.md";
    let text = std::fs::read_to_string(root.join(D).join("archive").join(to)).unwrap();
    let head = "# 461-x - tasks-done.md, part 6 (";
    assert!(text.starts_with(head), "{text}");
    assert!(!text.contains("<<<<<<<"), "{text}");
}

// An unmerged part its side's commit lacks, one an earlier pick left staged: the stage's text is its copy, and where that is git's
// text of both sides it is refused by its path, never staged with the markers in it.
#[test]
fn a_staged_part_its_commit_lacks_is_taken_from_the_stage_unless_it_holds_markers() {
    let t = TempDir::new("archive-merge-staged-part");
    let (root, _) = stopped(&t);
    let at = format!("{D}/archive/tasks-done/009-T9-T9.md");
    let staged = |text: &str| karo_os::testkit::git::stage(&root, &at, [None, Some(text), None]);
    staged("its own\n");
    assert_eq!(super::side_taken(&root, super::OURS, &at), Ok(true));
    assert_eq!(git(&root, &["show", &format!(":{at}")]), "its own");
    staged("<<<<<<<< HEAD\na\n========\nb\n>>>>>>>> theirs\n");
    let why = super::side_taken(&root, super::OURS, &at).unwrap_err();
    let named = why.starts_with(&at) && why.contains("HEAD holds no copy");
    assert!(named, "{why}");
}
