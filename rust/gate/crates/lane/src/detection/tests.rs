// `make lane`'s line of the open detection tasks: a box `staging` shows ticked left out, one it does not hold yet listed, each with its
// age; nothing with none.

use std::path::Path;

use l7r_lane::pool_hold::detection::detected;
use l7r_os::tempdir::TempDir;

use super::{age, status_line};

fn git(dir: &Path, args: &[&str]) {
    let done = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(done.status.success());
}

#[test]
fn the_open_detection_tasks_are_listed_with_their_age() {
    let t = TempDir::new("lane-detection");
    let repo = t.path().join("c");
    std::fs::create_dir_all(repo.join("specs/open/features/477-x")).unwrap();
    git(&repo, &["init", "-q", "-b", "staging"]);
    let common = repo.join(".git");
    let now = l7r_os::iso::parse("2026-12-16T18:52:00Z").unwrap();
    assert_eq!(status_line(&common, &repo, now), "");
    let spec = "specs/open/features/477-x";
    let open = "T606 [detection] the lane-wait misses a stall";
    l7r_gate_core::ci::fixtures::tasks(&repo, spec, &[open]);
    l7r_gate_core::ci::fixtures::tasks_done(&repo, spec, &["T611 [detection] ticked"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "x"]);
    detected(&common, "477 T606", "2026-12-16T15:40:00Z", None).unwrap();
    detected(&common, "477 T611", "2026-12-16T15:00:00Z", None).unwrap();
    detected(&common, "477 T625", "2026-12-16T18:30:30Z", None).unwrap();
    detected(&common, "bare", "t", None).unwrap();
    assert_eq!(
        status_line(&common, &repo, now),
        "detection: 2 open, each first after an owed repair (make task-add DETECTION=1, 477 T626): 477 T606 (3 h 12 min), 477 T625 (21 min)\n"
    );
    assert_eq!(age("not a time", now), "age unread");
}
