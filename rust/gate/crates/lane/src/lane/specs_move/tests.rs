// `make specs-move QUIET=1` and `PUT=1` where there is nothing to judge; their whole walk is the flow test's `specs_move.rs`.

use crate::asks::tests::repo;
use crate::lane::tests::ask;

#[test]
fn a_repository_with_no_staging_is_told_so_and_an_unknown_word_is_the_usage_s() {
    let dir = repo("lane-specs-move");
    let quiet = ask(&["specs-move", "quiet"], dir.path());
    assert_eq!(quiet.code, 1);
    assert!(
        quiet.stderr.contains("refs/heads/staging names no commit"),
        "{}",
        quiet.stderr
    );
    let put = ask(&["specs-move", "put"], dir.path());
    assert_eq!(put.code, 1);
    assert!(
        put.stderr.contains("refused, nothing moved"),
        "{}",
        put.stderr
    );
    assert_eq!(ask(&["specs-move", "no"], dir.path()).code, 2);
}
