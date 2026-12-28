use super::{judged, left_out, most, others, over, MOST, STANDING};
use crate::rustc::Ran;

const ROWS: &str = "# a comment\nrust/a m::old 7\nrust/flow * 99\n";

// `n` tests of `module`, each told twice.
fn told(module: &str, n: usize) -> String {
    (0..n * 2)
        .map(|i| format!("{module}::t{}\n", i / 2))
        .collect()
}

// Catches a sixth test let through, five refused, a start counted for a test, and a standing module's own number not held.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_module_s_sixth_test_that_starts_git_is_refused_and_a_standing_one_s_next() {
    let refused = |krate: &str, told: &str| over(ROWS, krate, told).len();
    assert_eq!(refused("rust/a", &told("m::tests", MOST)), 0);
    assert_eq!(refused("rust/a", &told("m::old", 7)), 0);
    assert_eq!(refused("rust/b", &told("m::old", 7)), 1);
    assert_eq!(refused("rust/flow", &told("m::tests", 20)), 0);
    // a thread of a test's own, and a run on the program's first thread, name no module
    assert_eq!(refused("rust/a", "-\nmain\n"), 0);
    let both = told("m::old", 8) + &told("n::tests", 6);
    let said = over(ROWS, "rust/a", &both);
    assert!(said[0].starts_with(
        "rust-checks: rust/a: 8 tests of `m::old` start the real git, 7 may\n  fix: "
    ));
    assert!(said[1].contains(" 6 tests of `n::tests` start the real git, 5 may\n"));
}

// Catches a red run turned to another exit, a green one left green, and the starts miscounted.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_run_over_the_cap_is_red_and_its_starts_are_counted() {
    let dir = l7r_os::tempdir::TempDir::new("git-starts");
    let at = dir.path().join("git");
    let run = |code: i32| {
        let mut ran = Ran {
            code,
            stdout: String::new(),
            stderr: String::new(),
        };
        let n = judged("rust/a", &at, &mut ran);
        (n, ran.code, !ran.stderr.is_empty())
    };
    assert_eq!(run(0), (0, 0, false));
    std::fs::write(&at, told("m::tests", 6)).unwrap();
    assert_eq!((run(0), run(101)), ((12, 1, true), (12, 101, true)));
}

// Catches a row of the standing list that is not read, and one that no longer allows more than the rule does.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn each_standing_row_is_read_and_allows_more_than_the_rule() {
    for row in STANDING.lines().filter(|l| !l.starts_with('#')) {
        let (at, _) = row.rsplit_once(' ').unwrap();
        let (krate, module) = at.split_once(' ').unwrap();
        assert!(most(STANDING, krate, module) > MOST, "{row}");
    }
}

// Catches a module's other tests not asked for where they could take it past its number, and asked for where they could not: too few, no
// start told of the module, or past its number already. A test that should panic is known by its own name, and another module's is no part.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn the_tests_a_count_wants_are_those_that_could_take_their_module_past_its_number() {
    let listed = |n: usize| -> String {
        let own = (0..n).map(|i| format!("m::tests::t{i}: test\n"));
        own.chain(["m::tests::deep::t9: test\nn::t9: test\n\n9 tests, 0 benchmarks\n".to_owned()])
            .collect()
    };
    let ran = [
        "test m::tests::t0 ... ok <0.010s>",
        "test m::tests::t1 - should panic ... ok <0.010s>",
        "no test's line",
    ]
    .map(str::to_owned);
    let wanted = |krate: &str, told: &str, n: usize| left_out(ROWS, krate, told, &ran, &listed(n));
    let one = told("m::tests", 1);
    assert!(wanted("rust/a", &one, 6).is_empty());
    let rest = [
        "m::tests::t2",
        "m::tests::t3",
        "m::tests::t4",
        "m::tests::t5",
        "m::tests::t6",
    ];
    assert_eq!(wanted("rust/a", &one, 7), rest);
    assert!(wanted("rust/flow", &one, 7).is_empty());
    assert!(wanted("rust/a", "-\n", 7).is_empty());
    assert!(wanted("rust/a", &told("m::tests", 6), 9).is_empty());
}

// Catches a program started again for a run that started no git.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_run_that_started_no_git_asks_nothing_more() {
    let dir = l7r_os::tempdir::TempDir::new("git-starts-none");
    let none = |words: &[String]| -> Ran { panic!("asked {words:?}") };
    others("rust/a", &dir.path().join("git"), &[], &none);
}
