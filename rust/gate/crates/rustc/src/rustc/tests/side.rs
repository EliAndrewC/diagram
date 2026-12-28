// The owed crates' tests run side by side from their built binaries (`side.rs`).

use super::phases::phases;
use super::*;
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
        if c.var("TMPDIR").contains("/l7r-rust-tests-a-p") {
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

// Catches a crate let through with six tests of one module on the real git, and starts that its line does not say.
#[test]
fn a_crate_s_tests_on_the_real_git_are_counted_and_too_many_are_red() {
    let (root, world) = built("one");
    let starts = |crate_: &str, n: usize| {
        let lib = world.target.join(format!("{crate_}-lib"));
        fakes::binary(&lib, "starts git", move |c| {
            let told: String = (0..n).map(|t| format!("m::tests::t{t}\n")).collect();
            std::fs::write(c.var(crate::rustc::git_starts::TO), told).unwrap();
            fakes::says(0, "test result: ok. 9 passed\n")
        });
    };
    starts("a", 6);
    starts("b", 5);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 1);
    let said = "rust-checks: rust/a: 6 tests of `m::tests` start the real git, 5 may\n  fix: ";
    assert!(done.stderr.contains(said), "{}", done.stderr);
    assert!(!done.stderr.contains("rust/b: 5 tests"));
    let lines = phases(&root);
    let of = |c: &str| {
        let own = |l: &&Value| l["step"] == "test" && l["crates"] == json!([c]);
        lines.iter().find(own).unwrap()["git_starts"].clone()
    };
    assert_eq!((of("rust/a"), of("rust/b")), (json!(6), json!(5)));
}

// Would catch a fresh run that counts nothing: promotion asks `develop` by one whether a crate is red there too, and was told of a module
// past its number that all is well, so the changes beside it were searched for the one that brought the red.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_fresh_run_counts_the_starts_too() {
    let (root, ..) = kept_crates();
    let mut world = fakes::world_of(&root, |c| {
        if c.is("test --tests", &["rust/a/Cargo.toml"]) {
            let told: String = (0..6).map(|t| format!("m::tests::t{t}\n")).collect();
            std::fs::write(c.var(crate::rustc::git_starts::TO), told).unwrap();
        }
        fakes::says(0, "test result: ok. 9 passed\n")
    });
    world.no_reuse = true;
    let done = answer(&world, "test", &[], false);
    let said = "rust-checks: rust/a: 6 tests of `m::tests` start the real git, 5 may\n  fix: ";
    assert!(
        done.code == 1 && done.stderr.contains(said),
        "{}",
        done.stderr
    );
    let lines = phases(&root);
    let own = |l: &&Value| l["step"] == "test" && l["crates"] == json!(["rust/a"]);
    assert_eq!(lines.iter().find(own).unwrap()["git_starts"], json!(6));
}

#[test]
fn a_failing_binary_stops_its_crate_and_a_leak_fails_it() {
    let (root, world) = built("one");
    fakes::binary(&world.target.join("b-lib"), "red", |_| {
        fakes::says(101, "boom\n")
    });
    fakes::binary(&world.target.join("a-it"), "leaves two", |c| {
        let tmp = Path::new(c.var("TMPDIR"));
        std::fs::write(tmp.join("l7r-leak-t160"), "").unwrap();
        std::fs::create_dir_all(tmp.join("l7r-tmp/l7r-leak-t62")).unwrap();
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
                .contains("left 2 entries in their TMPDIR, which they must remove: l7r-leak-t160, l7r-tmp/l7r-leak-t62"),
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
