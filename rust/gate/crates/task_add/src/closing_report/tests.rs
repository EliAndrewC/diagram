// The feature report a closing tick asks for is written only where the tasks are the feature's last open boxes and no report.md
// stands; a writer's refusal is said.

use l7r_gate_core::ci::fixtures::task_files;
use std::cell::Cell;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, held_repo, put};
use l7r_os::tempdir::TempDir;

use super::{finish, unclosed, written};

// A repository holding feature 9001's tasks.md with `tasks`, committed.
fn tree(tag: &str, tasks: &str) -> TempDir {
    let dir = held_repo(tag);
    task_files(&dir.join("specs/open/features/9001-x"), tasks);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "start"]);
    dir
}

fn ids(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

// A writer that writes a stub report and counts its calls.
fn stub(calls: &Cell<u32>) -> impl Fn(&Path, &str) -> Result<(), String> + '_ {
    move |tree: &Path, feature: &str| {
        calls.set(calls.get() + 1);
        assert_eq!(feature, "9001");
        std::fs::write(tree.join("specs/open/features/9001-x/report.md"), "# r\n").unwrap();
        Ok(())
    }
}

// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn a_report_is_written_only_for_the_feature_s_last_open_boxes_with_none_standing() {
    let dir = tree(
        "closing-report-written",
        "- [ ] T1 a\n- [ ] T2 b\n- [x] T0 done\n",
    );
    let calls = Cell::new(0);
    let w = stub(&calls);
    // one box of two: no close, nothing written
    assert_eq!(written(&dir, "9001", &ids(&["T1"]), &w), Ok(false));
    assert_eq!(written(&dir, "9001", &[], &w), Ok(false));
    assert_eq!(calls.get(), 0);
    // the last two: written
    assert_eq!(written(&dir, "9001", &ids(&["T1", "T2"]), &w), Ok(true));
    assert!(dir.join("specs/open/features/9001-x/report.md").is_file());
    // ...and once it stands, never again
    assert_eq!(written(&dir, "9001", &ids(&["T1", "T2"]), &w), Ok(false));
    assert_eq!(calls.get(), 1);
    // a writer's refusal is the caller's
    let refused = |_: &Path, _: &str| Err("no ledger".to_owned());
    std::fs::remove_file(dir.join("specs/open/features/9001-x/report.md")).unwrap();
    assert_eq!(
        written(&dir, "9001", &ids(&["T1", "T2"]), &refused),
        Err("no ledger".to_owned())
    );
}

const GM: &str = "- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";

// Catches the finished feature nobody closed (S1537): his box, with no row or with one, was counted as a task, and so no report was written.
// Asserts FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report.
#[test]
fn the_gms_box_is_no_task_and_the_last_task_writes_the_report_whatever_box_stands() {
    let dir = tree(
        "closing-report-gm",
        &format!("- [ ] T1 a\n{GM}- [ ] GM review\n"),
    );
    let calls = Cell::new(0);
    assert_eq!(
        written(&dir, "9001", &ids(&["T1"]), &stub(&calls)),
        Ok(true)
    );
    std::fs::remove_file(dir.join("specs/open/features/9001-x/report.md")).unwrap();
    put(
        &dir,
        "specs/open/features/9001-x/gm-review.jsonl",
        "{\"finding\": \"f\"}\n",
    );
    assert_eq!(
        written(&dir, "9001", &ids(&["T1"]), &stub(&calls)),
        Ok(true)
    );
}

// The feature 9001 in the folder of the open ones, its boxes `tasks`, committed.
fn shelved(tag: &str, tasks: &str) -> (TempDir, std::path::PathBuf) {
    let dir = held_repo(tag);
    let home = "specs/open/features/9001-x";
    put(
        &dir,
        &format!("{home}/spec.md"),
        "# X\n\n**Status**: Draft\n",
    );
    task_files(&dir.join(home), tasks);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "start"]);
    let at = dir.join(home);
    (dir, at)
}

fn report(at: &Path) -> impl Fn(&Path, &str) -> Result<(), String> + '_ {
    move |_: &Path, feature: &str| {
        assert_eq!(feature, "9001");
        std::fs::write(at.join("report.md"), "# r\n").map_err(|e| e.to_string())
    }
}

// A feature whose last open task was moved away closes by itself: its report written, his box ticked, its folder moved, all staged for the
// one filing.
// Asserts FEATURE_CLOSES_WITH_REPORT.last_task_moved_away.
#[test]
fn a_feature_whose_last_task_moved_away_closes() {
    let (dir, at) = shelved("closing-finish", &format!("- [x] T1 a\n{GM}"));
    let said = finish(&dir, &at, &report(&at)).unwrap();
    let want = "9001-x is closed, so moved to specs/closed/features/";
    assert!(said.contains(want), "{said}");
    let want = "9001-x closed: its last open task moved away";
    assert!(said.contains(want), "{said}");
    let closed = dir.join("specs/closed/features/9001-x");
    let tasks = std::fs::read_to_string(closed.join("tasks.md")).unwrap();
    assert!(!tasks.contains("- [ ]"), "{tasks}");
    assert!(closed.join("report.md").is_file() && !at.exists());
    assert_eq!(git(&dir, &["diff", "--name-only"]), "");
    assert_eq!(
        git(
            &dir,
            &["ls-files", "--others", "--exclude-standard", "specs"]
        ),
        ""
    );
}

// Catches a feature closed over what it owes, over a row the GM has not read, or with work left or none ever done: each stays open, and all
// but the one with work left are said.
// Asserts FEATURE_CLOSES_WITH_REPORT.last_task_moved_away.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
// Asserts GM_REVIEW_AFTER_LANDING.box_follows_rows.
#[test]
fn a_feature_that_cannot_close_stays_open_and_says_why() {
    let (dir, at) = shelved("closing-stays", &format!("- [x] T1 a\n- [ ] T2 b\n{GM}"));
    let tasks = |text: &str| task_files(&at, text);
    let no = |_: &Path, _: &str| Err("no ledger\n".to_owned());
    assert_eq!(finish(&dir, &at, &no), Ok(String::new()));
    assert_eq!(unclosed(&dir, &at), Ok(Vec::new()));
    tasks(GM);
    let said = finish(&dir, &at, &no).unwrap();
    let want = "no task left and none done, so it stays open";
    assert!(said.contains(want), "{said}");
    tasks(&format!("- [x] T1 a\n{GM}"));
    let said = finish(&dir, &at, &no).unwrap();
    let want = "STAYS OPEN, owing: its report, which could not be written: no ledger - pay it";
    assert!(said.contains(want), "{said}");
    assert!(unclosed(&dir, &at).unwrap()[0].contains("has no report.md"));
    // a measurement another spec carried here
    let carries = "# Y\n\n`Carried: SC-001 -> 9001 speed`\n";
    put(&dir, "specs/open/features/9002-y/spec.md", carries);
    let said = finish(&dir, &at, &report(&at)).unwrap();
    let want = "STAYS OPEN, owing: 9002-y's SC-001 is carried here";
    assert!(said.contains(want), "{said}");
    // a row he has not read
    put(&at, "gm-review.jsonl", "{\"finding\": \"f\"}\n");
    let said = finish(&dir, &at, &report(&at)).unwrap();
    let want = "it closes when the GM has reviewed its rows";
    assert!(said.contains(want), "{said}");
    assert_eq!(unclosed(&dir, &at), Ok(Vec::new()));
    assert!(at.join("tasks.md").is_file());
    assert!(std::fs::read_to_string(at.join("tasks.md"))
        .unwrap()
        .contains(GM));
}
