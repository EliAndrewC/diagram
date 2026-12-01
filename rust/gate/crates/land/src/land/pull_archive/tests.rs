//! `land --merge-archive` (464 T133) on 464 T133's case stopped by git's own merge, as a pull of main stops: finished and committed;
//! a second conflict left; no merge stopped refused.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::unfinished::tests::repo;
use super::cli;

const FEATURE: &str = "specs/461-x";

/// Each task in `ticks` folded into its own part on the branch checked out, with `files` beside them, committed.
fn tick(root: &Path, ticks: &[&str], files: &[(&str, &str)]) {
    let d = root.join(FEATURE);
    for t in ticks {
        put(
            &d,
            "tasks-done.md",
            &format!("# 461-x - ticked\n\n- [x] {t} ticked\n"),
        );
        l7r_shared::speckit::archive::fold(&d, true).unwrap();
    }
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a tick"]);
}

/// Main's ticks of T240 and T193 and the branch `ours`'s tick of T92 (with `ours_files`), `ours` checked out and main's merge stopped.
fn stopped(
    tag: &str,
    ours_files: &[(&str, &str)],
) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = repo(tag);
    tick(&root, &["T1"], &[]);
    git(&root, &["checkout", "-q", "-b", "ours"]);
    tick(&root, &["T92"], ours_files);
    git(&root, &["checkout", "-q", "main"]);
    tick(
        &root,
        &["T240", "T193"],
        &[("rust/lib.rs", "fn main_side() {}\n")],
    );
    git(&root, &["checkout", "-q", "ours"]);
    let stopped = std::process::Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["merge", "-q", "--no-edit", "main"])
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    (dir, root)
}

#[test]
fn a_merge_stopped_on_the_archive_alone_is_finished_and_committed() {
    let (_dir, root) = stopped("merge-archive-done", &[]);
    let said = cli(&root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("specs/461-x/archive/index.json (the archive's merge")
            && said
                .stderr
                .contains("tasks-done/002-T92-T92.md -> tasks-done/004-T92-T92.md"),
        "{}",
        said.stderr
    );
    assert_eq!(
        git(&root, &["rev-list", "--count", "--merges", "HEAD"]),
        "1"
    );
    assert!(root
        .join(FEATURE)
        .join("archive/tasks-done/004-T92-T92.md")
        .exists());
    let again = cli(&root);
    assert_eq!(again.code, 1);
    assert!(
        again.stderr.contains("no merge stopped here"),
        "{}",
        again.stderr
    );
}

#[test]
fn a_merge_stopped_on_another_file_too_is_left_with_that_file_named() {
    let (_dir, root) = stopped(
        "merge-archive-left",
        &[("rust/lib.rs", "fn our_side() {}\n")],
    );
    let said = cli(&root);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr
            .contains("left to the merge's own resolution: rust/lib.rs"),
        "{}",
        said.stderr
    );
    assert_eq!(
        git(&root, &["diff", "--name-only", "--diff-filter=U"]),
        "rust/lib.rs"
    );
}

/// The merge's own commit refused (a pre-commit hook fails): not finished, the hook's words named; and `land --merge-archive`
/// reaches the same finish from the binary's door.
#[test]
fn a_merge_whose_commit_fails_is_refused_with_the_commit_named() {
    let (_dir, root) = stopped("merge-archive-hook", &[]);
    let hooks = root.join("refusing-hooks");
    put(
        &hooks,
        "pre-commit",
        "#!/bin/sh\necho no commit here >&2\nexit 1\n",
    );
    let mut perms = std::fs::metadata(hooks.join("pre-commit"))
        .unwrap()
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(hooks.join("pre-commit"), perms).unwrap();
    git(
        &root,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let said = super::super::cli(&["--merge-archive".to_owned()], &root);
    assert_eq!(said.code, 1);
    assert!(said
        .stderr
        .contains("the merge's commit failed: no commit here"));
}

/// 465 T13's case through the door the pulls, land-tooling's merge of main and the lane run: a feature with no archive yet, the
/// stopped side's tick of T09 and main's of T04 in both flat done files - the merge finished and committed, main's entries first.
#[test]
fn a_merge_stopped_on_the_unarchived_done_files_is_finished_and_committed() {
    let (_dir, root) = repo("merge-done-files");
    let d = "specs/465-x";
    let done = |ts: &[&str]| {
        let boxes = ts.iter().fold(String::new(), |mut s, t| {
            let _ = writeln!(s, "- [x] {t} ticked");
            s
        });
        format!("# 465-x - ticked\n\n{boxes}")
    };
    let plan = |ts: &[&str]| {
        let secs = ts.iter().fold(String::new(), |mut s, t| {
            let _ = write!(
                s,
                "<!-- plan-archive: archived 2026-12-01 -->\n### {t} (why)\n\n- {t}'s.\n\n"
            );
            s
        });
        format!("# 465-x - the plan's finished sections\n\n{secs}")
    };
    let both = |root: &Path, ts: &[&str]| {
        put(root, &format!("{d}/tasks-done.md"), &done(ts));
        put(root, &format!("{d}/plan-done.md"), &plan(ts));
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", "a tick"]);
    };
    both(&root, &["T01"]);
    git(&root, &["checkout", "-q", "-b", "ours"]);
    both(&root, &["T01", "T09"]);
    git(&root, &["checkout", "-q", "main"]);
    both(&root, &["T01", "T04"]);
    git(&root, &["checkout", "-q", "ours"]);
    let stopped = std::process::Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["merge", "-q", "--no-edit", "main"])
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    let said = cli(&root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("specs/465-x/tasks-done.md (the done files' merge"),
        "{}",
        said.stderr
    );
    assert_eq!(
        git(&root, &["rev-list", "--count", "--merges", "HEAD"]),
        "1"
    );
    let read = |rel: &str| std::fs::read_to_string(root.join(d).join(rel)).unwrap();
    assert_eq!(read("tasks-done.md"), done(&["T01", "T04", "T09"]));
    assert_eq!(read("plan-done.md"), plan(&["T01", "T04", "T09"]));
    assert!(!root.join(d).join("archive").exists());
}
