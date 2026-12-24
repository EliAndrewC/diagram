// The store's one test kept on the real `git` (491 plan D4): what a clone of an empty remote is, and what a push from it answers, are
// git's own.

use crate::store::Archive;
use crate::testkit::git;

#[test]
fn an_empty_remote_is_cloned_onto_main_and_its_push_is_no_failure() {
    let w = l7r_base::tempdir::TempDir::new("archive-store-empty");
    let empty = w.path().join("empty.git");
    git(w.path(), &["init", "-q", "--bare", empty.to_str().unwrap()]);
    let mut fresh = Archive::new(
        &w.path().join("fresh"),
        Some(vec![("GIT_TERMINAL_PROMPT".into(), "0".into())]),
    );
    fresh.remote = empty.to_string_lossy().into_owned();
    fresh.ensure().unwrap();
    assert_eq!(
        git(&fresh.dir, &["symbolic-ref", "--short", "HEAD"]).trim(),
        "main"
    );
    assert_eq!(fresh.push().unwrap(), "");
}
