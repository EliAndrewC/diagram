//! The owed crates' tests run side by side from their built binaries (feature 449 T160, `side.rs`).

use super::*;

/// A fake cargo whose `--no-run` build names two binaries a crate, its integration test first and its library's second, as cargo's JSON
/// may.
pub(super) const TWO_BINARIES: &str = r#"d="$(dirname "$0")"; for m in "$@"; do :; done; c="$(basename "$(dirname "$m")")"
case "$1 $2" in
  "test --no-run") echo '{"reason":"build-finished"}'
    echo '{"executable":"'"$d/$c"'-it","target":{"kind":["test"],"name":"it"}}'
    echo '{"executable":"'"$d/$c"'-lib","target":{"kind":["lib"],"name":"x"}}';;
esac
exit 0"#;

/// Two crates in a repository, `a` named `pkg-a`, with the fake build's four binaries in the world's target.
pub(super) fn built(tag: &str) -> (TempDir, Held<World>) {
    let (root, a, _) = kept_crates();
    std::fs::write(&a, "[package]\nname = \"pkg-a\"\n").unwrap();
    let world = world_with(&root, TWO_BINARIES);
    for c in ["a", "b"] {
        for t in ["lib", "it"] {
            test_binary(&world.target.join(format!("{c}-{t}")), tag);
        }
    }
    (root, world)
}

#[test]
fn the_binaries_run_in_cargo_s_order_from_the_crate_with_cargo_s_variables() {
    let (root, world) = built("one");
    let probe = world.target.join("a-lib");
    crate::write_executable(
        &probe,
        "#!/bin/sh\necho \"exe a-lib $*\" >> \"$(dirname \"$0\")/calls\"\necho \"$PWD|$CARGO_MANIFEST_DIR|$CARGO_PKG_NAME|$CARGO|$CARGO_TARGET_DIR\" > \"$(dirname \"$0\")/env-a\"\ncase \"$TMPDIR\" in */l7r-rust-tests-a-p*) echo own-tmp >> \"$(dirname \"$0\")/env-a\";; esac\necho \"$(git config core.fsync)\" >> \"$(dirname \"$0\")/env-a\"\necho 'test result: ok. 7 passed'\n",
    );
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
            "{dir}|{dir}|pkg-a|{}|{}\nown-tmp\nnone\n",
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

#[test]
fn a_failing_binary_stops_its_crate_and_a_leak_fails_it() {
    let (root, world) = built("one");
    crate::write_executable(
        &world.target.join("b-lib"),
        "#!/bin/sh\necho \"exe b-lib $*\" >> \"$(dirname \"$0\")/calls\"\necho boom; exit 101\n",
    );
    crate::write_executable(
        &world.target.join("a-it"),
        "#!/bin/sh\ntouch \"$TMPDIR/l7r-leak-t160\"\nmkdir -p \"$TMPDIR/l7r-tmp/l7r-leak-t62\"\necho 'test result: ok. 1 passed'\n",
    );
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

/// ONE KIND OF TEST (477 T574; the GM 2026-12-15): no `cargo test --doc` runs - the workspace's every fence was a `text` one, and
/// the two crates read as holding a doctest ran a pass of 0 tests (`claims` 5.7 s cold, 0.4 s warm; the guard 3.3 s, 0.6 s) - and a
/// crate whose doc comment opens a block rustdoc would run is red, named at its line, with the unit-test route.
#[test]
fn a_crate_with_a_doctest_is_refused_and_no_doc_pass_runs() {
    let (root, world) = built("one");
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\n[features]\ncounters = []\n",
    )
    .unwrap();
    std::fs::write(
        root.join("rust/b/src/lib.rs"),
        "//! x\n//! ```\n//! x\n//! ```\n",
    )
    .unwrap();
    // a library whose only block is a `text` one has no doctest (feature 451 T57)
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "//! ```text\n//! x\n//! ```\n",
    )
    .unwrap();
    let done = answer(&world, "test-counters", &[], false);
    assert_eq!(done.code, 1, "{}", done.stderr);
    assert!(done.stderr.contains("test-counters FAILED on rust/b\nrust-checks: rust/b/src/lib.rs:2 opens a ``` block in a doc comment, a doctest the checks never run (477 T574: tests are one kind) - move its code to a #[test] in the crate's tests, or open the block ```text where it is not code"), "{}", done.stderr);
    assert!(!done.stderr.contains("FAILED on rust/a"), "{}", done.stderr);
    assert!(!calls(&world).iter().any(|c| c.contains("--doc")));
    // a run no build preceded (`check`'s test) refuses it the same, cargo unasked; the fence named as written
    std::fs::write(
        root.join("rust/b/src/lib.rs"),
        "/// ~~~~rust\n/// x\n/// ~~~~\npub fn f() {}\n",
    )
    .unwrap();
    let before = calls(&world).len();
    let unbuilt = check(&world, "test", &root.join("rust/b/Cargo.toml"), false);
    assert_eq!(unbuilt.code, 1);
    assert!(
        unbuilt
            .stderr
            .starts_with("rust-checks: rust/b/src/lib.rs:1 opens a ~~~~rust block"),
        "{}",
        unbuilt.stderr
    );
    assert_eq!(calls(&world).len(), before);
    // a library whose only block is `text`, a crate with no library, and an indented block, which is no fence
    assert!(super::super::doctest::found(&root.join("rust/a/Cargo.toml"), root.path()).is_none());
    std::fs::remove_file(root.join("rust/b/src/lib.rs")).unwrap();
    assert!(super::super::doctest::found(&root.join("rust/b/Cargo.toml"), root.path()).is_none());
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "//! a\n//!\n//!     let x = 1;\n",
    )
    .unwrap();
    assert!(super::super::doctest::found(&root.join("rust/a/Cargo.toml"), root.path()).is_none());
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
