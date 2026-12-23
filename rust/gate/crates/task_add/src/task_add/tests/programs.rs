// Quick's building programs check is set aside when a filing runs quick.

use l7r_gate_core::ci::fixtures::put;

use super::{cli, quick_repo, words, QUICK_MAKEFILE};

// `make task-add` runs quick's lines without building their tools first, so the building-programs line would run the tree's own
// `l7r-mode-a`, which may be older than the page it checks and so red through no fault of the filing. The line reads nothing a
// filing writes, so it is not run: a filing in such a tree is clean, and the stand-in for the stale binary never runs.
#[test]
fn a_stale_programs_check_is_not_run_over_a_filing() {
    let (_dir, root) = quick_repo("task-add-quick-programs");
    put(
        &root,
        "Makefile",
        &QUICK_MAKEFILE.replacen(
            "quick:\n",
            "quick:\n\t@sh stale.sh mode-a building-programs --check\n",
            1,
        ),
    );
    put(&root, "stale.sh", "touch programs-ran\necho \"FileNotFoundError: [Errno 2] No such file or directory: '$PWD/docs/building-programs.md'\" >&2\nexit 1\n");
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
