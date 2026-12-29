// A failed test run again at once, alone, in promotion (`again.rs`).

use std::sync::{Arc, Mutex};

use super::side::built;
use super::*;

// What libtest prints for a program of three tests, `names` failed.
fn red(names: &[&str]) -> Ran {
    let list: String = names.iter().map(|n| format!("    {n}\n")).collect();
    let shown: String = names
        .iter()
        .map(|n| {
            format!("---- {n} stdout ----\nthread '{n}' panicked at src/lib.rs:5:9:\nlate\n\n")
        })
        .collect();
    let (failed, passed) = (names.len(), 3 - names.len());
    fakes::says(101, &format!("\nrunning 3 tests\n\nfailures:\n\n{shown}\nfailures:\n{list}\ntest result: FAILED. {passed} passed; {failed} failed; 0 ignored\n"))
}

// Whether the call is a rerun.
fn alone(c: &fakes::Call) -> bool {
    c.words.iter().any(|w| w == "--exact")
}

fn green(n: usize) -> Ran {
    fakes::says(
        0,
        &format!("test result: ok. {n} passed; 0 failed; 0 ignored\n"),
    )
}

// The world under the goal `make`, and what it says at once.
fn under(mut world: Held<World>, make: &str) -> (Held<World>, Arc<Mutex<Vec<String>>>) {
    let said = Arc::new(Mutex::new(Vec::new()));
    let to = Arc::clone(&said);
    world.make = make.to_owned();
    world.at_once = Box::new(move |l| to.lock().unwrap().push(l.to_owned()));
    (world, said)
}

// The one rerun said, its record.
fn record(said: &Mutex<Vec<String>>) -> serde_json::Value {
    let said = said.lock().unwrap();
    assert_eq!(said.len(), 1, "{said:?}");
    serde_json::from_str(said[0].strip_prefix("rust-checks: AGAIN ").unwrap()).unwrap()
}

fn runs_of(world: &World, exe: &str) -> Vec<String> {
    let calls = calls(world).into_iter();
    calls
        .filter(|c| c.starts_with(&format!("exe {exe}")))
        .collect()
}

// `rust/a`'s library program: `first` on its whole run, `then` on the rerun.
fn a_lib(world: &World, first: fn() -> Ran, then: fn() -> Ran) {
    fakes::binary(&world.target.join("a-lib"), "again", move |c| {
        if alone(c) {
            then()
        } else {
            first()
        }
    });
}

// Catches a batch held for a test that passes when run again, a green kept for it, and a program left unrun behind it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_test_that_passes_again_passes_its_crate_which_keeps_no_green() {
    let (_root, world) = built("again-pass");
    let (world, said) = under(world, "check-tier");
    a_lib(&world, || red(&["t::two_times"]), || green(1));
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout
            .contains("PASSED AGAIN on rust/a: t::two_times failed, then passed"),
        "{}",
        done.stdout
    );
    let ran = runs_of(&world, "a-lib");
    assert_eq!(ran.len(), 2, "{ran:?}");
    assert!(
        ran[1].ends_with("t::two_times --exact --test-threads=1"),
        "{ran:?}"
    );
    assert_eq!(runs_of(&world, "a-it").len(), 1);
    let got = record(&said);
    assert_eq!(got["crate"], "rust/a");
    assert_eq!(got["passed"], serde_json::json!(["t::two_times"]));
    assert_eq!(got["failed"], serde_json::json!([]));
    let kept = |k: &str| std::fs::read_to_string(got[k].as_str().unwrap()).unwrap();
    assert!(kept("first").contains("failing tests: t::two_times\n"));
    assert!(kept("second").contains("test result: ok. 1 passed"));
    // the next run runs the crate again, and not the one that passed at once
    answer(&world, "test", &[], false);
    assert_eq!(runs_of(&world, "a-lib").len(), 4);
    assert_eq!(runs_of(&world, "b-lib").len(), 1);
}

