// What a run takes of the environment of the shell that started it (502 T28, `run.rs`).

use super::*;

// 502 T28: no run takes the caller's builder counts, which turned three crates' tests of the recorded count red on 2026-12-22; its
// token pool's size stays, as the watchdog's split reads it. Each is asked by its whole name: the correctness tier's own run exports
// `L7R_BUILD_CRITICAL`, which a match on the names' opening took in (check-3650).
#[test]
fn a_run_takes_none_of_the_caller_s_builder_counts() {
    let names = [
        "L7R_BUILDERS",
        "L7R_BUILDER_POOL",
        "L7R_BUILDERS_LIGHT",
        "L7R_BUILD_TOKENS",
    ];
    let env = names.map(|k| (k.to_owned(), "15".to_owned())).into();
    let left = names.map(|k| run("printenv", &own(&[k]), &env).stdout);
    assert_eq!(left, ["", "", "", "15\n"]);
}
