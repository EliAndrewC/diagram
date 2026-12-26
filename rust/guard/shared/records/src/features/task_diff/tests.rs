// A log's task files read as the lines of a list: added, moved to `closed/`, edited, and beside what is no task's file.

use super::{as_lines, landed_in, list_of};

const TEXT: &str = "+---\n+id: F498.T06\n+title: the parser\n+---\n+\n+Why.\n";

fn diff(path: &str, mode: &str, body: &str) -> String {
    format!("diff --git a/{path} b/{path}\n{mode}index 000..111\n--- a/x\n+++ b/x\n@@ -0,0 +1,6 @@\n{body}")
}

// Catches a file's filing or tick that no reader of lines sees, a diff's lines that stand beside it lost or changed, and an edit read as
// either.
#[test]
fn a_task_file_added_or_removed_is_its_line_added_or_removed() {
    for home in ["specs/498-x", "specs/open/features/498-x"] {
        let open = format!("{home}/tasks/F498.T06.md");
        let done = format!("{home}/tasks/closed/F498.T06.md");
        let gone = TEXT.replace('+', "-");
        let filed = diff(&open, "new file mode 100644\n", TEXT);
        let ticked = diff(&open, "deleted file mode 100644\n", &gone)
            + &diff(&done, "new file mode 100644\n", TEXT);
        let edited = diff(
            &open,
            "",
            "-title: a\n+title: b\n\\ No newline at end of file\n",
        );
        // an empty file has no hunk, and its fault is said
        let empty = format!("diff --git a/{open} b/{open}\nnew file mode 100644\nindex 000..e69\n");
        let list = diff(&format!("{home}/tasks.md"), "", "+- [ ] T07 a line\n");
        let other = diff(&format!("{home}/tasks/a.md"), "", "+text\n");
        let log = format!(
            "@@commit 3\n\n{filed}{edited}{list}@@commit 2\n\n{empty}@@commit 1\n\n{other}{ticked}"
        );
        let as_list = format!("diff --git a/{home}/tasks.md b/{home}/tasks.md\n");
        let as_done = format!("diff --git a/{home}/tasks-done.md b/{home}/tasks-done.md\n");
        let want = format!(
            "@@commit 3\n\n{as_list}+- [ ] T06 [touches: none] the parser\n{list}@@commit 2\n\n{as_list}+- [ ] T06 [malformed] {open} is no task's file: its first line is not `---`\n@@commit 1\n\n{other}{as_list}-- [ ] T06 [touches: none] the parser\n{as_done}+- [x] T06 [touches: none] the parser\n"
        );
        assert_eq!(as_lines(&log), want);
    }
}

// Catches a standalone task's filing or tick that no reader of lines sees, or one read as another feature's.
#[test]
fn a_standalone_task_s_file_is_a_line_of_its_home_s_list() {
    let text = TEXT.replace("F498.T06", "S2");
    let [open, done] = ["open", "closed"].map(|f| format!("specs/{f}/standalone-tasks/S2.md"));
    let filed = diff(&open, "new file mode 100644\n", &text);
    let ticked = diff(&open, "deleted file mode 100644\n", &text.replace('+', "-"))
        + &diff(&done, "new file mode 100644\n", &text);
    let list = |name: &str| {
        let list = format!("specs/open/standalone-tasks/{name}");
        assert_eq!(
            list_of(&list),
            Some(("standalone-tasks".to_owned(), name.to_owned()))
        );
        format!("diff --git a/{list} b/{list}\n")
    };
    let (as_open, as_done) = (list("tasks.md"), list("tasks-done.md"));
    let line = "S2 [touches: none] the parser\n";
    assert_eq!(as_lines(&filed), format!("{as_open}+- [ ] {line}"));
    assert_eq!(
        as_lines(&ticked),
        format!("{as_open}-- [ ] {line}{as_done}+- [x] {line}")
    );
    assert_eq!(as_lines(&diff(&open, "", &text)), "");
}

// Catches a list of a feature's read as no feature's, or a path that is no feature's file read as one.
#[test]
fn a_list_belongs_to_the_feature_its_path_names() {
    let of = |name: &str, file: &str| Some((name.to_owned(), file.to_owned()));
    assert_eq!(list_of("specs/498-x/tasks.md"), of("498-x", "tasks.md"));
    let moved = "specs/open/features/498-x/plan.md";
    assert_eq!(list_of(moved), of("498-x", "plan.md"));
    for none in [
        "specs/498-x/",
        "specs/open/standalone-tasks/S2.md",
        "specs/open/standalone-tasks/plan-review.json",
        "docs/tasks.md",
    ] {
        assert_eq!(list_of(none), None, "{none}");
    }
}

// Catches the standalone tasks' home asked for a list it has not, or for its open files, whose every filing would read as a landing.
#[test]
fn a_landing_writes_a_feature_s_lists_and_the_finished_standalone_files() {
    assert_eq!(
        landed_in("specs/open/features/498-x"),
        [
            "specs/open/features/498-x/tasks.md",
            "specs/open/features/498-x/tasks/"
        ]
    );
    assert_eq!(
        landed_in("specs/open/standalone-tasks"),
        [":(glob)specs/closed/standalone-tasks/S*.md"]
    );
}