// check-4003's own output (2026-12-25), cut to its failure: a comparison of two times, which passed when run again by hand.
// Catches a real run's output whose failed test is not read from it, so that its batch is held as check-4003 was.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn check_4003_s_failure_is_run_again_and_its_crate_passes() {
    let (_root, world) = built("again-4003");
    let (world, said) = under(world, "check-tier");
    a_lib(
        &world,
        || fakes::says(101, include_str!("again_check_4003.txt")),
        || green(1),
    );
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let name = "rustc::tests::same_code::a_build_since_the_last_run_leaves_every_time_new";
    let got = record(&said);
    assert_eq!(got["passed"], serde_json::json!([name]));
    assert!(runs_of(&world, "a-lib")[1].contains(name));
}

// Catches a change charged with the test that passed beside one that failed again, and the crate's later program left unrun.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn only_the_tests_that_fail_again_are_handed_on_and_the_later_programs_run() {
    let (_root, world) = built("again-part");
    let (world, said) = under(world, "check-tier");
    a_lib(
        &world,
        || red(&["t::chance", "t::real"]),
        || red(&["t::real"]),
    );
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("---- t::real stdout"),
        "{}",
        done.stderr
    );
    assert!(!done.stderr.contains("t::chance"), "{}", done.stderr);
    assert_eq!(runs_of(&world, "a-it").len(), 1);
    let got = record(&said);
    assert_eq!(got["passed"], serde_json::json!(["t::chance"]));
    assert_eq!(got["failed"], serde_json::json!(["t::real"]));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_second_run_that_names_nothing_or_runs_no_test_leaves_the_first_s_red() {
    let crashed: fn() -> Ran = || fakes::says(134, "aborted\n");
    let none_ran: fn() -> Ran = || green(0);
    for (tag, then) in [("again-crash", crashed), ("again-none", none_ran)] {
        let (_root, world) = built(tag);
        let (world, said) = under(world, "check-tier");
        a_lib(&world, || red(&["t::x"]), then);
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, 1);
        assert!(done.stderr.contains("---- t::x stdout"), "{}", done.stderr);
        assert_eq!(record(&said)["failed"], serde_json::json!(["t::x"]));
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn nothing_is_run_again_under_another_goal_or_where_no_failed_test_is_named() {
    let unnamed: fn() -> Ran = || fakes::says(101, "boom\n");
    let miscounted: fn() -> Ran = || {
        fakes::says(
            101,
            "failures:\n    a::b\n\ntest result: FAILED. 1 passed; 2 failed; 0 ignored\n",
        )
    };
    let killed: fn() -> Ran = || Ran {
        code: 1,
        ..red(&["t::x"])
    };
    let named: fn() -> Ran = || red(&["t::x"]);
    let cases = [
        ("check-tier", unnamed),
        ("check-tier", miscounted),
        ("check-tier", killed),
        ("builder-checks", named),
    ];
    for (n, (make, first)) in cases.into_iter().enumerate() {
        let (_root, world) = built(&format!("again-not-{n}"));
        let (world, said) = under(world, make);
        a_lib(&world, first, || green(1));
        assert_eq!(answer(&world, "test", &[], false).code, 1);
        assert!(said.lock().unwrap().is_empty());
        assert_eq!(runs_of(&world, "a-lib").len(), 1);
        // the later program runs in promotion alone
        assert_eq!(
            runs_of(&world, "a-it").len(),
            usize::from(make == "check-tier")
        );
    }
}

// Catches a batch held for what a test left as its failure cut it short, and a passing test's leftover let through.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_failed_test_s_leftover_holds_nothing_and_one_beside_no_failure_or_left_again_does() {
    let leaves = |world: &World, first: fn() -> Ran, twice: bool| {
        fakes::binary(&world.target.join("a-lib"), "leaves", move |c| {
            let again = alone(c);
            if !again || twice {
                std::fs::write(Path::new(c.var("TMPDIR")).join("karo-left"), "").unwrap();
            }
            if again {
                green(1)
            } else {
                first()
            }
        });
    };
    let cases: [(fn() -> Ran, bool, i32); 3] = [
        (|| red(&["t::x"]), false, 0),
        (|| red(&["t::x"]), true, 1),
        (|| green(3), false, 1),
    ];
    for (n, (first, twice, code)) in cases.into_iter().enumerate() {
        let (_root, world) = built(&format!("again-left-{n}"));
        let (world, said) = under(world, "check-tier");
        leaves(&world, first, twice);
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, code, "{n}: {}", done.stderr);
        if n < 2 {
            let left = record(&said)["left"][0].as_str().unwrap().to_owned();
            assert!(left.contains("karo-left"), "{left}");
        }
    }
}

