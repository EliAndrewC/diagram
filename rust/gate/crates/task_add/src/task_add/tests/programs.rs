// Quick's building programs check is set aside when a filing runs quick.

use super::{cli, quick_repo, words};
use crate::held::{does, listing, LISTED};

// `make task-add` runs quick's lines without building their tools first, so the building-programs line would run the tree's own
// `l7r-building-maps`, which may be older than the page it checks and so red through no fault of the filing. The line reads nothing a
// filing writes, so it is not run: a filing in such a tree is clean, and the stand-in for the stale binary never runs.
#[test]
fn a_stale_programs_check_is_not_run_over_a_filing() {
    let (_dir, root) = quick_repo("task-add-quick-programs");
    let stale = "sh stale.sh building-maps building-programs --check";
    listing(&format!("{stale}\n{LISTED}"));
    does(stale, |at, _| {
        std::fs::write(at.join("programs-ran"), "").unwrap();
        (
            1,
            "FileNotFoundError: docs/building-programs.md\n".to_owned(),
        )
    });
    let kept = cli(&words(&["9001"]), &root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(!kept.stderr.contains("already red"), "{}", kept.stderr);
    assert!(
        kept.stdout
            .contains("make quick's checks over it: clean (3 run)"),
        "{}",
        kept.stdout
    );
    assert!(!root.join("programs-ran").exists(), "the programs line ran");
}
