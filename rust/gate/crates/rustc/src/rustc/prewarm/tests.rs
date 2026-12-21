// The pre-warm's own words: a job as a line names it, and what is left of its queue.

use std::collections::VecDeque;
use std::path::PathBuf;

use super::{left, Job};

#[test]
fn each_job_is_named_as_its_line_says_it() {
    assert_eq!(Job::Test.what(&[]), "its test build");
    // a fix-up's coverage build (468 T229), named on a hung build's line
    assert_eq!(Job::Cover.what(&[]), "its coverage build");
    let words = [
        "clippy",
        "--manifest-path",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]
    .map(str::to_owned);
    assert_eq!(
        Job::Lint(&[]).what(&words),
        "its lint pass --all-targets -- -D warnings"
    );
}

#[test]
fn what_is_left_names_the_coverage_builds_and_lint_passes_only_where_some_are_left() {
    let queue = |jobs: &[Job]| -> VecDeque<(PathBuf, Job)> {
        jobs.iter()
            .map(|j| (PathBuf::from("rust/a/Cargo.toml"), *j))
            .collect()
    };
    // test builds alone: no tail
    assert_eq!(
        left(&queue(&[Job::Test, Job::Test]), "not built", "not run"),
        "2 crate(s) not built"
    );
    assert_eq!(
        left(&queue(&[]), "left to it", "with them"),
        "0 crate(s) left to it"
    );
    assert_eq!(
        left(&queue(&[Job::Test, Job::Cover]), "not built", "not run"),
        "1 crate(s) not built, and 1 coverage build(s) not run"
    );
    assert_eq!(
        left(
            &queue(&[Job::Cover, Job::Lint(&[]), Job::Lint(&[])]),
            "not built",
            "not run"
        ),
        "0 crate(s) not built, 1 coverage build(s) not run, and 2 lint pass(es) not run"
    );
}

#[test]
fn the_l7r_gate_build_is_named_among_what_is_left_and_goes_on_past_a_run_of_the_checks() {
    use super::{said::going, takes, Run};
    let queue = |jobs: &[Job]| -> VecDeque<(PathBuf, Job)> {
        jobs.iter()
            .map(|j| (PathBuf::from("rust/a/Cargo.toml"), *j))
            .collect()
    };
    // 499 T56: the tree's own `l7r-gate`, named apart from the lint passes
    assert_eq!(
        left(
            &queue(&[Job::Cover, Job::Tool, Job::Lint(&[])]),
            "not built",
            "not run"
        ),
        "0 crate(s) not built, 1 coverage build(s) not run, 1 l7r-gate build not run, and 1 lint pass(es) not run"
    );
    assert_eq!(
        left(&queue(&[Job::Test, Job::Tool]), "left to it", "with them"),
        "1 crate(s) left to it, and 1 l7r-gate build with them"
    );
    assert_eq!(Job::Tool.what(&[]), "its l7r-gate build (the tool profile)");
    // no run of the checks compiles it, so none takes it from the pre-warm
    assert!([Run::Idle, Run::Other, Run::Cover]
        .iter()
        .all(|r| !takes(*r, Job::Tool)));
    assert!(takes(Run::Other, Job::Test) && !takes(Run::Other, Job::Cover));
    // what goes on once a run took the test builds and lint passes
    assert_eq!(going(&queue(&[Job::Tool])), "its l7r-gate build goes on");
    assert_eq!(
        going(&queue(&[Job::Cover, Job::Cover])),
        "its 2 coverage build(s) go on until a coverage run starts"
    );
    assert_eq!(
        going(&queue(&[Job::Tool, Job::Cover])),
        "its l7r-gate build goes on, and its 1 coverage build(s) until a coverage run starts"
    );
}
