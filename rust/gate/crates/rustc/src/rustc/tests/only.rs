// A builder's filtered test run (`only.rs`): the filter reaches every test binary, the run is kept as no crate's green, and its `test`
// Phase line is marked.

use serde_json::Value;

use super::phases::phases;
use super::side::built;
use super::*;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn only(world: Held<World>, words: &[&str]) -> Held<World> {
    world.map(|w| World {
        only: args(words),
        ..w
    })
}

fn kept(root: &Path, name: &str) -> bool {
    root.join(".git/rust-checks").join(name).exists()
}

fn exes(world: &World) -> Vec<String> {
    let mut ran: Vec<String> = calls(world)
        .into_iter()
        .filter(|c| c.starts_with("exe "))
        .collect();
    ran.sort();
    ran
}

#[test]
fn the_filter_is_a_test_run_s_alone_and_a_flag_is_no_filter() {
    let parsed = args(&["test", "--crate", "x", "--only", "land::carry  land::phase"]);
    assert_eq!(parse(&parsed), Some(("test", vec!["x".to_owned()], false)));
    assert_eq!(
        super::super::only::of(&parsed),
        ["land::carry", "land::phase"]
    );
    assert!(super::super::only::of(&args(&["test", "--crate", "x"])).is_empty());
    for refused in [
        &["test", "--only"][..],
        &["test", "--only", ""],
        &["test", "--only", "carry --exact"],
        &["lint", "--only", "carry"],
        &["test-counters", "--only", "carry"],
        &["cover", "--only", "carry"],
    ] {
        assert_eq!(parse(&args(refused)), None, "{refused:?}");
    }
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    let usage = dispatch(
        &world,
        &args(&["test-times", "--crate", "rust/a", "--only", "x"]),
    );
    assert_eq!(usage.code, 2);
    assert!(usage
        .stderr
        .contains("karo-gate rust test --crate DIR... --only \"FILTER ...\""));
    assert!(calls(&world).is_empty());
}

#[test]
fn a_filtered_run_reaches_each_binary_and_keeps_no_green_so_the_next_whole_run_runs_the_crate() {
    let (root, world) = built("only");
    let world = only(world, &["carry"]);
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        exes(&world),
        [
            "exe a-it -Z unstable-options --report-time carry",
            "exe a-lib -Z unstable-options --report-time carry"
        ]
    );
    assert!(done.stdout.contains("rust-checks: test ONLY \"carry\" on rust/a: 2 ran, 0 filtered out - a part, not kept as the crate's green\n"), "{}", done.stdout);
    assert!(done.stdout.ends_with("rust-checks: test clean on 1 crate(s)\nrust-checks: ONLY \"carry\" ran a part of each crate's tests, NOT kept as its green - the correctness tier runs each changed crate whole\n"), "{}", done.stdout);
    assert!(!kept(&root, "test-a") && !kept(&root, "binary-a"));
    // the whole run after it runs every binary again, unfiltered, and keeps its green
    let world = only(world, &[]);
    let whole = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(whole.code, 0, "{}", whole.stderr);
    assert!(!whole.stdout.contains("unchanged"), "{}", whole.stdout);
    assert!(!whole.stdout.contains("ONLY"), "{}", whole.stdout);
    let whole_runs = exes(&world)
        .iter()
        .filter(|c| c.ends_with(" --report-time"))
        .count();
    assert_eq!(whole_runs, 2);
    assert!(kept(&root, "test-a") && kept(&root, "binary-a"));
    // a filtered run where the whole crate's green stands reads it and runs nothing
    let world = only(world, &["carry"]);
    let before = exes(&world).len();
    let stands = answer(&world, "test", &["rust/a".to_owned()], false);
    assert!(stands.stdout.contains("test unchanged on rust/a"));
    assert_eq!(exes(&world).len(), before);
}

#[test]
fn a_filtered_run_leaves_the_counting_build_s_binary_unpassed() {
    let (root, world) = built("only");
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\nname = \"pkg-a\"\n[features]\ncounters = []\n",
    )
    .unwrap();
    let world = only(world, &["carry"]);
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    let world = only(world, &[]);
    let counted = answer(&world, "test-counters", &["rust/a".to_owned()], false);
    assert_eq!(counted.code, 0, "{}", counted.stderr);
    assert!(!counted.stdout.contains("unchanged"), "{}", counted.stdout);
    assert_eq!(
        exes(&world)
            .iter()
            .filter(|c| c.ends_with(" --report-time"))
            .count(),
        2
    );
}

#[test]
fn a_filter_that_runs_no_test_fails_its_crate() {
    let (root, world) = built("only");
    for exe in ["a-lib", "a-it"] {
        fakes::binary(&world.target.join(exe), "runs none", |_| {
            fakes::says(0, "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.01s\n")
        });
    }
    let world = only(world, &["nosuch"]);
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains("rust-checks: test ONLY \"nosuch\" ran no test of rust/a - name a module path its tests hold (e.g. land::carry), or drop ONLY= to run the whole crate"), "{}", done.stderr);
    assert!(done.stderr.contains("1 crate(s) failed test"));
    assert!(!kept(&root, "test-a"));
}

