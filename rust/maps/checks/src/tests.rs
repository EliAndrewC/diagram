// The command line reaches each check. Catches a name whose arm is lost, and an unknown one taken as passed.

use super::{dispatch, NAME};

// `git <args>` in a repository held in memory ([`karo_os::testkit::git`]); no process is started.
fn git(dir: &std::path::Path, args: &[&str]) {
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
}

pub(super) fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = super::scratch(tag);
    git(&dir, &["init", "-q", "-b", "main"]);
    dir
}

pub(super) use karo_gate_core::ci::fixtures::put;

pub(super) fn commit(dir: &std::path::Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

pub(super) fn based(dir: &std::path::Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

fn run(a: &[&str]) -> karo_gate_core::Reply {
    dispatch(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn each_name_reaches_its_check_and_no_other_is_answered() {
    let usage = run(&[]);
    assert_eq!(usage.code, 2);
    assert!(usage.stderr.starts_with(&format!("usage: {NAME}")));
    for other in [&["check"][..], &["check", "x"], &["partial-citations"]] {
        assert_eq!(run(other), usage, "{other:?}");
    }
    // no make stands above a test, or one does: the switches answer both, and never with this usage
    assert_ne!(run(&["switches", "nonsense"]), usage);
    let dir = karo_gate_core::checks::scratch("maps-checks");
    let tree = dir.display().to_string();
    let ask = || run(&["check", "partial-citations", &tree]);
    assert_eq!(ask().code, 0);
    std::fs::create_dir_all(dir.join("research")).unwrap();
    std::fs::write(dir.join("research/source-access.json"), "not json").unwrap();
    assert_eq!(ask().code, 1);
    let size = run(&["check", "question-size", "--base"]);
    assert!(size.code == 2 && size.stderr.starts_with("usage: "));
    assert_eq!(run(&["check", "entry-headings", "--selftest"]).code, 0);
    assert_eq!(run(&["check", "research-pointers", "--selftest"]).code, 0);
    assert!(run(&["check", "spec-rows"])
        .stderr
        .contains("spec-rows <copy>"));
    let red = run(&["check", "tree-scans", &tree]);
    assert!(red.code == 1 && red.stderr.starts_with("tree-scans: "));
    let words = ["--root".to_owned()];
    let bad = run(&["check", "claims-rekey", "--root"]);
    assert_eq!(bad, l7r_gate_claims::claims::cli(&words));
}
