// One whole test run over a real `cargo`-shaped script, a real binary and real `git` (491 D4). No description stands in for it: the
// subject is what a started program is given - its directory, its words, its environment - and what is read back of it, which the
// module's other tests take from functions.

use super::*;

// Cargo's JSON names one binary, `exe` beside the script; the binary writes where it ran and what git then reads of its environment.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_run_starts_cargo_and_the_binary_it_built_and_keeps_the_green() {
    let (root, ..) = two_crates();
    fakes::git(&root, &["init", "-q"]);
    fakes::commit(&root, "base");
    let world = world_with(
        &root,
        r#"case "$1 $2" in
  "test --no-run") echo '{"executable":"'"$(dirname "$0")"'/exe","target":{"kind":["lib"],"name":"a"}}';;
esac
exit 0"#,
    );
    crate::write_executable(
        &world.target.join("exe"),
        &format!(
            "#!/bin/sh\n{SHELL_NAMES}echo \"$PWD|$CARGO_MANIFEST_DIR|$(git config core.fsync)|$*\" >> \"$(dirname \"$0\")/ran\"\necho 'test result: ok. 7 passed'\n"
        ),
    );
    let run = || answer(&world, "test", &["rust/a".to_owned()], false);
    let done = run();
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done
        .stdout
        .contains("test on rust/a: test result: ok. 7 passed"));
    let dir = root.join("rust/a").display().to_string();
    let ran = || std::fs::read_to_string(world.target.join("ran")).unwrap();
    let once = format!("{dir}|{dir}|none|-Z unstable-options --report-time\n");
    assert_eq!(ran(), once);
    assert!(calls(&world).iter().any(|c| c.starts_with("test --no-run")));
    // nothing moved: the green is kept, and the binary is not run again
    assert!(run().stdout.contains("test unchanged on rust/a"));
    assert_eq!(ran(), once);
}
