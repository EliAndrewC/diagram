// What is cut out of a run's output, the second tree's first build, and the looks at a file that grows.

use super::*;

const RED: &str = "== make check-tier rust-test ==
rust-checks: AGAIN {\"crate\":\"rust/a\",\"failed\":[\"t::x\",\"t::y\"],\"passed\":[]}
rust-checks: test FAILED on rust/a
test t::x ... FAILED
test t::y ... FAILED

failures:

---- t::x stdout ----
thread 't::x' panicked at rust/a/src/x.rs:5:9:
    late

---- t::y stdout ----
thread 't::y' panicked at rust/a/src/y.rs:7:9:
wrong

failures:
    t::x
    t::y

test result: FAILED. 3 passed; 2 failed; 0 ignored

rust-checks: test FAILED on rust/b
failures:

---- u::z stdout ----
thread 'u::z' panicked at rust/b/src/z.rs:1:1:
bad

failures:
    u::z

test result: FAILED. 0 passed; 1 failed; 0 ignored

rust-checks: 2 crate(s) failed test - fix the failing test cargo names
";

fn cleared<'a>(all: &'a [(&'a str, &'a str)]) -> impl Fn(&str, &str) -> bool + 'a {
    move |dir, name| all.contains(&(dir, name))
}

// Would catch a real failure cut out with one that passed at last, and a passed one left for a change to be charged with.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn only_the_tests_that_passed_at_last_are_cut_out_of_the_output() {
    let (text, gone) = without(RED, &cleared(&[("rust/a", "t::x")]));
    assert!(gone.is_empty());
    assert!(!text.contains("t::x") && !text.contains("x.rs"), "{text}");
    let left = failed(&text).unwrap();
    let names: Vec<&str> = left.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["t::y", "u::z"]);
    assert!(left[0].said.contains("wrong"), "{:?}", left[0]);
    // a crate with none left goes whole, and the count follows
    let both = [("rust/a", "t::x"), ("rust/a", "t::y")];
    let (text, gone) = without(RED, &cleared(&both));
    assert_eq!(gone, ["rust/a"]);
    assert_eq!(failed(&text).unwrap().len(), 1);
    assert!(text.contains("rust-checks: 1 crate(s) failed test"));
    let all = [both[0], both[1], ("rust/b", "u::z")];
    let (text, gone) = without(RED, &cleared(&all));
    assert_eq!(gone, ["rust/a", "rust/b"]);
    assert_eq!(text, "== make check-tier rust-test ==\n");
}

// Would catch a crate still charged by its own red line in the event log after its failures were taken out.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_crate_whose_failures_are_gone_leaves_the_event_lines_too() {
    let left = Left {
        attempt: PathBuf::new(),
        red: Vec::new(),
        gone: vec!["rust/a".to_owned()],
    };
    let of = |step: &str, crates: &[&str]| json!({"step": step, "crates": crates});
    let events = vec![
        of("test", &["rust/a/"]),
        of("test", &["rust/a", "rust/b"]),
        of("test", &[]),
        of("build", &["rust/a"]),
    ];
    let want = vec![
        of("test", &["rust/b"]),
        of("test", &[]),
        of("build", &["rust/a"]),
    ];
    assert_eq!(left.events(events), want);
}

// Would catch a line read in two halves, one read twice, or the lines of a run made again passed over because the file was cut under it.
#[test]
fn a_file_is_read_by_whole_lines_as_it_grows() {
    let dir = karo_os::tempdir::TempDir::new("asked-gained");
    let file = dir.join("a.log");
    let mut read = 0;
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\ntw").unwrap();
    assert_eq!(gained(&file, &mut read), "one\n");
    std::fs::write(&file, "one\ntwo\n").unwrap();
    assert_eq!(gained(&file, &mut read), "two\n");
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\n").unwrap();
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\nnew\n").unwrap();
    assert_eq!(gained(&file, &mut read), "new\n");
}

