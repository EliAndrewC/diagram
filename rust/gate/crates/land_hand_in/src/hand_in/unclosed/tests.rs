// A feature the last hand-in could not close is said on the lane's owed line.

use l7r_gate_core::ci::fixtures::{git, held_repo, put};
use l7r_os::tempdir::TempDir;
use l7r_text::names::{lane_dir, LANE_LOG};

use super::*;

fn pair(f: &str, t: &str) -> (String, String) {
    (f.to_owned(), t.to_owned())
}

// Catches a finished feature left open with nobody told: one that owes is found once however many of its tasks were ticked; one with a task
// open, one whose row waits on the GM and one that owes nothing are not.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
#[test]
fn a_feature_left_with_no_task_and_not_closed_is_found() {
    let dir = held_repo("unclosed-found");
    let gm = "- [ ] GM review (make gm-reviewed F=1)\n";
    put(&dir, "specs/open/features/9001-x/tasks.md", gm);
    put(&dir, "specs/open/features/9002-y/tasks.md", gm);
    put(&dir, "specs/open/features/9003-z/tasks.md", gm);
    put(
        &dir,
        "specs/open/features/9003-z/gm-review.jsonl",
        "{\"finding\": \"f\"}\n",
    );
    put(&dir, "specs/open/features/9004-w/tasks.md", gm);
    put(&dir, "specs/open/features/9004-w/report.md", "# r\n");
    for name in ["9001-x", "9003-z", "9004-w"] {
        l7r_gate_core::ci::fixtures::tasks_done(
            &dir,
            &format!("specs/open/features/{name}"),
            &["T1 a"],
        );
    }
    l7r_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/9002-y", &["T1 a"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "start"]);
    let done = ["9001", "9001", "9002", "9003", "9004", "9009"].map(|f| pair(f, "T1"));
    let left = found(&dir, &done);
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].0, "9001-x");
    assert!(left[0].1[0].contains("9001-x has no report.md"), "{left:?}");
    // a close check that cannot be read is said, not passed over
    put(&dir, "specs/open/features/9004-w/measurements.json", "5");
    let left = found(&dir, &[pair("9004", "T1")]);
    let want = "its close check could not be read: ";
    assert!(left[0].1[0].starts_with(want), "{left:?}");
}

// The owed line asks the session to act, names the feature and what it owes; where it cannot be written, the builder is told to say it.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
#[test]
fn what_is_left_open_is_one_owed_line_for_the_session() {
    let dir = TempDir::new("unclosed-line");
    let left = [(
        "476-x".to_owned(),
        vec!["a fix".to_owned(), "a key".to_owned()],
    )];
    assert_eq!(notice(Some(dir.path()), "abc", &[]), "");
    let said = notice(Some(dir.path()), "abc", &left);
    assert!(said.contains("476-x has no open task left and is not closed: a fix; a key; the lane's owed line tells the session now\n"), "{said}");
    let log = std::fs::read_to_string(lane_dir(dir.path()).join(LANE_LOG)).unwrap();
    let line: serde_json::Value = serde_json::from_str(log.trim()).unwrap();
    assert_eq!(line["event"], "owed");
    assert_eq!(line["unclosed"], "476-x");
    assert!(line.get("info").is_none(), "{line}");
    let words = line["line"].as_str().unwrap();
    let want = "lane: 476-x has no open task left and is not closed: a fix; a key - ";
    assert!(words.starts_with(want), "{words}");
    let said = notice(None, "abc", &left);
    let want =
        "could not be written (no git repository) - name it in your report's FOR THE SESSION";
    assert!(said.contains(want), "{said}");
}
