// A returned agent's reply read for its verdict (`verdict_of`): the lead's word, a counted reply's findings, a failing `VERDICT:` line
// and a failing unit.

use super::super::verdict_of;

// Asserts HOOK_EVENTS_LOGGED.line_fields.
#[test]
fn a_reply_is_read_for_its_verdict() {
    for (text, want) in [
        ("plan-verdict: recorded PASS for x", "PASS"),
        ("  VERDICT: needs-work\n", "NEEDS-WORK"),
        ("The plan is CLEAR.", "CLEAR"),
        ("The spec is FAITHFUL.", "FAITHFUL"),
        ("Verdict: **NOT** FAITHFUL.", "NOT FAITHFUL"),
        ("impl-drift: 3 findings in all", "findings"),
        ("nothing to act on here", "clean"),
        ("COVERAGE 0; TRUTH 0", "clean"),
        ("COVERAGE 0; TRUTH 2", "findings"),
        ("units\nquote-check: x - READ 0 findings; ok", "clean"),
        ("units\nquote-check: x - READ 2 findings; ok", "findings"),
        ("the bundle was empty", "empty bundle"),
        (
            "**NOT REVIEWED: wrong agent.** This is no verdict on T59, neither `FAITHFUL` nor `CHANGES REQUIRED`.",
            "no verdict",
        ),
        ("No verdict: 2 findings of round 1 stand", "no verdict"),
        ("words", ""),
    ] {
        assert_eq!(verdict_of(text), want, "{text}");
    }
}

// A message-check reply says `FIDELITY: PASS` before its `VERDICT: FAIL`, and a reply judging several units opens with its first unit's
// line: read by the first word, either would be written PASS where the agent failed the message.
// Asserts HOOK_EVENTS_LOGGED.line_fields.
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

// A message-check reply can have no `VERDICT:` line. Read by its first verdict word or its first line's numbers, a unit's `BREVITY:
// FAIL` under a lead's `FIDELITY: PASS` is taken for PASS, a quoted `BLOCKED:` refusal over passing units for BLOCKED, and passing units
// counted in the first line for findings. Any unit's FAIL reads FAIL, whatever line comes first.
// Asserts HOOK_EVENTS_LOGGED.line_fields.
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

// A check's reply quotes the words it judges, so a verdict word in it says nothing of what it found: its counts do. Read by the first
// verdict word, a process-format reply with four findings that quotes FAITHFUL is logged FAITHFUL, and its ledger row says `nothing`.
// Asserts HOOK_EVENTS_LOGGED.line_fields.
#[test]
fn a_counted_reply_is_read_by_its_counts() {
    for (text, want) in [
        (
            "BUNDLE: /tmp/b\nprocess-format: SPEC_REVIEWED - 4 finding(s)\nWORDS: \"a FAITHFUL spec\"\nVERDICT: FAIL",
            "findings",
        ),
        (
            "BUNDLE: /tmp/b\n\nprocess-format: SPEC_REVIEWED - 0 finding(s)\nold rule: \"BLOCKED until CLEAR\" - KEPT",
            "clean",
        ),
        (
            "process-drift: 6 claims - IN-STEP 5, DRIFTED 1\nVERDICT k IN-STEP - the CLEAR is asked",
            "findings",
        ),
        ("**process-drift: 3 claims - IN-STEP 3**\nVERDICT k IN-STEP - CLEAR", "clean"),
        (
            "impl-drift: 4 claims - IN-STEP 4, DRIFTED 0, CANNOT-TELL 0; UNCLAIMED 1",
            "findings",
        ),
        // the label FAITHFUL is itself a verdict word
        ("translation-check: pairs 4: FAITHFUL 3, LOOSE 0, WRONG 1, CANNOT-TELL 0", "findings"),
        ("translation-check: 0147-rice - pairs 2: 2 FAITHFUL, 0 LOOSE, 0 WRONG", "clean"),
        ("intro-check: 0470 0471 - questions 2: NEEDS-INTRO 0, INTRO-OK 2, INTRO-FIX 0", "clean"),
        (
            "record-format: 33 of 33 words ruled on - 0 VOCABULARY, 0 SESSION NOTE, 0 HISTORY",
            "clean",
        ),
        // a label the reader does not know is a finding
        ("source-applicability: 1 key - 0 APPLICABLE, 1 APPLICABLE-WITH-LIMITS", "findings"),
        // a finding told in words after counts of 0, or written out as an EDIT, and a bundle that was missing
        ("source-reader: 3 claims - 3 READ, 0 CONTRADICTED. One wording to fix", "findings"),
        ("source-reader: 2 claims - 2 READ, 0 CONTRADICTED\n\nEDIT research/a.html\nOLD: x", "findings"),
        ("source-reader: 0 claims read - 0 READ. The bundle is missing", "findings"),
        // words that say there is none
        ("source-reader: 2 owed notes - 2 READ, 0 NOT-FOUND; nothing to act on", "clean"),
        ("quote-check: 1 note - properly used; 0 findings", "clean"),
        // several units: any one's finding
        (
            "modal-form: A - 0 findings\nPASS\nmodal-form: B - 2 findings (2 FIX, 0 NOTE)",
            "findings",
        ),
        // an opening with no count is no summary, and another check's counts further down are only quoted
        ("intro-check: 0512\nnothing to act on", "clean"),
        ("CHANGES REQUIRED\na\nb\nprocess-drift: 1 claims - IN-STEP 1", "CHANGES REQUIRED"),
        ("process-drift: 1 claims - IN-STEP 1\nimpl-drift: 2 claims - DRIFTED 2", "clean"),
        // the counts as the three agents' own instructions give them, with no check named
        ("pairs 2: FAITHFUL 2, LOOSE 0, WRONG 0, CANNOT-TELL 0\n\n- Both hold.", "clean"),
        ("pairs 15: FAITHFUL 13, LOOSE 2, WRONG 0, CANNOT-TELL 0", "findings"),
        ("questions 4: NO-INTRO-NEEDED 4, NEEDS-INTRO 0, INTRO-OK 0, INTRO-FIX 0", "clean"),
        ("questions 2: NO-INTRO-NEEDED 1, NEEDS-INTRO 1, INTRO-OK 0, INTRO-FIX 0", "findings"),
        ("rules judged 40, FAIL 0, NOTE 0", "clean"),
        ("**rules judged 40, FAIL 0, NOTE 0; merge: LOST 0**", "clean"),
        ("rules judged 40, FAIL 0, NOTE 2", "findings"),
        ("rules judged 40, FAIL 0, NOTE 0; merge: LOST 1", "findings"),
    ] {
        assert_eq!(verdict_of(text), want, "{text}");
    }
}
