// THE BRIEF'S FIRST-TIER CHECKS LINE (moved out of `builder_brief.rs` by 477 T407 under the 1,000-line bar): the line every kind
// that changes source runs - the crates, a lint repair's `BUILDER_LINT=1`, a fix's coverage-repair note - and the wait a long run
// or a plan review is given, which a fix-up's own CHECKS line takes too.

use l7r_queue::builder_queue::repairs::Repair;

// The wait for a check `scripts/gates/last-run.sh` keeps, in a brief with no plan review (494 T95).
pub(super) const CHECK_WAIT: &str =
    " Long runs: repeat `timeout 170 make ...` till it ends, not ending your turn.";

// The first tier's CHECKS line for a block of `kind` over `crates`, its review tier the builder's where `at_builder`, the repair it
// mends `fixing`; and the long run's wait every other CHECKS line that runs a check ends with.
pub(super) fn first_tier(
    kind: &str,
    at_builder: bool,
    fixing: Option<&Repair>,
    crates: &str,
) -> (String, &'static str) {
    // PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
    // TWO TIERS (451 T308; the GM 2026-11-26, docs/process/process-decisions.md "Two tiers of checking"): every kind that changes source runs
    // the first tier and no coverage - the closing half too, which ran `make crate-checks` until the GM's ruling that coverage is the
    // second tier's alone. The one builder that runs coverage is the one whose job is the repair of a batch gate red on it.
    // ...its one exception named in a fix's block alone, since a batch gate's coverage repair is briefed as a fix (461 T44: a build
    // half's block with every option given ran past the 2,000-character cap once it carried the hand-in line)
    // ...and in a repair's own brief only where a red it names is coverage (464 T86, for the cap: its REPAIR line says what it mends)
    // 489 T69 (the GM 2026-12-18): coverage is back in this line's list of the landing tier's checks - 477 T678 had `make
    // builder-checks` cover the builder's crates on a misreading of his words, and that step is off by default again
    let covers = fixing.is_none_or(|r| r.units.iter().any(|u| u.contains("cover")));
    let repair = if kind == "fix" && covers {
        " (a batch gate's coverage repair: `make crate-checks`)"
    } else {
        ""
    };
    // 464 T153: lint is NOT the builder's - BUILDER_LINT=1 is named only on a lint-repair brief, whose REPAIR line names a lint red
    // (464 T123's default reversed). The GM for feature 462 (request.md): "any amount of time that we spend fixing lint errors in the
    // builders affects our task throughput ..."; 2026-11-30: "every time we do linting in the builders it ends up being a bad idea".
    // The correctness tier reports a lint red without ejecting it (lane's snapshot::REPORTED) and the develop-to-main batch's one
    // fix-up mends it; docs/process/audits/check-tier-checks.md (the why stays here, not in the line: the block sits at its 2,000-character cap)
    let lint = if fixing.is_some_and(|r| r.units.iter().any(|u| u.ends_with(" lint"))) {
        "BUILDER_LINT=1 "
    } else {
        ""
    };
    // 464 T86: the wait a check run is given, in both CHECKS lines that run one. A subagent's foreground Bash call is moved to the
    // background at 180 s whatever its timeout (93 moves in 400 transcripts on 2026-11-29, all at 180 s, 79 asked 600000 ms), so a
    // long run is waited on in 170 s blocks repeated, as builder_stop_hooks's background rule (464 T83) tells a held builder
    // 494 T95: a check the last-run stand-in keeps is waited on by itself, `timeout 170 make ...` again: never moved, so never cut
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.";
    // 477 T407: where a plan review stands (a fix or closing half at review-tier builder), its reply is waited on by `make wait-reply
    // FORM=plan-review`, which ends as it lands - over 151 plan reviews to 2026-12-12, 48 fixed sleeps (`timeout 160 tail -f
    // /dev/null`, `sleep 150`) outlasted the reply, 4,636 s idle; the line kept short for the block's cap, common.md saying it whole
    let reviewed = at_builder && matches!(kind, "fix" | "closing-half");
    let first_wait = if reviewed {
        " Long runs, repeated till they end: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review`; no sleep, no turn end."
    } else {
        CHECK_WAIT
    };
    // 500 T18 (the GM 2026-12-21): a light tree runs `make guard-messages SUITE=` as a Rust tree does, its suite on develop's kept
    // guard (tests/hooks/guard-shim.sh), so its line is the same; 500 T09 had left it out there, when that run built a guard and went red
    let first_tier = format!("CHECKS, first tier only: `{lint}make builder-checks CRATE=\"{crates}\"` and `make guard-messages SUITE=<guard changed>`; closing-checks, static, hooks-test, coverage: the landing tier's{repair}.{first_wait}");
    (first_tier, wait)
}
