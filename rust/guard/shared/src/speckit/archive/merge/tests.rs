//! The archive's merge rule (464 T133) on scratch repositories: two ticks' parts numbered alike, the incoming side's kept and the
//! stopped side's renumbered after them; a note alone unmerged written again; a side that is not JSON refused.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use super::{feature_of, merged, rename, resolve, resolve_picked, run, seq, spawn_failed, RULE};
use crate::speckit::archive::{fold, INDEX, NOTE};
use crate::tempdir::TempDir;

const D: &str = "specs/461-x";

fn sh(root: &Path, args: &[&str]) -> (bool, String) {
    let o = crate::spawn::output(Command::new("git").arg("-C").arg(root).args(args)).unwrap();
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).trim().to_owned(),
    )
}

fn git(root: &Path, args: &[&str]) -> String {
    let (ok, out) = sh(root, args);
    assert!(ok, "git {args:?}");
    out
}

/// Each of `ticks` folded into its own part on `branch` (created at `from` where given), committed.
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

/// A repository whose `main` holds parts 001 and 002, `ours` its tick of T92 and `main` its ticks of T240 and T193 after it, `ours`
/// checked out with `main`'s merge stopped: the unmerged paths.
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

#[test]
fn two_ticks_parts_numbered_alike_merge_with_the_stopped_sides_part_renumbered_after_the_incoming_sides(
) {
    let t = TempDir::new("archive-merge-case");
    let (root, unmerged) = stopped(&t);
    assert_eq!(unmerged, [format!("{D}/{NOTE}"), format!("{D}/{INDEX}")]);
    let done = resolve(&root, &unmerged).unwrap();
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
    let again = resolve(&root, &[format!("{D}/{NOTE}"), "rust/lib.rs".to_owned()]).unwrap();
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
    let bad = crate::spawn::spawn(
        Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped()),
    )
    .and_then(|mut c| {
        use std::io::Write as _;
        c.stdin.take().unwrap().write_all(b"not json")?;
        c.wait_with_output()
    })
    .unwrap();
    let sha = String::from_utf8_lossy(&bad.stdout).trim().to_owned();
    let info = format!("100644 {sha} 2\t{D}/{INDEX}\n");
    let mut c = crate::spawn::spawn(
        Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["update-index", "--index-info"])
            .stdin(std::process::Stdio::piped()),
    )
    .unwrap();
    {
        use std::io::Write as _;
        c.stdin.take().unwrap().write_all(info.as_bytes()).unwrap();
    }
    assert!(c.wait().unwrap().success());
    let why = resolve(&root, &unmerged).unwrap_err();
    assert!(why.starts_with(&format!("{D}/{INDEX} (stage 2 is not JSON")));
    assert_eq!(
        resolve(&root, &["specs/461-x/plan.md".to_owned()]),
        Ok(Vec::new())
    );
    assert_eq!(feature_of("specs/461-x/sub/archive/index.json"), None);
    assert_eq!(feature_of("other/461-x/archive/INDEX.md"), None);
    assert_eq!(seq("tasks-done/x-T1.md"), 0);
}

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

/// 464 T155: a renamed part whose first line is no part header is moved as it is, its text untouched.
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

/// 465 T05: the T163 case - one task ticked on both branches (the session's tick on staging, the lane's on main, 2026-12-01), each
/// archiving its own part (028 and 036). The stopped side's copy is folded into the incoming side's: its part removed, the index
/// naming the incoming part alone, so the feature's tasks read as one hold the task's line once (464 T131's check 7).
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
    let done = resolve(&root, &unmerged).unwrap();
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
    let all = crate::speckit::tasks::done_text(&dir).unwrap();
    assert_eq!(crate::speckit::tasks::taken(&all), Vec::<String>::new());
    assert_eq!(all.matches("- [x] T163").count(), 1);
}

/// 465 T05: a stopped side's part holding a task the incoming side archived AND one it did not keeps the other task alone, renumbered.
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

/// 465 T05: the stopped side ticked T163 and T170 in one part, the incoming side T163 alone - T170 stays, in its renumbered part, and
/// T163's line is cut from it on disk.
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
    let done = resolve(&root, &unmerged).unwrap();
    assert!(done[0]
        .1
        .contains("renumbered tasks-done/002-T163-T170.md -> tasks-done/003-T163-T170.md"));
    git(&root, &["commit", "-q", "--no-edit"]);
    let part = std::fs::read_to_string(d.join("archive/tasks-done/003-T163-T170.md")).unwrap();
    assert!(part.ends_with("\n\n- [x] T170 ticked\n"), "{part}");
    let all = crate::speckit::tasks::done_text(&d).unwrap();
    assert_eq!(all.matches("- [x] T163").count(), 1);
    assert_eq!(all.matches("- [x] T170").count(), 1);
}

