use super::{failed, Failed, There};

// A red run as `rust-test` prints it: each crate with its failed tests and what each said, the first told how to get a backtrace.
fn run(crates: &[(&str, &[(&str, &str)])]) -> String {
    let mut out =
        String::from("rust-checks: test on rust/z: test result: ok. 3 passed; 0 failed\n");
    for (dir, tests) in crates {
        out += &format!("rust-checks: test FAILED on {dir}\n\nrunning 9 tests\n\nfailures:\n\n");
        for (i, (name, said)) in tests.iter().enumerate() {
            let hint =
                "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
            let hint = if i == 0 { hint } else { "" };
            out += &format!("---- {name} stdout ----\n{said}\n{hint}\n");
        }
        let names: String = tests.iter().map(|(n, _)| format!("    {n}\n")).collect();
        let n = tests.len();
        out += &format!(
            "\nfailures:\n{names}\ntest result: FAILED. 8 passed; {n} failed; 0 ignored\n\n"
        );
        out += "rust-checks: the red run's output is kept: /x/failed.txt\nother words\n";
    }
    let n = crates.len();
    out + &format!("rust-checks: {n} crate(s) failed test - fix the failing test cargo names\n")
}

const LIST: &str = "thread 'list' panicked at a/x.rs:5:5:\ntoo long: docs/a.md, 15919 bytes";

// Catches a failed test missed in an output of several crates, and the hint read as a part of what a test said.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn each_failed_test_is_read_with_what_it_said() {
    let read = failed(&run(&[
        ("rust/a", &[("list", LIST), ("bare", "")]),
        ("rust/b", &[("list", "b")]),
    ]))
    .unwrap();
    let names: Vec<(&str, &str, &str)> = read
        .iter()
        .map(|f| (f.dir.as_str(), f.name.as_str(), f.said.trim()))
        .collect();
    let want = [
        ("rust/a", "list", LIST),
        ("rust/a", "bare", ""),
        ("rust/b", "list", "b"),
    ];
    assert_eq!(names, want);
}

// Catches an output with a failure that is no failed test's, or that names fewer than it counts, read as if it were all there.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn an_output_not_read_whole_is_none() {
    let whole = run(&[("rust/a", &[("list", LIST)])]);
    // a lint's red is reported alone, and is none of them
    let lint = "rust-checks: lint FAILED on rust/a\nerror: x\nrust-checks: 1 crate(s) failed lint - fix it\n";
    assert!(failed(&whole).is_some());
    assert_eq!(failed(&format!("{whole}{lint}")), failed(&whole));
    for (from, to) in [
        // a crate that does not build, by its own line and by the count
        (
            "rust-checks: test FAILED on rust/a",
            "rust-checks: build FAILED on rust/a",
        ),
        ("failed test - ", "failed build - "),
        // a crate counted and not shown, a count that is none, and a run that ended before its count
        ("1 crate(s) failed", "2 crate(s) failed"),
        ("1 crate(s) failed", "some crate(s) failed"),
        ("rust-checks: 1 crate(s) failed test", "killed"),
        // a test counted and not named, a result with no count, and a program that died before its result
        ("; 1 failed;", "; 2 failed;"),
        ("; 1 failed;", "; no failed;"),
        ("; 1 failed;", ";"),
        ("test result: FAILED. ", "signal: 11 "),
    ] {
        assert!(whole.contains(from), "{from}");
        assert_eq!(failed(&whole.replace(from, to)), None, "{to}");
    }
    assert_eq!(failed("make: *** [Makefile:1: rust-test] Error 1\n"), None);
}

// Catches a list the batch added a file to taken for `develop`'s own, and `develop`'s taken for the batch's over a figure.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn a_test_is_known_by_its_name_and_by_what_it_said_figures_aside() {
    let one = |dir: &str, name: &str, said: &str| Failed {
        dir: dir.to_owned(),
        name: name.to_owned(),
        said: said.to_owned(),
    };
    let develop = [one("rust/a", "list", LIST), one("rust/a", "bare", "words")];
    let longer = LIST.replace("15919", "15862").replace(":5:5:", ":6:5:");
    for (test, there) in [
        (one("rust/a", "list", &longer), There::Same),
        (one("rust/a", "bare", "\n"), There::Same),
        (
            one("rust/a", "list", &LIST.replace("a.md", "b.md")),
            There::Else,
        ),
        (
            one("rust/a", "list", &format!("{LIST}\ndocs/b.md")),
            There::Else,
        ),
        (one("rust/a", "gone", ""), There::Not),
        (one("rust/b", "list", LIST), There::Not),
    ] {
        assert_eq!(test.there(&develop), there, "{test:?}");
    }
}

// Three failures of `develop`'s that a second run words anew, and two that are not the same: CHECK-4060 and CHECK-4062 (a clock time),
// CHECK-4257 (a scratch directory, and the compiler by its path), CHECK-4091 (a list one file longer). Catches good work held for a clock,
// and a day or a path of the clone's, which are parts of a name, left out with it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_red_promoted.
#[test]
fn what_each_run_words_anew_is_no_difference() {
    let one = |said: &str| Failed {
        dir: "rust/a".to_owned(),
        name: "t".to_owned(),
        said: said.to_owned(),
    };
    for (batch, develop, there) in [
        (
            "add `### T02 part B (2026-12-26T01:12Z)` to specs/999-x/plan.md",
            "add `### T02 part B (2026-12-26T01:13Z)` to specs/999-x/plan.md",
            There::Same,
        ),
        ("at 2026-12-26T01:21:07.5Z, late", "at 2026-12-26T01:23:59Z, late", There::Same),
        (
            "load 23.18->23.18\nerror: `/tmp/l7r-tmp/p1794152-37/wrap rustc -vV`\n/tmp/l7r-tmp/p1794152-37/wrap: 2: exec: /usr/bin/time: not found",
            "load 47.37->47.37\nerror: `/tmp/l7r-tmp/p1994682-3/wrap /home/agent/bin/rustc -vV`\n/tmp/l7r-tmp/p1994682-3/wrap: 2: exec: /usr/bin/time: not found",
            There::Same,
        ),
        (
            "left: [\".settings/a.txt\", \".settings/b.json\"]",
            "left: [\".settings/a.txt\"]",
            There::Else,
        ),
        ("long: docs/2026-12-25/a.md", "long: docs/2026-12-26/a.md", There::Else),
        ("2026-12-25 é", "2026-12-26 é", There::Else),
        (
            "/diagram/.worktrees/check/docs/a/CLAUDE.md",
            "/diagram/.worktrees/check/docs/b/CLAUDE.md",
            There::Else,
        ),
    ] {
        assert_eq!(one(batch).there(&[one(develop)]), there, "{batch}");
    }
}