// Would catch a whole crate's pass, by a `develop` older than the question by name, taken for a test's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_crate_not_there_lacks_its_tests_and_a_run_with_no_answer_names_none() {
    let dir = karo_os::tempdir::TempDir::new("asked-ask");
    let attempt = dir.join("a.log");
    let names = ["t::x".to_owned()];
    let never = |_: &str| panic!("a crate not there was run");
    let a = ask(&dir, ("rust/a", &names), &attempt, &never);
    assert_eq!((a.code, a.lacking.as_slice()), (0, &names[..]));
    std::fs::create_dir_all(dir.join("rust/a")).unwrap();
    let asked = Mutex::new(String::new());
    let run = |target: &str| {
        *asked.lock().unwrap() = target.to_owned();
        0
    };
    let a = ask(&dir, ("rust/a", &names), &attempt, &run);
    assert!(a.passed.is_empty() && a.lacking.is_empty());
    let target = asked.into_inner().unwrap();
    assert_eq!(
        target,
        "rust-test CRATE=rust/a AGAIN=t::x KARO_RUST_FRESH=1"
    );
}

// Would catch `develop` taken for red because its tool refused the question.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_run_that_judged_nothing_is_no_answer() {
    let of = |code: i32, said: &str| Answer {
        code,
        said: said.to_owned(),
        ..Answer::default()
    };
    assert!(!of(2, "usage: karo-gate rust\n").judged());
    assert!(of(2, "rust-checks: build FAILED on rust/a\n").judged());
    assert!(of(0, "").judged());
    let answered = Answer {
        failed: vec!["t::x".to_owned()],
        ..of(2, "")
    };
    assert!(answered.judged());
}

// Would catch the second tree built at every start of the runner, as where its size is one its own build passes, never emptied, or its
// first build never made.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn the_second_tree_is_built_once_and_again_when_it_has_grown_to_twice_that() {
    let dir = karo_os::tempdir::TempDir::new("asked-built");
    let (common, cache) = (dir.join("common"), dir.join("cache"));
    let checkout = dir.join("tree");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::fs::create_dir_all(checkout.join("rust/a")).unwrap();
    std::fs::create_dir_all(checkout.join("rust/b")).unwrap();
    let ran = Mutex::new(Vec::new());
    let tree = |_: &str| Ok(checkout.clone());
    let make = |_: &Path, target: &str, _: &Path| {
        ran.lock().unwrap().push(target.to_owned());
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("lib"), vec![1_u8; 40_000]).unwrap();
        0
    };
    let second = Second {
        tree: &tree,
        make: &make,
        look: LOOK,
    };
    // `develop` was asked nothing yet: nothing to build, and the next start looks again
    built(&common, &second, &cache).unwrap();
    assert!(ran.lock().unwrap().is_empty());
    for c in ["rust/a", "rust/b", "rust/a"] {
        line(&common, "probe", &json!({"crate": c})).unwrap();
    }
    built(&common, &second, &cache).unwrap();
    let first = ran.lock().unwrap().clone();
    let of = |c: &str| format!("rust-test CRATE={c} AGAIN=none::none KARO_RUST_FRESH=1");
    assert_eq!(first, [of("rust/a"), of("rust/b")]);
    // what it held is kept, and it is built again only once grown past twice that
    let done = common.join(log::DIR).join("develop-built");
    let kept = || std::fs::read_to_string(&done).unwrap();
    let held = kept();
    assert_eq!(held.parse(), Ok(size_kib(&cache).unwrap()));
    let starts = |runs: usize| {
        built(&common, &second, &cache).unwrap();
        assert_eq!(ran.lock().unwrap().len(), runs);
    };
    starts(2);
    std::fs::write(cache.join("more"), vec![1_u8; 30_000]).unwrap();
    starts(2);
    std::fs::write(cache.join("more"), vec![1_u8; 90_000]).unwrap();
    starts(4);
    assert!(!cache.join("more").exists(), "emptied first");
    assert_eq!(kept(), held);
    // a file from before the size was kept takes the size as it is found, and one with no directory beside it is left
    std::fs::write(&done, "").unwrap();
    starts(4);
    assert_eq!(kept(), held);
    std::fs::remove_dir_all(&cache).unwrap();
    starts(4);
    assert_eq!(kept(), held);
    // a tree that cannot be brought is said, and ends nothing but the build
    let none = |_: &str| Err("no tree".to_owned());
    let broken = Second {
        tree: &none,
        make: &make,
        look: LOOK,
    };
    std::fs::remove_file(&done).unwrap();
    readied(&common, &broken, &dir);
    let lane = log::read(&common);
    assert_eq!(lane.last().unwrap()["why"], "no tree");
}
