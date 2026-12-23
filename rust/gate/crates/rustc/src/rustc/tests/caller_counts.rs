// What a run takes of the environment of the shell that started it (502 T28, `run.rs`).

use super::*;

// 502 T28: no run takes the caller's builder counts, which turned three crates' tests of the recorded count red on 2026-12-22; its
// token pool's size stays, as the watchdog's split reads it.
#[test]
fn a_run_takes_none_of_the_caller_s_builder_counts() {
    let names = [
        "L7R_BUILDERS",
        "L7R_BUILDER_POOL",
        "L7R_BUILDERS_LIGHT",
        "L7R_BUILD_TOKENS",
    ];
    let env = names.map(|k| (k.to_owned(), "15".to_owned())).into();
    let ran = run("sh", &own(&["-c", "env | grep ^L7R_BUILD | sort"]), &env);
    assert_eq!(ran.stdout.trim(), "L7R_BUILD_TOKENS=15");
}
