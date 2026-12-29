use std::path::Path;

use super::*;
use karo_os::tempdir::TempDir;

fn git(root: &Path, args: &[&str]) {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}");
}

// Catches a part of a split archive, the flat file after it or a file asked beside them left out of a revision's reading; a file the
// revision lacks read as an empty one; and another record's parts read with them.
// Asserts STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn a_revisions_record_is_read_with_its_parts_and_the_files_asked() {
    let t = TempDir::new("spec-dir-record");
    let root = t.path();
    let home = "specs/open/features/451-x";
    git(root, &["init", "-q"]);
    let put = |rel: &str, text: &str| {
        let at = root.join(home).join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    put(
        "archive/index.json",
        r#"{"parts": {"tasks-done.md": ["tasks-done/a.md", "tasks-done/b.md"], "plan-done.md": ["plan-done/a.md"]}}"#,
    );
    put("archive/tasks-done/a.md", "- [x] T1 a\n");
    put("archive/tasks-done/b.md", "- [x] T2 b\n");
    put("archive/plan-done/a.md", "### T1\n");
    put("tasks-done.md", "- [x] T3 c\n");
    put("plan.md", "a plan\n");
    git(root, &["add", "-A"]);
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&name[..], &["commit", "-qm", "a"]].concat());
    put("tasks-done.md", "changed since\n");
    for home in [home.to_owned(), format!("{home}/")] {
        let held = record_at(
            root,
            "HEAD",
            &home,
            &["plan.md", "spec.md"],
            "tasks-done.md",
        );
        let mut read: Vec<&str> = held.keys().map(String::as_str).collect();
        read.sort_unstable();
        let all = [
            "archive/index.json",
            "archive/tasks-done/a.md",
            "archive/tasks-done/b.md",
            "plan.md",
            "tasks-done.md",
        ];
        assert_eq!(read, all);
        let text = archive::text(&|rel| held.get(rel).cloned(), "tasks-done.md");
        let ids: Vec<&str> = text.lines().filter(|l| l.starts_with("- [x]")).collect();
        assert_eq!(ids, ["- [x] T1 a", "- [x] T2 b", "- [x] T3 c"]);
    }
}
