// The pre-warm's own words: a job as a line names it, and what is left of its queue.

use std::collections::VecDeque;
use std::path::PathBuf;

use super::{left, Job};

#[test]
fn each_job_is_named_as_its_line_says_it() {
    assert_eq!(Job::Test.what(&[]), "its test build");
    // a fix-up's coverage build, named on a hung build's line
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
fn the_coverage_builds_go_on_past_a_test_run_and_end_at_a_coverage_run() {
    use super::{said::going, takes, Run};
    assert!(takes(Run::Other, Job::Test) && !takes(Run::Other, Job::Cover));
    assert!(takes(Run::Cover, Job::Cover) && !takes(Run::Idle, Job::Test));
    let two = [Job::Cover, Job::Cover].map(|j| (PathBuf::from("rust/a/Cargo.toml"), j));
    assert_eq!(
        going(&two.into()),
        "its 2 coverage build(s) go on until a coverage run starts"
    );
}