// A run told to use no kept result, as `develop` is asked, goes through `cargo test`: every program runs, and the failed tests of all of
// them again. Catches `develop` failed by chance.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn cargo_test_s_failed_tests_are_run_again_too() {
    let (root, ..) = kept_crates();
    let mut world = fakes::world_of(&root, |c| {
        if !c.opens("test --no-fail-fast --tests") {
            return fakes::says(0, "");
        }
        if alone(c) {
            return green(2);
        }
        let (one, two) = (red(&["t::x"]), red(&["it::y"]));
        fakes::says(101, &(one.stdout + &two.stdout))
    });
    world.no_reuse = true;
    let (world, said) = under(world, "check-tier");
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        record(&said)["passed"],
        serde_json::json!(["t::x", "it::y"])
    );
    let again = calls(&world)
        .into_iter()
        .find(|c| c.contains("--exact"))
        .unwrap();
    assert!(
        again.ends_with("-- t::x it::y --exact --test-threads=1 --format pretty"),
        "{again}"
    );
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone: the runner reads the line there.
#[test]
fn a_line_said_at_once_goes_to_the_run_s_own_output() {
    super::super::again::to_stdout("");
}

// Would catch a question by name asked twice over: its answer is one run's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_run_that_asks_tests_by_name_runs_none_of_them_again() {
    let (_root, world) = built("again-by-name");
    let (world, said) = under(world, "check-tier");
    let world = world.map(|w| World {
        only: ["t::a", "--exact", "--test-threads=1"]
            .map(str::to_owned)
            .to_vec(),
        ..w
    });
    a_lib(&world, || green(1), || red(&["t::a"]));
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_ne!(done.code, 0);
    assert!(
        done.stdout.contains("\"failed\":[\"t::a\"]"),
        "{}",
        done.stdout
    );
    assert!(said.lock().unwrap().is_empty());
}

// What a program says of two tests asked by name, one of which it lacks.
fn one_of_two() -> Ran {
    fakes::says(
        0,
        "\nrunning 1 test\ntest t::a ... ok <0.001s>\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out\n",
    )
}

// `world` asking `t::a` and `t::gone` by name.
fn asking_two(world: Held<World>) -> Held<World> {
    world.map(|w| World {
        only: ["t::a", "t::gone", "--exact", "--test-threads=1"]
            .map(str::to_owned)
            .to_vec(),
        ..w
    })
}

// Would catch a test that passed told as lacking, by which `develop`'s pass is never seen and no third run is made: a run's per-test
// lines are taken out of its output before the checks read it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_test_that_passes_is_answered_as_passed_by_the_built_program() {
    let (_root, world) = built("by-name-passes");
    let world = asking_two(world);
    a_lib(&world, one_of_two, one_of_two);
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let told = "\"passed\":[\"t::a\"],\"failed\":[],\"lacking\":[\"t::gone\"]";
    assert!(done.stdout.contains(told), "{}", done.stdout);
}

// Would catch the same where the crate's tests go through `cargo test`, whose quiet format names no test that passed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_test_that_passes_is_answered_as_passed_by_cargo_test() {
    let (root, ..) = kept_crates();
    let mut world = fakes::world_of(&root, |c| {
        if c.opens("test --no-fail-fast --tests") {
            return one_of_two();
        }
        fakes::says(0, "")
    });
    world.no_reuse = true;
    let (world, _) = under(asking_two(world), "check-tier");
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let told = "\"passed\":[\"t::a\"],\"failed\":[],\"lacking\":[\"t::gone\"]";
    assert!(done.stdout.contains(told), "{}", done.stdout);
    let by_name = calls(&world);
    let asked = by_name.iter().find(|c| c.contains("--exact")).unwrap();
    assert!(asked.contains("--format pretty"), "{asked}");
}
