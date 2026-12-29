// The owed crates' tests run side by side from their built binaries (`side.rs`).

use super::phases::phases;
use super::*;
use crate::Reply;
use serde_json::{json, Value};

mod e2e;

// A fake cargo whose `--no-run` build names two binaries a crate, its integration test first and its library's second, as cargo's JSON
// may.
pub(super) fn two_binaries(c: &fakes::Call) -> Ran {
    if !c.opens("test --no-run") {
        return fakes::says(0, "");
    }
    let of = |t: &str, kind: &str| fakes::names(c, &format!("{}-{t}", c.krate()), kind);
    let named = of("it", "test") + &of("lib", "lib");
    fakes::says(0, &format!("{{\"reason\":\"build-finished\"}}\n{named}"))
}

// Two crates in a repository, `a` named `pkg-a`, with the fake build's four binaries in the world's target.
pub(super) fn built(tag: &str) -> (TempDir, Held<World>) {
    let (root, ..) = kept_crates();
    let world = built_in(&root, tag);
    (root, world)
}

// The same in the repository `root`, `two_crates` of one kind or the other.
pub(super) fn built_in(root: &Path, tag: &str) -> Held<World> {
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\nname = \"pkg-a\"\n",
    )
    .unwrap();
    let world = fakes::world_of(root, two_binaries);
    for c in ["a", "b"] {
        for t in ["lib", "it"] {
            test_binary(&world.target.join(format!("{c}-{t}")), tag);
        }
    }
    world
}

#[test]
fn the_binaries_run_in_cargo_s_order_from_the_crate_with_cargo_s_variables() {
    let (root, world) = built("one");
    let probe = world.target.join("a-lib");
    fakes::binary(&probe, "probe", |c| {
        let cargo = [
            "CARGO_MANIFEST_DIR",
            "CARGO_PKG_NAME",
            "CARGO",
            "CARGO_TARGET_DIR",
        ];
        let mut env = format!(
            "{}|{}\n",
            c.dir.display(),
            cargo.map(|k| c.var(k)).join("|")
        );
        if c.var("TMPDIR").contains("/karo-rust-tests-a-p") {
            env.push_str("own-tmp\n");
        }
        let git = ["GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_0"];
        env.push_str(&(git.map(|k| c.var(k)).join(" ") + "\n"));
        std::fs::write(c.beside.join("env-a"), env).unwrap();
        fakes::says(0, "test result: ok. 7 passed\n")
    });
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let ran: Vec<String> = calls(&world)
        .into_iter()
        .filter(|c| c.starts_with("exe "))
        .collect();
    let mut sorted = ran.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        [
            "exe a-it -Z unstable-options --report-time",
            "exe a-lib -Z unstable-options --report-time",
            "exe b-it -Z unstable-options --report-time",
            "exe b-lib -Z unstable-options --report-time"
        ]
    );
    // within a crate the library's unit tests first, as `cargo test` runs them, and no `cargo test` was asked
    let at = |name: &str| ran.iter().position(|c| c.starts_with(name)).unwrap();
    assert!(at("exe a-lib") < at("exe a-it") && at("exe b-lib") < at("exe b-it"));
    assert!(!calls(&world).iter().any(|c| c.starts_with("test --tests")));
    // the first binary's summary is the crate's, as the first of `cargo test`'s was
    assert!(done
        .stdout
        .contains("rust-checks: test on rust/a: test result: ok. 7 passed"));
    let dir = root.join("rust/a").display().to_string();
    let env = std::fs::read_to_string(world.target.join("env-a")).unwrap();
    assert_eq!(
        env,
        format!(
            "{dir}|{dir}|pkg-a|{}|{}\nown-tmp\n1 core.fsync none\n",
            world.cargo,
            world.target.display()
        )
    );
    // nothing moved: no binary is built or run again
    let before = calls(&world).len();
    assert!(answer(&world, "test", &[], false)
        .stdout
        .contains("test unchanged on rust/b"));
    assert_eq!(
        calls(&world).len(),
        before + 1,
        "only the compiler's version"
    );
}

