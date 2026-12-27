use super::alike;

// `builder-steps` in check-3925: a file that `develop` had too long as well, by 57 bytes less.
const BATCH: &str = "== make check-tier builder-steps ==
check-builder-steps: \"read: docs/instructions/builder/common.md\" is 15919 bytes, and its row says 14810: every builder reads what was added
check-builder-steps: 1 problem(s) with rust/gate/crates/checks/builder-steps.json.
make: *** [Makefile:1200: builder-steps] Error 1
";

// Catches a finding `develop` has too read as the batch's, for its figures or for `make`'s own lines.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_finding_of_other_figures_is_the_same_and_make_s_own_lines_are_none() {
    let develop = BATCH
        .replace("15919", "15,862")
        .replace("make: ***", "make[1]: ***")
        .replace("builder-steps] Error", "steps] Error");
    assert!(alike(BATCH, &develop));
    // develop may have more findings than the batch
    let more = format!("{develop}check-builder-steps: \"another step\" has no row\n");
    assert!(alike(BATCH, &more));
}

// Catches a batch's own finding taken for `develop`'s, which would let the run go on to its compiles.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_finding_develop_lacks_or_an_output_with_none_is_not_alike() {
    let own = format!("{BATCH}check-builder-steps: \"another step\" has no row\n");
    assert!(!alike(&own, BATCH));
    assert!(!alike(BATCH, ""));
    // a number inside a name is part of the name
    assert!(!alike("part-10.md is long\n", "part-20.md is long\n"));
    let silent = "== make check-tier x ==\n\nmake: *** [Makefile:1: x] Error 1\n";
    assert!(!alike(silent, silent));
}