/// A repository with `main` at part 001 (T1), `ours` ticking `mine` and `main` ticking `incoming`, each tick's line worded by its
/// branch (so two parts of one name differ), `ours` checked out with `main`'s merge stopped: the root and the unmerged paths.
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

/// 465 T06: both branches tick T5 as their next part, so both add `002-T5-T5.md` (an add/add conflict on the part itself), and
/// each ticks one more task as part 003. The same-name part is folded into the incoming side's, the other renumbered, nothing left
/// unmerged for the caller.
#[test]
fn a_same_name_part_both_sides_added_is_folded_into_the_incoming_sides_and_resolved() {
    let t = TempDir::new("archive-merge-same-name");
    let (root, unmerged) = stopped_worded(&t, &[&["T5"], &["T9"]], &[&["T5"], &["T8"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T5.md");
    assert!(unmerged.contains(&part), "{unmerged:?}");
    let done = resolve(&root, &unmerged).unwrap();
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
    let all = crate::speckit::tasks::done_text(&dir).unwrap();
    assert_eq!(all.matches("- [x] T5").count(), 1, "{all}");
    assert_eq!(all.matches("- [x] T9").count(), 1, "{all}");
}

/// 465 T06: the same-name part alone conflicts (both indexes alike, so neither the index nor the note is unmerged): the incoming
/// side's copy is kept and the part reported resolved.
#[test]
fn a_same_name_part_alone_unmerged_keeps_the_incoming_sides_copy() {
    let t = TempDir::new("archive-merge-same-alone");
    let (root, unmerged) = stopped_worded(&t, &[&["T5"]], &[&["T5"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T5.md");
    assert_eq!(unmerged, [part.clone()]);
    let done = resolve(&root, &unmerged).unwrap();
    let left = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(left, "");
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].0, part);
    assert!(std::fs::read_to_string(root.join(&part))
        .unwrap()
        .contains("ticked on main"));
}

/// 465 T06: a same-name part whose stopped-side copy holds a task the incoming side's does not (T5 to T7: ours T5, T6, T7, theirs
/// T5, T7) keeps the incoming copy at the name and the stopped side's other task, its twice-ticked pieces cut, renumbered after.
#[test]
fn a_same_name_part_holding_another_task_keeps_it_renumbered() {
    let t = TempDir::new("archive-merge-same-mixed");
    let (root, unmerged) = stopped_worded(&t, &[&["T5", "T6", "T7"]], &[&["T5", "T7"]]);
    let part = format!("{D}/archive/tasks-done/002-T5-T7.md");
    assert!(unmerged.contains(&part), "{unmerged:?}");
    resolve(&root, &unmerged).unwrap();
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
    let all = crate::speckit::tasks::done_text(&dir).unwrap();
    for id in ["T5", "T6", "T7"] {
        let n = all.matches(&format!("- [x] {id} ")).count();
        assert_eq!(n, 1, "{id}");
    }
}

/// 465 T06: a same-name part both sides added whose incoming side's index newly names none of its tasks (its `tasks` entry gone):
/// nothing folds, so the stopped side's copy is split out whole, renumbered after the incoming copy, which keeps the name.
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
    resolve(&root, &unmerged).unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    let kept = std::fs::read_to_string(d.join("archive/tasks-done/002-T5-T5.md")).unwrap();
    assert!(kept.contains("- [x] T5 ticked on main\n"));
    let moved = std::fs::read_to_string(d.join("archive/tasks-done/003-T5-T5.md")).unwrap();
    assert!(moved.starts_with("# 461-x - tasks-done.md, part 3 ("));
    assert!(moved.ends_with("- [x] T5 ticked\n"));
}

/// 477 T381: a part the base held and one side renamed away (an earlier merge's renumbering) leaves the merged index; the side that
/// still holds it unchanged does not bring it back. WHY: merge 1c5a609aa4 kept `plan-done/097-T343-T343.md`, which staging had
/// renamed to 099 (then 102), in 477's index from the clone's side, a part with no file.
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

/// 477 T381: a part one side dropped with its task (an eject's untick, 477 T380) takes the task's entry with it, whichever side
/// dropped it; an entry naming no part to begin with stands.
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

/// 477 T428: the incoming side archived T163 into a part the base held, adding no part (so nothing collides), and the stopped side
/// ticked T163 and T170 into a new part of its own. That part is judged by the incoming side's index, not the merged one, which
/// names the stopped side's unrenamed part too: T163's piece is cut from it in place, its name kept, and T163 stands once.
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
    let done = resolve(&root, &unmerged).unwrap();
    assert_eq!(git(&root, &["diff", "--name-only", "--diff-filter=U"]), "");
    assert!(done[0]
        .1
        .contains("002-T163-T170.md (T163, ticked on both sides)"));
    git(&root, &["commit", "-q", "--no-edit"]);
    let part = std::fs::read_to_string(d.join("archive/tasks-done/002-T163-T170.md")).unwrap();
    assert!(part.ends_with("\n\n- [x] T170 ticked\n"), "{part}");
    let all = crate::speckit::tasks::done_text(&d).unwrap();
    assert_eq!(all.matches("- [x] T163").count(), 1, "{all}");
    assert_eq!(all.matches("- [x] T170").count(), 1, "{all}");
}

/// A part's text of tasks-done.md: its header line, then a box for each of `ids`.
fn boxed(n: usize, ids: &[&str]) -> String {
    let (first, last) = (ids[0], ids[ids.len() - 1]);
    let mut out = format!("# 461-x - tasks-done.md, part {n} ({first} to {last})\n\n");
    for id in ids {
        let _ = writeln!(out, "- [x] {id} ticked");
    }
    out
}

/// Each `(path under the archive, text)` of `files` written and committed on the branch checked out.
fn put(root: &Path, files: &[(&str, String)]) {
    for (p, text) in files {
        let path = root.join(D).join("archive").join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "archive"]);
}

/// A repository whose `ours` and `main` each archived T163 (`ours` into a new part 002 with T170, `main` into the base's part 001),
/// their indexes laid so git merges them clean - `main`'s entry at the map's start, `ours`' at its end, lines apart - and their
/// notes apart; `ours` checked out and `how` (a merge or a pick of `main`) stopped on the note alone.
fn stopped_clean(t: &TempDir, how: &[&str]) -> std::path::PathBuf {
    let root = t.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let one = "tasks-done/001-T1-T3.md";
    let index = |first: &str, last: &str, parts: &str| {
        format!(
            "{{\"tasks\": {{\"tasks-done.md\": {{{first}\n\"T1\": [\"{one}\"],\n\"T2\": [\"{one}\"],\n\"T3\": [\"{one}\"]{last}\n}}}},\n\"pad\": 0,\n\"parts\": {{\"tasks-done.md\": [\"{one}\"{parts}]}}}}\n"
        )
    };
    put(
        &root,
        &[
            ("index.json", index("", "", "")),
            ("INDEX.md", "the note\n".to_owned()),
            (one, boxed(1, &["T1", "T2", "T3"])),
        ],
    );
    git(&root, &["checkout", "-q", "-b", "ours"]);
    let two = "tasks-done/002-T163-T170.md";
    let added = format!(",\n\"T163\": [\"{two}\"],\n\"T170\": [\"{two}\"]");
    put(
        &root,
        &[
            ("index.json", index("", &added, &format!(", \"{two}\""))),
            ("INDEX.md", "the note, ours\n".to_owned()),
            (two, boxed(2, &["T163", "T170"])),
        ],
    );
    git(&root, &["checkout", "-q", "main"]);
    let first = boxed(1, &["T1", "T2", "T3"]) + "- [x] T163 ticked on main\n";
    put(
        &root,
        &[
            (
                "index.json",
                index(&format!("\n\"T163\": [\"{one}\"],"), "", ""),
            ),
            ("INDEX.md", "the note, main's\n".to_owned()),
            (one, first),
        ],
    );
    git(&root, &["checkout", "-q", "ours"]);
    assert!(!sh(&root, how).0);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(unmerged, format!("{D}/{NOTE}"));
    root
}

/// `root`'s stopped merge or pick (of `picked`, where it is a no-commit one) resolved: T163's piece cut from `ours`' part, so T163
/// and T170 each stand once.
fn folded_once(root: &Path, picked: Option<&str>) {
    let done = resolve_picked(root, &[format!("{D}/{NOTE}")], picked).unwrap();
    assert_eq!(git(root, &["diff", "--name-only", "--diff-filter=U"]), "");
    let (said, want) = (&done[0].1, "002-T163-T170.md (T163, ticked on both sides)");
    assert!(said.contains(want), "{said}");
    let all = crate::speckit::tasks::done_text(&root.join(D)).unwrap();
    assert_eq!(all.matches("- [x] T163").count(), 1, "{all}");
    assert_eq!(all.matches("- [x] T170").count(), 1, "{all}");
}

/// RED FIRST (477 T462): git merges the index clean and the note alone conflicts. The three sides are read from the merge's
/// commits (its base, `HEAD`, `MERGE_HEAD`), so T163's piece is cut from the stopped side's part; the old code took the merged
/// index as all three sides, folded nothing, and left T163 in both parts.
#[test]
fn a_task_archived_on_both_sides_is_folded_where_the_index_merged_clean() {
    let t = TempDir::new("archive-merge-clean-index");
    let root = stopped_clean(&t, &["merge", "-q", "--no-edit", "main"]);
    folded_once(&root, None);
    git(&root, &["commit", "-q", "--no-edit"]);
}

/// 477 T462: a pick stopped the same way reads its sides from `CHERRY_PICK_HEAD`'s parent, `HEAD` and `CHERRY_PICK_HEAD`.
#[test]
fn a_pick_whose_index_merged_clean_folds_too() {
    let t = TempDir::new("archive-merge-clean-pick");
    let root = stopped_clean(&t, &["cherry-pick", "main"]);
    folded_once(&root, None);
}

/// 477 T462: a no-commit pick (`git cherry-pick -n`, the carry's apply) writes no `CHERRY_PICK_HEAD` and picks against the index,
/// so its stopped side is the index before the pick - here `ours`' archive staged over the base, `HEAD` lacking it. That index is
/// got back by taking the picked commit's change out of the clean merge, and T163 folds as before.
#[test]
fn a_no_commit_pick_over_a_staged_archive_folds_too() {
    let t = TempDir::new("archive-merge-clean-pick-n");
    let root = stopped_clean(&t, &["merge", "-q", "--no-edit", "main"]);
    git(&root, &["merge", "--abort"]);
    git(&root, &["checkout", "-q", "-b", "stacked", "main~1"]);
    git(&root, &["checkout", "ours", "--", D]);
    assert!(!sh(&root, &["cherry-pick", "-n", "main"]).0);
    assert_eq!(super::heads(&root).unwrap(), None);
    let unmerged = git(&root, &["diff", "--name-only", "--diff-filter=U"]);
    assert_eq!(unmerged, format!("{D}/{NOTE}"));
    let main = git(&root, &["rev-parse", "main"]);
    folded_once(&root, Some(&main));
}

/// 477 T462: with no merge or pick stopped, or one with no base, the merged index stands as all three sides; a commit lacking the
/// index reads `{}`, one whose index is not JSON is named.
#[test]
fn no_stopped_merge_or_base_keeps_the_merged_index_and_a_commits_index_is_read_or_named() {
    let t = TempDir::new("archive-merge-clean-heads");
    let root = stopped_clean(&t, &["merge", "-q", "--no-edit", "main"]);
    git(&root, &["merge", "--abort"]);
    assert_eq!(super::heads(&root).unwrap(), None);
    let at = format!("{D}/{INDEX}");
    // the index named unmerged with no merge stopped: the index as it stands, nothing folded
    let done = resolve(&root, &[at.clone()]).unwrap();
    assert!(!done[0].1.contains("ticked on both sides"), "{done:?}");
    git(&root, &["checkout", "-q", "--orphan", "lone"]);
    git(&root, &["rm", "-rq", "--cached", "."]);
    std::fs::write(root.join("lone.txt"), "x\n").unwrap();
    git(&root, &["add", "lone.txt"]);
    git(&root, &["commit", "-qm", "lone"]);
    let lone = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(super::index_at(&root, &lone, &at).unwrap(), json!({}));
    std::fs::create_dir_all(root.join(D).join("archive")).unwrap();
    std::fs::write(root.join(&at), "{ not json\n").unwrap();
    git(&root, &["add", "-f", &at]);
    git(&root, &["commit", "-qm", "bad"]);
    let why = super::index_at(&root, "HEAD", &at).unwrap_err();
    let want = format!("{at} (HEAD's is not JSON: ");
    assert!(why.starts_with(&want), "{why}");
    // a picked commit whose change does not come back out of the index clean: the index as it stands
    git(&root, &["checkout", "-q", "-f", "ours"]);
    let pad = |n: u8| {
        let text = std::fs::read_to_string(root.join(&at)).unwrap();
        std::fs::write(
            root.join(&at),
            text.replace("\"pad\": 0", &format!("\"pad\": {n}")),
        )
        .unwrap();
    };
    pad(1);
    git(&root, &["commit", "-qam", "pad 1"]);
    let picked = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "HEAD~1"]);
    pad(2);
    git(&root, &["add", &at]);
    assert_eq!(super::clean_sides(&root, &at, Some(&picked)).unwrap(), None);
    assert_eq!(super::clean_sides(&root, &at, None).unwrap(), None);
    git(&root, &["reset", "-q", "--hard"]);
    // a root commit picked has no parent, and a merge of unrelated histories no base
    let git_dir = root.join(".git");
    std::fs::write(git_dir.join("CHERRY_PICK_HEAD"), format!("{lone}\n")).unwrap();
    assert_eq!(super::heads(&root).unwrap(), None);
    std::fs::remove_file(git_dir.join("CHERRY_PICK_HEAD")).unwrap();
    git(&root, &["checkout", "-q", "-f", "ours"]);
    std::fs::write(git_dir.join("MERGE_HEAD"), format!("{lone}\n")).unwrap();
    assert_eq!(super::heads(&root).unwrap(), None);
}