// Six tests of `rust/a` that start the real git and five of `rust/b`, run under the goal `make`: what the run said at once, and its lines.
fn starts(root: &Path, mut world: Held<World>, make: &str) -> (Reply, Vec<String>, Held<World>) {
    if !world.root.join(crate::rustc::git_starts::LIST).exists() {
        crate::rustc::git_starts::tests::five(&world.root);
    }
    for (crate_, n) in [("a", 6), ("b", 5)] {
        let lib = world.target.join(format!("{crate_}-lib"));
        // a program runs on a worker of its own, which then asks git of the change: this thread's repository is its too
        let repository = karo_os::testkit::git::sharing();
        fakes::binary(&lib, "starts git", move |c| {
            repository();
            let told: String = (0..n).map(|t| format!("m::tests::t{t}\n")).collect();
            std::fs::write(c.var(crate::rustc::git_starts::TO), told).unwrap();
            fakes::says(0, "test result: ok. 9 passed\n")
        });
    }
    let said = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&said);
    world.make = make.to_owned();
    world.at_once = Box::new(move |l| to.lock().unwrap().push(l.to_owned()));
    std::fs::write(root.join("notes.txt"), "no crate's\n").unwrap();
    let done = answer(&world, "test", &[], false);
    let said = said.lock().unwrap().clone();
    (done, said, world)
}

// Catches a builder's crate let through with six tests of one module on the real git, and starts that its line does not say.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_builder_s_crate_with_too_many_tests_on_the_real_git_is_red() {
    let (root, world) = built("one");
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn moved() {}\n").unwrap();
    let (done, said, _world) = starts(&root, world, "rust-test");
    assert_eq!((done.code, said.len()), (1, 0));
    let refused = "rust-checks: rust/a: 6 tests of `m::tests` start the real git, 5 may\n  fix: ";
    assert!(done.stderr.contains(refused), "{}", done.stderr);
    assert!(!done.stderr.contains("rust/b: 5 tests"));
    let lines = phases(&root);
    let of = |c: &str| {
        let own = |l: &&Value| l["step"] == "test" && l["crates"] == json!([c]);
        lines.iter().find(own).unwrap()["git_starts"].clone()
    };
    assert_eq!((of("rust/a"), of("rust/b")), (json!(6), json!(5)));
}

// Would catch a fresh run that counts nothing, so that promotion's question to `develop` names no crate past its number.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_fresh_run_counts_the_starts_too() {
    let (root, ..) = kept_crates();
    let mut world = fakes::world_of(&root, |c| {
        let built = c.words.iter().any(|w| w == "--no-run");
        if !built && c.is("test ", &["--tests", "rust/a/Cargo.toml"]) {
            let told: String = (0..6).map(|t| format!("m::tests::t{t}\n")).collect();
            std::fs::write(c.var(crate::rustc::git_starts::TO), told).unwrap();
        }
        fakes::says(0, "test result: ok. 9 passed\n")
    });
    world.no_reuse = true;
    world.make = "check-tier".to_owned();
    let said = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&said);
    world.at_once = Box::new(move |l| to.lock().unwrap().push(l.to_owned()));
    crate::rustc::git_starts::tests::five(&world.root);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(said.lock().unwrap()[0].starts_with("rust-checks: GIT TESTS {\"crate\":\"rust/a\""));
    let lines = phases(&root);
    let own = |l: &&Value| l["step"] == "test" && l["crates"] == json!(["rust/a"]);
    assert_eq!(lines.iter().find(own).unwrap()["git_starts"], json!(6));
}

// Catches a builder refused for a crate it did not touch, a promotion red over green tests or silent on the crate, and another gate red.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn promotion_says_a_crate_past_its_number_and_no_run_but_its_builder_s_is_red() {
    for (make, touched) in [
        ("builder-checks", false),
        ("static", true),
        ("check-tier", true),
    ] {
        let (root, world) = built("one");
        fakes::commit(&root, "both crates as they stand");
        if touched {
            std::fs::write(root.join("rust/a/src/lib.rs"), "fn moved() {}\n").unwrap();
        }
        let (done, said, _world) = starts(&root, world, make);
        assert_eq!(done.code, 0, "{make}: {}", done.stderr);
        let line = "rust-checks: GIT TESTS {\"crate\":\"rust/a\",\"modules\":[[\"m::tests\",6,5]]}";
        let wanted: &[&str] = if make == "check-tier" { &[line] } else { &[] };
        assert_eq!(said, wanted, "{make}");
    }
}

// Would catch a tree judged by the list of the build that judges it, as three snapshots of 2026-12-28 were: a list mended on `staging` ended
// nothing there.
// Asserts RED_CHARGED_TO_ITS_CAUSE.limits_read_from_tree.
#[test]
fn the_list_of_the_tree_itself_is_what_judges_it() {
    let (root, world) = built("one");
    let list = world.root.join(crate::rustc::git_starts::LIST);
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    std::fs::write(&list, "* * 4\nrust/a m::tests 6\n").unwrap();
    let (_, said, _world) = starts(&root, world, "check-tier");
    let line = "rust-checks: GIT TESTS {\"crate\":\"rust/b\",\"modules\":[[\"m::tests\",5,4]]}";
    assert_eq!(said, [line]);
}

