use super::{handed_in, merge_base, of, word, DEVELOP, MAIN};
use karo_text::names::STAGING;

// Asserts WORK_COMPARED_WITH_DEVELOP.base_from_helper and WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging.
// Would catch work compared with main while `develop` stands, and a repository with no `develop` left with nothing to compare with.
#[test]
fn work_is_compared_with_develop_and_with_main_only_where_there_is_no_develop() {
    let clone = crate::testkit::clone_at("work-base");
    let at: &std::path::Path = &clone;
    let git = |args: &[&str]| super::line(at, args);
    let commit = || {
        let more = ["commit", "-q", "--allow-empty", "-m", "more"];
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(&[&who[..], &more[..]].concat());
        git(&["rev-parse", "HEAD"])
    };
    let main = commit();
    git(&["update-ref", "refs/remotes/origin/main", &main]);
    assert_eq!((of(at), handed_in(at)), (MAIN, MAIN));
    let develop = commit();
    assert_eq!(merge_base(at), main);
    git(&["update-ref", DEVELOP, &develop]);
    commit();
    assert_eq!((of(at), handed_in(at)), (DEVELOP, DEVELOP));
    assert_eq!(merge_base(at), develop);
    git(&["update-ref", STAGING, "HEAD"]);
    assert_eq!((of(at), handed_in(at)), (DEVELOP, STAGING));
    assert_eq!((word(DEVELOP), word(MAIN)), ("develop", "origin/main"));
}
