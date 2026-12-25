// The feature report a closing tick asks for is written only where the tasks are the feature's last open boxes and no report.md
// stands; a writer's refusal is said.

use std::cell::Cell;
use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, held_repo, put};

use super::written;

// A repository holding feature 9001's tasks.md with `tasks`, committed.
fn tree(tag: &str, tasks: &str) -> TempDir {
    let dir = held_repo(tag);
    put(&dir, "specs/9001-x/tasks.md", tasks);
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
        std::fs::write(tree.join("specs/9001-x/report.md"), "# r\n").unwrap();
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
