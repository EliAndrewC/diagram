// What a run takes of the environment of the shell that started it (`run.rs`).

use super::*;

// No run takes the caller's builder counts, which would turn the tests that read the recorded count red; its token pool's size
// stays, as the watchdog's split reads it. Each is asked by its whole name: the correctness tier's own run exports
// `L7R_BUILD_CRITICAL`, which a match on the names' opening would take in.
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
