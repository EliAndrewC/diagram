//! 477 T37, RED FIRST: a late note under the ticked task is taken out of its block and kept open as a box of its own, a letter of the
//! task's number no text of the feature names; a plain note stays; a note no letter is left for stays, said.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_plan::plan::folded::{FOLDED, LATE};

use super::split;

#[test]
fn a_late_note_is_kept_open_as_a_lettered_box_and_a_plain_one_rides() {
    let dir = l7r_shared::tempdir::TempDir::new("task-late-split");
    let d = dir.join("specs/9001-x");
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

#[test]
fn a_late_note_no_letter_is_left_for_stays_under_its_task_and_is_said() {
    let dir = l7r_shared::tempdir::TempDir::new("task-late-full");
    let d = dir.join("specs/9001-x");
    let every: String = ('a'..='z').flat_map(|l| ['T', '0', '5', l, ' ']).collect();
    put(&d, "plan.md", &every);
    let text = format!("- [ ] T05 five\n{FOLDED}x{LATE}b2 held T05]\n");
    let (out, said) = split(&dir, &d, &text, "T05");
    assert_eq!(out, text);
    assert!(said[0].contains("no letter of T05 is free"), "{}", said[0]);
}

/// 477 T42: the task's last hand-in read from the pool's log - another feature's or task's line passed over; a commit git cannot
/// show, or one holding no open box of the task, leaves the text as it is; one holding the box marks the note it lacks late.
#[test]
fn a_note_is_marked_late_only_against_a_hand_in_s_commit_that_holds_the_box() {
    use l7r_gate_core::ci::fixtures::git;
    let dir = l7r_shared::tempdir::TempDir::new("task-late-handed");
    let root = dir.join("repo");
    let d = root.join("specs/9001-x");
    git(&dir, &["init", "-q", &root.to_string_lossy()]);
    let commit = |tasks: &str| {
        put(&d, "tasks.md", tasks);
        git(&root, &["add", "-A"]);
        git(
            &root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                "x",
            ],
        );
        git(&root, &["rev-parse", "HEAD"])
    };
    let line = |detail: &str, sha: &str| {
        format!("{{\"event\": \"done\", \"detail\": \"{detail}\", \"commit\": \"{sha}\"}}\n")
    };
    let pool = root.join(".git").join(l7r_shared::builder_queue::LOG);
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
