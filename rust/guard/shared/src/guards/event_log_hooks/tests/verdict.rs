//! A returned agent's reply read for its verdict (`verdict_of`): the lead's word, a counted reply's findings, a failing
//! `VERDICT:` line (477 T93) and a failing unit (477 T98); moved out of `tests.rs` for file-scale by 477 T98.

use super::super::verdict_of;

#[test]
fn a_reply_is_read_for_its_verdict() {
    for (text, want) in [
        ("plan-verdict: recorded PASS for x", "PASS"),
        ("  VERDICT: needs-work\n", "NEEDS-WORK"),
        ("The plan is CLEAR.", "CLEAR"),
        ("impl-drift: 3 findings in all", "findings"),
        ("nothing to act on here", "clean"),
        ("COVERAGE 0; TRUTH 0", "clean"),
        ("COVERAGE 0; TRUTH 2", "findings"),
        ("units\nquote-check: x - READ 0 findings; ok", "clean"),
        ("units\nquote-check: x - READ 2 findings; ok", "findings"),
        ("the bundle was empty", "empty bundle"),
        ("words", ""),
    ] {
        assert_eq!(verdict_of(text), want, "{text}");
    }
}

/// 477 T93: a message-check reply's `VERDICT: FAIL` was read as the `FIDELITY: PASS` before it, and a reply judging several units
/// took its first unit's line - six 2026-12-06 rows would have been written PASS where the agent failed the message.
#[test]
fn a_failing_verdict_line_is_read_over_any_pass_before_it() {
    for (text, want) in [
        (
            "KEY k\nFIDELITY: PASS - ok\nBREVITY: FAIL - cut\nVERDICT: FAIL\nOVER-BUDGET: n/a",
            "FAIL",
        ),
        (
            "KEY a\nVERDICT: PASS\n\nKEY b\nVERDICT: FAIL\n\nKEY c\nVERDICT: PASS",
            "FAIL",
        ),
        (
            "KEY a\nVERDICT: PASS\n\nKEY b\nVERDICT: NEEDS-WORK\nVERDICT: FAIL",
            "NEEDS-WORK",
        ),
        (
            "KEY a\nFIDELITY: PASS\nVERDICT: PASS\nKEY b\nVERDICT: pass",
            "PASS",
        ),
    ] {
        assert_eq!(verdict_of(text), want, "{text}");
    }
}

/// 477 T98: a message-check reply with no `VERDICT:` line was read by its first verdict word or its first line's numbers - 11 units'
/// `BREVITY: FAIL` under a lead's `FIDELITY: PASS` read PASS, a quoted `BLOCKED:` refusal over 14 passing units read BLOCKED, and
/// 13 passing key lines read `findings` from the "13" in the first line (replies a53523e2f6efc2e7d, a4beff929301454d7,
/// a86b8c8350a9b5e20, cut to their unit lines). Any unit's FAIL reads FAIL, whatever line comes first.
#[test]
fn a_reply_with_any_failing_unit_reads_fail() {
    for (text, want) in [
        (
            "Eleven of the 13 units fail on BREVITY. All 13 pass on FIDELITY.\n\n\
             **Code refusals** (`128dbdc56a2276e4`)\n\
             - FIDELITY: PASS. Each names what was refused.\n\
             - BREVITY: FAIL. Cut \"(461 plan D13)\":\n  - Before: `BLOCKED: <path> - x (461 plan D13).`\n\n\
             **No-reason refusals** (`613893debb790adc`)\n- FIDELITY: PASS. ok\n- BREVITY: PASS. Nothing here.\n\n\
             128dbdc56a2276e4 FAIL\n613893debb790adc PASS\n",
            "FAIL",
        ),
        (
            "All 14 units pass on both FIDELITY and BREVITY.\n\n\
             - `BLOCKED: <TOKEN> with no reason given` says what was refused.\n\n\
             KEY 190f3cfbaaccbffc (CONTEXT_OK): FIDELITY PASS, BREVITY PASS\n\
             KEY 652a9a5cf6df9eda (MAIN_TREE_OK): FIDELITY PASS, BREVITY PASS\n",
            "PASS",
        ),
        (
            "All 13 units pass both FIDELITY and BREVITY. I read only the bundle.\n\n\
             - **10349d1df6f49bd5:** It says what was refused. Nothing can go.\n\n\
             10349d1df6f49bd5 PASS\n16d30fdb32a7a76d PASS\n",
            "PASS",
        ),
        (
            "Both pass FIDELITY.\n\nKEY 190f3cfbaaccbffc: FIDELITY PASS, BREVITY PASS\n\
             KEY 652a9a5cf6df9eda: FIDELITY PASS, BREVITY FAIL - cut \"now\"\n",
            "FAIL",
        ),
        // a VERDICT: PASS line does not outrank a unit's FAIL
        ("KEY a\nVERDICT: PASS\n- **BREVITY:** FAIL - cut it\n", "FAIL"),
    ] {
        assert_eq!(verdict_of(text), want, "{text}");
    }
}
