//! 468 T148: the feature report a closing tick asks, written (and, for `make land`, committed) only where the tasks are the feature's
//! last open boxes and no report.md stands; a writer's refusal said.

use std::cell::Cell;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, repo};
use l7r_shared::tempdir::TempDir;

use super::{committed, written};

/// A repository holding feature 9001's tasks.md with `tasks`, committed.
fn tree(tag: &str, tasks: &str) -> TempDir {
    let dir = repo(tag);
    put(&dir, "specs/9001-x/tasks.md", tasks);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "start"]);
    dir
}

fn ids(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

/// A writer that writes a stub report and counts its calls.
fn stub(calls: &Cell<u32>) -> impl Fn(&Path, &str) -> Result<(), String> + '_ {
    move |tree: &Path, feature: &str| {
        calls.set(calls.get() + 1);
        assert_eq!(feature, "9001");
        std::fs::write(tree.join("specs/9001-x/report.md"), "# r\n").unwrap();
        Ok(())
    }
}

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
    assert!(dir.join("specs/9001-x/report.md").is_file());
    // ...and once it stands, never again
    assert_eq!(written(&dir, "9001", &ids(&["T1", "T2"]), &w), Ok(false));
    assert_eq!(calls.get(), 1);
    // a writer's refusal is the caller's
    let refused = |_: &Path, _: &str| Err("no ledger".to_owned());
    std::fs::remove_file(dir.join("specs/9001-x/report.md")).unwrap();
    assert_eq!(
        written(&dir, "9001", &ids(&["T1", "T2"]), &refused),
        Err("no ledger".to_owned())
    );
}

#[test]
fn the_landing_commits_the_report_on_its_own_and_says_so() {
    let dir = tree("closing-report-committed", "- [ ] T1 a\n");
    let d = dir.join("specs/9001-x");
    let calls = Cell::new(0);
    let w = stub(&calls);
    let said = committed(&dir, &d, &ids(&["T1"]), &w);
    assert_eq!(
        said,
        "land: 9001-x's feature report written and committed - T1 close the feature"
    );
    assert_eq!(
        git(&dir, &["log", "-1", "--format=%s"]),
        "9001-x: its feature report, so T1' tick can close the feature (written by the landing, 468 T148)"
    );
    assert_eq!(git(&dir, &["status", "--porcelain"]), "");
    // none owed now: nothing said
    assert_eq!(committed(&dir, &d, &ids(&["T1"]), &w), "");
}

#[test]
fn a_report_not_written_or_not_committed_is_said_and_leaves_the_tree_clean() {
    let dir = tree("closing-report-refused", "- [ ] T1 a\n");
    let d = dir.join("specs/9001-x");
    let refused = |_: &Path, _: &str| Err("no ledger\n".to_owned());
    let said = committed(&dir, &d, &ids(&["T1"]), &refused);
    let want = "9001-x's feature report could not be written (no ledger)";
    assert!(said.contains(want), "{said}");
    // a writer that says it wrote but wrote nothing: the commit refuses, nothing left behind
    let empty = |_: &Path, _: &str| Ok(());
    let said = committed(&dir, &d, &ids(&["T1"]), &empty);
    assert!(said.contains("could not be committed"), "{said}");
    assert_eq!(git(&dir, &["status", "--porcelain"]), "");
}

#[test]
fn a_git_that_cannot_start_is_said_and_the_report_removed() {
    let dir = tree("closing-report-unstartable", "- [ ] T1 a\n");
    let d = dir.join("specs/9001-x");
    let calls = Cell::new(0);
    let w = stub(&calls);
    let said =
        super::super::unfinished::unstartable("add", || committed(&dir, &d, &ids(&["T1"]), &w));
    assert!(said.contains("could not be committed (git: "), "{said}");
    assert!(!d.join("report.md").exists());
    assert_eq!(git(&dir, &["status", "--porcelain"]), "");
}