#[test]
fn a_fresh_filtered_run_hands_the_words_to_cargo_and_keeps_nothing() {
    let (root, world) = built("only");
    // no doc pass, whether or not a source holds a fenced block
    let world = only(world, &["carry", "phase"]);
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    assert!(!calls(&world).iter().any(|c| c.contains("--doc")));
    // a fresh run asks no key: `cargo test` itself, the words after its `--`, and still nothing kept
    let fresh = only(fakes::world_of(&root, binary_cargo), &["carry", "phase"]).map(|w| World {
        no_reuse: true,
        ..w
    });
    let done = answer(&fresh, "test", &["rust/b".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let run: Vec<String> = calls(&fresh)
        .into_iter()
        .filter(|c| c.starts_with("test --tests --quiet"))
        .collect();
    assert_eq!(run.len(), 1, "{run:?}");
    // then libtest's pretty lines, from which a run past its bound names its tests still running
    assert!(
        run[0].ends_with("rust/b/Cargo.toml -- carry phase --format pretty"),
        "{run:?}"
    );
    assert!(!kept(&root, "test-b") && !kept(&root, "binary-b"));
}

#[test]
fn a_filtered_run_s_test_line_is_marked_and_a_whole_run_s_is_not() {
    let (root, world) = built("only");
    let world = only(world, &["carry", "phase"]);
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    let world = only(world, &[]);
    assert_eq!(
        answer(&world, "test", &["rust/a".to_owned()], false).code,
        0
    );
    let tests: Vec<Value> = phases(&root)
        .into_iter()
        .filter(|l| l["step"] == "test")
        .collect();
    assert_eq!(tests.len(), 2, "{tests:?}");
    assert_eq!(tests[0]["only"], "carry phase");
    assert!(tests[1].get("only").is_none(), "{}", tests[1]);
    // the build line is the crate's build, whatever ran after it: no mark
    assert!(phases(&root)
        .iter()
        .filter(|l| l["step"] == "build")
        .all(|l| l.get("only").is_none()));
}

#[test]
fn a_filter_with_no_crate_is_refused_with_the_command_to_run() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    let bare = args(&["test", "--only", "land::carry"]);
    assert_eq!(parse(&bare), None);
    let refused = dispatch(&world, &bare);
    assert_eq!(refused.code, 2);
    assert_eq!(refused.stderr, "rust-checks: test ONLY \"land::carry\" names no crate - every crate the filter misses would fail; add CRATE=<dir>, as in `make rust-test CRATE=rust/gate/crates/land ONLY=\"land::carry\"`\n");
    assert!(calls(&world).is_empty());
    // the generic usage for every other malformed line
    assert!(dispatch(&world, &args(&["lint", "--only", "x"]))
        .stderr
        .starts_with("usage:"));
}

// A whole test run of `crates`: the binaries it ran, sorted, and its lines.
fn whole(world: &Held<World>, crates: &[&str]) -> (Vec<String>, String) {
    let asked: Vec<String> = crates.iter().map(|c| format!("rust/{c}")).collect();
    let before = calls(world).len();
    let done = answer(world, "test", &asked, false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let mut ran: Vec<String> = calls(world).split_off(before);
    ran.retain(|c| c.starts_with("exe ") && c.ends_with(" --report-time"));
    ran.sort();
    (ran, done.stdout)
}

// An edit cargo builds: the crate's source and its test binaries both move (`tag` marks the build, `red` a failing library run).
fn edit(root: &Path, world: &World, krate: &str, tag: &str, red: bool) {
    std::fs::write(
        root.join(format!("rust/{krate}/src/lib.rs")),
        format!("//! x\npub fn f() -> &'static str {{ \"{tag}\" }}\n"),
    )
    .unwrap();
    for t in ["lib", "it"] {
        test_binary(&world.target.join(format!("{krate}-{t}")), tag);
    }
    if red {
        let exe = world.target.join(format!("{krate}-lib"));
        fakes::binary(&exe, tag, |_| fakes::says(101, "boom\n"));
    }
}

// A crate green and kept, its source edited, then filtered runs of it (red, then green), a whole run of it beside a second crate, and a
// whole run of both once only the second is edited. The edited crate is run whole, never standing on the green kept before its edit; it
// stands only after a whole green of its current code, its key unmoved since.
#[test]
fn an_edit_s_filtered_runs_leave_its_crate_owed_and_only_a_whole_green_of_it_stands() {
    let (root, world) = built("t87-old");
    let (ran, _) = whole(&world, &["a", "b"]);
    assert_eq!(ran.len(), 4, "{ran:?}");
    // the edit, and the filtered runs a builder iterates with: a red, then a green, neither kept
    edit(&root, &world, "a", "t87-red", true);
    let filtered = only(world, &["binds"]);
    assert_ne!(
        answer(&filtered, "test", &["rust/a".to_owned()], false).code,
        0
    );
    edit(&root, &filtered, "a", "t87-new", false);
    assert_eq!(
        answer(&filtered, "test", &["rust/a".to_owned()], false).code,
        0
    );
    // the whole run (`make builder-checks`, its first): the edited crate runs, its unedited neighbor stands
    let world = only(filtered, &[]);
    let (ran, said) = whole(&world, &["a", "b"]);
    assert_eq!(
        ran,
        [
            "exe a-it -Z unstable-options --report-time",
            "exe a-lib -Z unstable-options --report-time"
        ]
    );
    let stands = said.contains("test unchanged on rust/b") && !said.contains("unchanged on rust/a");
    assert!(stands, "{said}");
    // the second crate edited alone, the whole run again: now the first stands, on the green just kept
    edit(&root, &world, "b", "t87-split", false);
    let (ran, said) = whole(&world, &["a", "b"]);
    assert_eq!(
        ran,
        [
            "exe b-it -Z unstable-options --report-time",
            "exe b-lib -Z unstable-options --report-time"
        ]
    );
    let stands = said.contains("test unchanged on rust/a") && !said.contains("unchanged on rust/b");
    assert!(stands, "{said}");
}

// A program the checks run finds their freed memory given back while they wait on it: a run would otherwise hold hundreds of megabytes
// it no longer uses through cargo's minutes.
#[test]
fn a_run_is_waited_on_with_freed_memory_given_back() {
    assert!(karo_gate_core::given_back(|script| {
        run("sh", &own(&["-c", script]), &BTreeMap::new()).stdout
    }));
}

#[test]
fn a_run_s_line_names_three_and_how_many_more() {
    let names = args(&["a", "b", "c", "d", "e"]);
    let first_three = super::super::only::first_three;
    assert_eq!(first_three(&names), "a b c and 2 more");
    assert_eq!(first_three(&names[..2]), "a b");
}

// Would catch a name read as a filter that matches others, a flag taken for one, or a run by name with no crate.
#[test]
fn tests_asked_by_name_are_run_exactly_and_one_at_a_time() {
    let parsed = args(&["test", "--crate", "x", "--again", "t::a,t::b"]);
    assert_eq!(parse(&parsed), Some(("test", vec!["x".to_owned()], false)));
    let words = super::super::only::of(&parsed);
    assert_eq!(words, ["t::a", "t::b", "--exact", "--test-threads=1"]);
    assert!(super::super::only::by_name(&words) && !super::super::only::by_name(&args(&["t"])));
    for refused in [
        &["test", "--crate", "x", "--again"][..],
        &["test", "--crate", "x", "--again", ""],
        &["test", "--crate", "x", "--again", "t::a,--nocapture"],
        &["test", "--crate", "x", "--again", "t::a t::b"],
        &["lint", "--crate", "x", "--again", "t::a"],
        &["test", "--again", "t::a"],
    ] {
        assert_eq!(parse(&args(refused)), None, "{refused:?}");
    }
}

// Would catch a test the crate lacks told as passed, one that failed told as passed, and an answer read off a run that did not end.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn each_test_asked_by_name_is_answered_passed_failed_or_lacking() {
    let only = args(&["t::a", "t::b", "t::c", "--exact", "--test-threads=1"]);
    let said = |out: &str| {
        super::super::only::answered(&only, "rust/a", out).map(|l| {
            let json = l.strip_prefix(super::super::only::BY_NAME).unwrap();
            serde_json::from_str::<Value>(json).unwrap()
        })
    };
    let red = "test t::a ... ok\ntest t::b ... FAILED\n\nfailures:\n    t::b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n";
    let told = serde_json::json!({"crate": "rust/a", "passed": ["t::a"], "failed": ["t::b"], "lacking": ["t::c"]});
    assert_eq!(said(red), Some(told));
    let none = said("test result: ok. 0 passed; 0 failed; 0 ignored\n").unwrap();
    assert_eq!(none["lacking"].as_array().unwrap().len(), 3);
    assert_eq!(said("test t::a ... ok\n"), None);
    assert_eq!(said("test result: FAILED. 0 passed; 1 failed\n"), None);
}

// Would catch a crate made red for a test it does not hold, by which `develop` would be charged with a batch's own failure.
#[test]
fn a_crate_that_lacks_every_test_asked_by_name_is_no_failure() {
    let (_root, world) = built("by-name");
    let world = only(world, &["t::gone", "--exact", "--test-threads=1"]);
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let line = done
        .stdout
        .lines()
        .find(|l| l.starts_with(super::super::only::BY_NAME));
    assert!(
        line.unwrap().contains("\"lacking\":[\"t::gone\"]"),
        "{}",
        done.stdout
    );
    assert!(!kept(&world.root, "test-rust_a"));
}
