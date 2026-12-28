// The brief's first-tier CHECKS line: the line every kind that changes source runs - the crates, a lint repair's `BUILDER_LINT=1`,
// a fix's coverage-repair note - and the waits for a long run or a plan review, of which a fix-up's own CHECKS line takes one for a
// long run.

use l7r_queue::builder_queue::repairs::Repair;

// The wait for a check `scripts/gates/last-run.sh` keeps, in a brief with no plan review.
pub(super) const CHECK_WAIT: &str =
    " Long runs: repeat `timeout 170 make ...` till it ends, not ending your turn.";

// The first tier's CHECKS line for a block of `kind` over `crates` in a tree that is `light` or not, its review tier the builder's
// where `at_builder`, the repair it mends `fixing`; and the wait for a run the last-run stand-in does not keep, which a lint-only fix-up's CHECKS line ends with.
pub(super) fn first_tier(
    (kind, light): (&str, bool),
    at_builder: bool,
    fixing: Option<&Repair>,
    crates: &str,
) -> (String, &'static str) {
    // PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
    // TWO TIERS (docs/process/process-decisions.md, "Two tiers of checking"): every kind that changes source, the closing half too,
    // runs the first tier and no coverage, which is the landing tier's alone. The one builder that runs coverage is the one whose
    // job is the repair of a batch gate red on it. In this line that exception is named for a fix alone, since such a repair is
    // briefed as a fix (a fix-up has a CHECKS line of its own, `repair_lines::fixup_checks`), and in a repair's own brief only
    // where a red it names is coverage: both keep the block under its 2,000-character cap. A light tree's line leaves it out:
    // `make crate-checks` compiles, so it is refused there.
    let covers = fixing.is_none_or(|r| r.units.iter().any(|u| u.contains("cover")));
    let repair = if kind == "fix" && covers && !light {
        " (a batch gate's coverage repair: `make crate-checks`)"
    } else {
        ""
    };
    // `common.md` says whole what the landing tier runs, so a repair's block, near its cap, leaves it out but beside that exception
    let landing = if covers {
        "; closing-checks, static, hooks-test, coverage: the landing tier's"
    } else {
        ""
    };
    // Lint is NOT the builder's, since time spent on lint errors in the builders slows every task: BUILDER_LINT=1 is named only on
    // a lint-repair brief, whose REPAIR line names a lint red. The correctness tier reports a lint red without ejecting it (lane's
    // snapshot::REPORTED) and the develop-to-main batch's one fix-up mends it (docs/process/audits/check-tier-checks.md). The
    // reason stands here and not in the line because the block sits at its cap.
    let lint = if fixing.is_some_and(|r| r.units.iter().any(|u| u.ends_with(" lint"))) {
        "BUILDER_LINT=1 "
    } else {
        ""
    };
    // The wait for a run the last-run stand-in does not keep: a subagent's foreground Bash call is moved to the background at 180 s
    // whatever its timeout, so such a run is waited on in 170 s blocks repeated, as builder_stop_hooks's background rule tells a
    // held builder. A check the stand-in keeps is waited on by itself, `timeout 170 make ...` again: never moved, so never cut.
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.";
    // PROCESS: `NO_POLLING.review_waited_by_reply`
    // Where a plan review stands (a fix or closing half at review-tier builder), its reply is waited on by `make wait-reply
    // FORM=plan-review`, which ends as the reply lands, where a fixed sleep often outlasts it by a minute or more. It is waited on
    // once, with nothing left but the hand-in: the work goes on beside the review till then. The line is
    // short for the block's cap; common.md says it whole.
    let reviewed = at_builder && matches!(kind, "fix" | "closing-half");
    let first_wait = if reviewed {
        " Long runs, repeat till done: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review` once, last; no sleep, no turn end."
    } else {
        CHECK_WAIT
    };
    // A light tree's line is the same but for that: it runs `make guard-messages SUITE=` as a Rust tree does, its suite on develop's kept guard
    // (tests/hooks/guard-shim.sh), so nothing compiles for it.
    let first_tier = format!("CHECKS, first tier only: `{lint}make builder-checks CRATE=\"{crates}\"` and `make guard-messages SUITE=<guard changed>`{landing}{repair}.{first_wait}");
    (first_tier, wait)
}