// Catches a list made from a part of a crate's tests, a crate short of its rows passed off as counted, and one that names a module within
// the rule.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn the_rows_of_the_list_are_counted_over_whole_crates() {
    let (root, world) = built("one");
    let (.., world) = starts(&root, world, "test-times");
    let ask = |of: &[&str]| {
        let words = [&["test-times", "--git"], of].concat();
        dispatch(&world, &own(&words))
    };
    let both = ask(&["--crate", "rust/a", "--crate", "rust/b"]);
    assert_eq!(
        (both.stdout.as_str(), both.code),
        ("rust/a m::tests 6\n", 0)
    );
    fakes::binary(&world.target.join("b-it"), "red", |_| {
        fakes::says(101, "boom\n")
    });
    let short = ask(&["--crate", "rust/b"]);
    assert_eq!(short.code, 1);
    let said = "test-times: rust/b is not counted whole:\n";
    assert!(short.stderr.starts_with(said) && short.stderr.contains("\nboom\n"));
    assert_eq!(ask(&[]).code, 2);
}

#[test]
fn a_failing_binary_stops_its_crate_and_a_leak_fails_it() {
    let (root, world) = built("one");
    fakes::binary(&world.target.join("b-lib"), "red", |_| {
        fakes::says(101, "boom\n")
    });
    fakes::binary(&world.target.join("a-it"), "leaves two", |c| {
        let tmp = Path::new(c.var("TMPDIR"));
        std::fs::write(tmp.join("karo-leak-t160"), "").unwrap();
        std::fs::create_dir_all(tmp.join("karo-tmp/karo-leak-t62")).unwrap();
        fakes::says(0, "test result: ok. 1 passed\n")
    });
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("test FAILED on rust/b\nboom"),
        "{}",
        done.stderr
    );
    assert!(
        !calls(&world).iter().any(|c| c.starts_with("exe b-it")),
        "the crate's later binaries are not run"
    );
    assert!(
        done.stderr.contains("test FAILED on rust/a")
            && done
                .stderr
                .contains("left 2 entries in their TMPDIR, which they must remove: karo-leak-t160, karo-tmp/karo-leak-t62"),
        "{}",
        done.stderr
    );
    assert!(done.stderr.contains("2 crate(s) failed test"));
    drop(root);
}

// No `cargo test --doc` runs: no comment here is a doc comment, so a fence in one is no doctest, and a doc pass would cost seconds a
// crate to run no test.
// Asserts CODE_COMMENT_SAYS_WHY.no_doctest.
#[test]
fn no_doc_pass_runs() {
    let (root, world) = built("one");
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\n[features]\ncounters = []\n",
    )
    .unwrap();
    std::fs::write(
        root.join("rust/b/src/lib.rs"),
        "// x\n// ```\n// x\n// ```\n",
    )
    .unwrap();
    let done = answer(&world, "test-counters", &[], false);
    assert!(!done.stderr.contains("doc comment"), "{}", done.stderr);
    assert!(!calls(&world).iter().any(|c| c.contains("--doc")));
    drop(root);
}

#[test]
fn cargo_s_json_gives_the_binaries_in_the_order_cargo_test_runs_them() {
    let json = [
        r#"{"executable":"/t/z-it","target":{"kind":["test"],"name":"z"}}"#,
        r#"{"executable":"/t/b-it","target":{"kind":["test"],"name":"b"}}"#,
        r#"{"executable":"/t/main","target":{"kind":["bin"],"name":"main"}}"#,
        r#"{"executable":null,"target":{"kind":["lib"],"name":"x"}}"#,
        r#"{"executable":"/t/lib","target":{"kind":["lib"],"name":"x"}}"#,
        r#"{"executable":"/t/odd","target":{"kind":["bench"],"name":"o"}}"#,
        r#"{"executable":"/t/bare"}"#,
        r#"{"executable":"/t/plain","target":{"kind":["bin"],"name":"main"},"profile":{"test":false}}"#,
        "not json",
    ]
    .join("\n");
    assert_eq!(
        super::super::kept::test_targets(&json),
        ["/t/lib", "/t/main", "/t/b-it", "/t/z-it", "/t/bare", "/t/odd"]
    );
}
