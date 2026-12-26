// A late note under the ticked task is taken out of its block and kept open as a box of its own, a letter of the task's number that no text
// of the feature names; a plain note stays; a note no letter is left for stays, and that is said.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;
use l7r_gate_core::ci::fixtures::tasks_as_lines;
use l7r_gate_plan::plan::folded::{FOLDED, LATE};

use std::path::Path;

// [`super::split`] of a task that is a line, which writes no file: the text and what is said.
fn split(root: &Path, d: &Path, text: &str, task: &str) -> (String, Vec<String>) {
    let done = super::split(root, d, text, task).unwrap();
    assert_eq!(done.files, []);
    (done.text, done.said)
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_is_kept_open_as_a_lettered_box_and_a_plain_one_rides() {
    let dir = l7r_os::tempdir::TempDir::new("task-late-split");
    let d = dir.join("specs/open/features/9001-x");
    put(&d, "plan-done.md", "## T02a an old task\n");
    let text = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n{FOLDED}a slip{LATE}T02's hand-in waited]\n- [ ] GM review (make gm-reviewed F=9001)\n");
    let (out, said) = split(&dir, &d, &text, "T02");
    let want = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a lint\n\
        - [ ] T02b a quote (folded into T02 late, b4 held T02: kept open at its tick, 477 T37)\n      research: rendering\n\
        - [ ] T02c a slip (folded into T02 late, T02's hand-in waited: kept open at its tick, 477 T37)\n      research: rendering\n\
        - [ ] GM review (make gm-reviewed F=9001)\n");
    assert_eq!(out, want);
    assert_eq!(said.len(), 2);
    let first = &said[0];
    let kept = first.starts_with("tick: kept open T02b - a note folded into T02");
    assert!(kept, "{first}");
    // nothing late: the text as it was
    assert_eq!(
        split(&dir, &d, "- [ ] T02 two\n", "T02"),
        ("- [ ] T02 two\n".to_owned(), Vec::new())
    );
    // a lettered task's split takes its number's next letter
    let (out, _) = split(
        &dir,
        &d,
        &format!("- [ ] T02a two\n{FOLDED}x{LATE}y]\n"),
        "T02a",
    );
    assert!(out.contains("- [ ] T02b x"), "{out}");
}

// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_no_letter_is_left_for_stays_under_its_task_and_is_said() {
    let dir = l7r_os::tempdir::TempDir::new("task-late-full");
    let d = dir.join("specs/open/features/9001-x");
    let every: String = ('a'..='z').flat_map(|l| ['T', '0', '5', l, ' ']).collect();
    put(&d, "plan.md", &every);
    let text = format!("- [ ] T05 five\n{FOLDED}x{LATE}b2 held T05]\n");
    let (out, said) = split(&dir, &d, &text, "T05");
    assert_eq!(out, text);
    assert!(said[0].contains("no letter of T05 is free"), "{}", said[0]);
}

// The task's last hand-in is read from the pool's log, another feature's or task's line passed over. A commit git cannot show, or one
// holding no open box of the task, leaves the text as it is; one holding the box marks the note it lacks late.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_note_is_marked_late_only_against_a_hand_in_s_commit_that_holds_the_box() {
    use l7r_gate_core::ci::fixtures::git;
    let dir = l7r_os::tempdir::TempDir::new("task-late-handed");
    let root = dir.join("repo");
    let d = root.join("specs/open/features/9001-x");
    std::fs::create_dir_all(&root).unwrap();
    crate::tests::held_at(&root);
    let commit = |tasks: &str| {
        tasks_as_lines(&d, tasks);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "x"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let line = |detail: &str, sha: &str| {
        format!("{{\"event\": \"done\", \"detail\": \"{detail}\", \"commit\": \"{sha}\"}}\n")
    };
    let pool = root.join(".git").join(l7r_text::names::POOL_LOG);
    let text = format!("- [ ] T02 two\n{FOLDED}new\n");
    let ticked = commit("- [x] T02 two\n");
    let open = commit("- [ ] T02 two\n");
    let unchanged = (text.clone(), Vec::new());
    for last in [line("9001 T02", &ticked), line("9001 T02", "0bad")] {
        std::fs::write(&pool, line("9001 T02", &open) + &last).unwrap();
        assert_eq!(split(&root, &d, &text, "T02"), unchanged);
    }
    let others =
        line("9001 T02", &open) + &line("9002 T02", "0bad") + &line("9001 T01,T03", "0bad");
    std::fs::write(&pool, others).unwrap();
    let (out, said) = split(&root, &d, &text, "T02");
    let short: String = open.chars().take(10).collect();
    let kept = format!("- [ ] T02a new (folded into T02 late, filed after T02's hand-in {short}:");
    assert!(out.contains(&kept), "{out}");
    assert_eq!(said.len(), 1);
}

// A task that is a file of its own: its late notes become files beside it, its plain note stays in it, and each new task's line is in the
// text, so that the tick counts it open. Nothing is on the disk before `write`, since the tick may still be refused.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_of_a_task_that_is_a_file_becomes_a_file_beside_it() {
    let dir = l7r_os::tempdir::TempDir::new("task-late-file");
    crate::tests::held_at(&dir);
    let d = dir.join("specs/open/features/9001-x");
    let host = |notes: &str| {
        format!(
            "---\nid: F9001.T02\ntitle: two\ntype: Lane\n---\n\n{FOLDED}a lint\n{notes}\nWhy.\n"
        )
    };
    task_files(&d, "- [ ] T01 one\n");
    put(
        &d,
        "tasks/F9001.T02.md",
        &host(&format!("{FOLDED}a slip{LATE}b4 held T02]\n")),
    );
    let text = crate::open_tasks::whole(&d).unwrap();
    let done = super::split(&dir, &d, &text, "T02").unwrap();
    let title = "a slip (folded into T02 late, b4 held T02: kept open at its tick, 477 T37)";
    let end = format!("- [ ] T02 [touches: none] two\n{FOLDED}a lint\n- [ ] T02a {title}\n");
    assert!(done.text.ends_with(&end), "{}", done.text);
    assert!(done.said[0].starts_with("tick: kept open T02a"));
    let new = d.join("tasks/F9001.T02a.md");
    assert!(!new.exists());
    done.write(&d).unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    assert_eq!(read(&d.join("tasks/F9001.T02.md")), host(""));
    let own =
        format!("---\nid: F9001.T02a\ntitle: {title}\ntype: Lane\nresearch: rendering\n---\n\n");
    assert_eq!(read(&new), own);
    let staged = l7r_gate_core::ci::fixtures::git(&dir, &["ls-files"]);
    assert!(staged.contains("tasks/F9001.T02a.md"), "{staged}");

    // a standalone task's is named by its id alone, and a host whose header cannot be read stops the tick
    let home = dir.join("specs/open/standalone-tasks");
    put(
        &home,
        "S2.md",
        &format!("---\nid: S2\ntitle: two\ntype: Hook\n---\n\n{FOLDED}x{LATE}y]\n"),
    );
    let text = crate::open_tasks::whole(&home).unwrap();
    let done = super::split(&dir, &home, &text, "S2").unwrap();
    assert_eq!(done.files[1].0, home.join("S2a.md"));
    assert!(done.files[1].1.starts_with("---\nid: S2a\n"));
    // its host's type is its own
    assert!(done.files[1].1.contains("\ntype: Hook\n"));
    put(&home, "S2.md", "no header\n");
    assert!(super::split(&dir, &home, &text, "S2").is_err());
}
