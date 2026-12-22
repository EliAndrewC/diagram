// 477 T71, RED FIRST: on 2026-12-07 the session's notes under four 479 closing halves' blocks (T09, T15, T10, T13) asked their
// builders to "prove 100% coverage", against the GM's ruling of 2026-11-26 that a builder runs none, and one builder spent its run on
// it. A note after the block's REPORT line that asks for a coverage run is refused; the block itself, a note that names coverage
// without asking it, and a batch gate's coverage repair pass. Before it every refusal below passed.

use super::super::coverage::{asked, Asked};
use super::super::{decide, dispatched, refusal, Said};
use super::{call, layout_world, marker, pool, said, T271};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

// The block as `make builder-brief` prints it for `kind`, its own CHECKS line naming `make crate-checks`, `repair` its REPAIR line
// (empty for none), then the session's `notes`.
fn block(kind: &str, repair: &str, notes: &str) -> String {
    format!(
        "{}\nBlocks: none\nTree (held for T334): {T271} - work ONLY there.\n{repair}STOP POINT ({kind}): red-first.\nCHECKS, first tier only: `make builder-checks CRATE=\"x\"`; closing-checks, static, hooks-test, coverage: the landing tier's (a batch gate's coverage repair: `make crate-checks`).\nHAND IN last, the checks clean.\nREPORT to <git common dir>/l7r-reports/451-T334.md as the format says.\n{notes}",
        marker(kind, 1, "T334", T271).line()
    )
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_note_under_the_block_that_asks_a_coverage_run_is_refused() {
    for kind in ["fix", "build-half", "closing-half"] {
        for note in [
            "From your compacted summary: prove 100% coverage of the new module before you hand in.",
            "Then run `make crate-checks CRATE=rust/guard` and mend what it shows.",
            "Tests first. Run make coverage CRATE=rust/gate/crates/task.",
            "make crate-checks CRATE=rust/guard before the hand-in",
            "- `make crate-checks CRATE=rust/guard`, then the hand-in",
            "Check the line coverage of each new file; reach 100% on every one.",
        ] {
            let (got, want) = (
                said(&block(kind, "", note)),
                Said::CoverageAsk(marker(kind, 1, "T334", T271), note.to_owned()),
            );
            assert_eq!(got, want, "{note}");
        }
    }
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn the_block_a_mention_and_a_coverage_repair_pass() {
    for notes in [
        // the block alone, whose CHECKS line names coverage and `make crate-checks`
        "",
        // this task's own brief's notes: a mention, no ask
        "From the coordinator: the block's own CHECKS line names `make crate-checks` for a coverage repair. The guard must read only the text after the block's REPORT line (the session's own notes) and never refuse the block itself.",
        // a note that says no coverage, and one of other work
        "Run the first tier only; do not run make crate-checks.",
        "Coverage is the landing tier's; run make builder-checks and hand in.",
        "Never run coverage here.",
        "Add a test for each new branch.",
    ] {
        assert_eq!(said(&block("fix", "", notes)), Said::Pass, "{notes}");
    }
    // a mention above the block passes as one under it does; a prompt with no REPORT line is all block below its marker
    let above = format!(
        "The CHECKS line names `make crate-checks` for a coverage repair.\n{}",
        block("fix", "", "")
    );
    assert_eq!(said(&above), Said::Pass);
    let bare = format!(
        "{}\nProve 100% coverage.",
        marker("fix", 1, "T334", T271).line()
    );
    assert_eq!(said(&bare), Said::Pass);
    // a batch gate's coverage repair (its REPAIR line names a coverage red), and a fix-up whose CHECKS run crate-checks
    let ask = "Prove 100% coverage of every unreached line.";
    let repair = "REPAIR r12 (batch lane-3, fixup): RED: rust/guard coverage. Read first: x\n";
    assert_eq!(said(&block("fix", repair, ask)), Said::Pass);
    let fixup = block("fixup", "", ask).replace(
        "CHECKS, first tier only: `make builder-checks CRATE=\"x\"`",
        "CHECKS: `make crate-checks CRATE=\"x\"` - lint-fix, test, then COVERAGE",
    );
    assert_eq!(said(&fixup), Said::Pass);
    // a lint repair's REPAIR line is no coverage repair
    let lint = "REPAIR r13 (batch lane-3, fixup): RED: rust/guard lint. Read first: x\n";
    let m = marker("fix", 1, "T334", T271);
    assert_eq!(
        said(&block("fix", lint, ask)),
        Said::CoverageAsk(m, ask.to_owned())
    );
}

// 477 T75, RED FIRST: T71's rule read only the notes after the REPORT line, so an ask written above the marker still reached the
// builder. Every line outside the block - above its marker or after its REPORT line - is read; before it each refusal here passed.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_note_above_the_marker_that_asks_a_coverage_run_is_refused() {
    let m = marker("closing-half", 1, "T334", T271);
    for note in [
        "From your compacted summary: prove 100% coverage of the new module before you hand in.",
        "Then run `make crate-checks CRATE=rust/guard` and mend what it shows.",
    ] {
        let prompt = format!("{note}\n\n{}", block("closing-half", "", ""));
        assert_eq!(
            said(&prompt),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
        // a prompt with no REPORT line still has the lines above its marker
        let bare = format!("{note}\n{}", m.line());
        assert_eq!(asked(&bare), Asked::Line(note.to_owned()), "{note}");
    }
    // the escape may stand above the marker too, and a repair's block holds whatever is above it
    let ok = format!(
        "Prove 100% coverage.\nCOVERAGE_ASK_OK: the GM asked this run\n{}",
        block("fix", "", "")
    );
    assert_eq!(
        said(&ok),
        Said::CoverageOk("the GM asked this run".to_owned())
    );
    let repair = "REPAIR r12 (batch lane-3, fixup): RED: rust/guard coverage. Read first: x\n";
    let held = format!("Prove 100% coverage.\n{}", block("fix", repair, ""));
    assert_eq!(said(&held), Said::Pass);
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn the_escape_is_a_note_line_with_a_reason() {
    let ask = "Prove 100% coverage of the new module.";
    let ok = format!("{ask}\nCOVERAGE_ASK_OK=\"the GM asked this one run\"");
    assert_eq!(
        said(&block("fix", "", &ok)),
        Said::CoverageOk("the GM asked this one run".to_owned())
    );
    let m = marker("fix", 1, "T334", T271);
    for weak in [
        format!("{ask}\nCOVERAGE_ASK_OK: x"),
        format!("{ask}\nCOVERAGE_ASK_OK=\"<why>\""),
        format!("{ask} COVERAGE_ASK_OK=\"named in a sentence\""),
    ] {
        let got = said(&block("fix", "", &weak));
        assert_eq!(
            got,
            Said::CoverageAsk(m.clone(), weak.lines().next().unwrap_or("").to_owned()),
            "{weak}"
        );
    }
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn the_refusal_quotes_the_ruling_and_names_the_landing_tier() {
    assert_eq!(refusal(&Said::CoverageOk("a b c".to_owned())), None);
    let m = marker("closing-half", 1, "T334", T271);
    let (text, rule) = refusal(&Said::CoverageAsk(m, "prove 100% coverage".to_owned())).unwrap();
    assert_eq!(rule, "coverage-ask");
    for words in [
        "BLOCKED (builder-brief): a note under 451 T334's block asks its builder for a coverage run:\n  prove 100% coverage\n",
        "A builder runs no coverage (the GM: \"Our goal is to maximize task throughput.\");\nthe landing tier measures it and its failures go to the batch's fix-up.\n\nDrop the line from the notes. Batch-gate coverage repair: make builder-brief T=T334 F=451 KIND=fix REPAIR=<r<n>>",
        "COVERAGE_ASK_OK: <reason, two words or more>",
    ] {
        assert!(text.contains(words), "{text}");
    }
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn notes_are_read_only_under_a_marker_s_report_line() {
    assert_eq!(
        asked("Prove 100% coverage.\nREPORT to x\nProve 100% coverage."),
        Asked::No
    );
    // an escaped note is still held to the builder's own type
    let ok = block(
        "fix",
        "",
        "Prove 100% coverage.\nCOVERAGE_ASK_OK: the GM asked this run",
    );
    let m = marker("fix", 1, "T334", T271);
    assert_eq!(
        dispatched(&call("claude", &ok), &pool()),
        Said::Type(m, "claude".to_owned())
    );
}

// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn the_guard_refuses_the_note_and_records_its_escape() {
    l7r_base::log::quiet();
    let dir = l7r_base::tempdir::TempDir::new("builder-brief-coverage");
    let (main, _, tree) = layout_world(&dir);
    let mut good = marker("fix", 1, "T334", T271);
    good.tree = tree;
    let run = |notes: &str| {
        let prompt = format!("{}\nREPORT to x.md\n{notes}", good.line());
        let input = call("builder", &prompt);
        let mut s = Session::from_input(&input);
        s.main_seam = Some(main.to_string_lossy().into_owned());
        decide(
            &Event {
                name: "PreToolUse".to_owned(),
                input,
            },
            &s,
        )
    };
    let asked = "Prove 100% coverage.";
    assert!(
        matches!(&run(asked)[..], [Answer::Refuse(t)] if t.contains("asks its builder for a coverage run"))
    );
    assert!(run(&format!("{asked}\nCOVERAGE_ASK_OK: the GM asked this run")).is_empty());
}

// 477 T94, RED FIRST: two notes that ask no coverage run were refused on 2026-12-07 - 479 T33's re-brief naming a check
// (`check-process-coverage`, whose `coverage` read as the word and whose sentence held `check`), and 477 T94's own first send,
// whose note told what the guard refuses ("which refuses a note ... that asks the builder to run coverage"). Both pass now; the
// genuine asks beside them, an ask before a refusal named in its sentence and the `cover-run` step, are still refused.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_named_check_and_a_told_refusal_pass_and_a_genuine_ask_does_not() {
    for notes in [
        "Its siblings, check-process-coverage and check-process-idents, say nothing to check there.",
        "From the coordinator: the guard is the one 477 T71 and T75 built (e8166c3161, d3537d832e), which refuses a note in a builder brief that asks the builder to run coverage. It has misfired twice today:\n- on the task line's case, a check named check-process-coverage;\n- on this very brief's first send, where a note describing the guard's own true refusals was refused.\nMake both of those red-first cases. Every genuine ask that the guard refuses today must still be refused.",
        "A note that asks its builder to prove 100% coverage was refused at 09:12.",
        "Keep `coverage_ask` and `llvm_coverage_report` as they are.",
    ] {
        assert_eq!(said(&block("fix", "", notes)), Said::Pass, "{notes}");
    }
    let m = marker("fix", 1, "T334", T271);
    for note in [
        "Prove 100% coverage: the batch gate refuses anything under it.",
        "Run the cover-run step for rust/guard before the hand-in.",
        "Check coverage of check-process-coverage's new branch.",
    ] {
        assert_eq!(
            said(&block("fix", "", note)),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
    }
}

// 477 T97, RED FIRST: T94's told-refusal cut took a third-person ask to a builder ("asks the builder to") as a told refusal on its
// own, so a genuine ask written as a report passed. The third-person form now cuts a sentence only where it also names a refusal
// (`refuses`, `refused`); T94's notes above still pass.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn a_third_person_ask_with_no_refusal_named_is_refused() {
    let m = marker("fix", 1, "T334", T271);
    for note in [
        "The GM asks the builder to run coverage before the hand-in.",
        "The coordinator asked its builder to prove 100% coverage of the new module.",
    ] {
        assert_eq!(
            said(&block("fix", "", note)),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
    }
}

// 477 T107, RED FIRST: T94's cut read a sentence only up to its first refusal named, so an ask in a later clause of the same
// sentence passed ("The batch gate refuses anything under 100%, so prove 100% coverage." kept "The batch gate " alone) - a
// genuine ask the guard refused before T94. A clause opened after the refusal (`, so`, `, then`, `: therefore` ...) is judged
// too; the told refusals of T94 and T97 above, whose ask is the refusal's own object, still pass.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn an_ask_in_a_clause_after_a_refusal_named_is_refused() {
    let m = marker("fix", 1, "T334", T271);
    for note in [
        "The batch gate refuses anything under 100%, so prove 100% coverage.",
        "The landing refused the batch - then run `make crate-checks` on rust/guard.",
        "The gate refuses a gap, and so the builder must reach 100% coverage.",
        "The gate refused it, so run coverage again, then hand in once it refuses nothing.",
    ] {
        assert_eq!(
            said(&block("fix", "", note)),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
    }
    for notes in [
        "The guard refuses a note that asks the builder to run coverage, so word the notes with care.",
        "The gate refuses a gap, so no coverage run is owed here.",
        "This guard refuses a note, one that asks the builder to prove 100% coverage.",
    ] {
        assert_eq!(said(&block("fix", "", notes)), Said::Pass, "{notes}");
    }
}

// 477 T116, RED FIRST: T97 kept T94's third-person cut wherever a refusal is named, so a third-person ask told as the sentence's
// own (`The GM asks the builder to run coverage, or the gate refuses it`) was cut at its ask and passed. The cut now stands only
// where the ask is a relative clause telling of a note (`a note that asks the builder to`, `a note asking its builder to`). Both
// orders of ask and refusal in one sentence are pinned here, held and passing, beside T94's, T97's and T107's cases above.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn both_orders_of_ask_and_refusal_in_one_sentence() {
    let m = marker("fix", 1, "T334", T271);
    for note in [
        // the ask first, a refusal after it
        "The GM asks the builder to run coverage, or the gate refuses it.",
        "The GM asks the builder to run coverage or the gate refuses it.",
        "The coordinator asked its builder to prove 100% coverage, since the batch gate refuses gaps.",
        "Prove 100% coverage: the batch gate refuses anything under it.",
        // the refusal first, an ask after it
        "The batch gate refuses anything under 100%, so prove 100% coverage.",
        "The gate refuses a gap, so the GM asks the builder to run coverage.",
        "The gate refused it, so the GM asks the builder to run coverage, or it refuses again.",
    ] {
        assert_eq!(
            said(&block("fix", "", note)),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
    }
    for notes in [
        // a told ask first, its refusal after it
        "A note that asks its builder to prove 100% coverage was refused at 09:12.",
        "A note asking the builder to run coverage was refused.",
        "The note which asked the builder to run coverage is what this guard refuses.",
        // the refusal first, its told ask after it
        "The guard refuses a note that asks the builder to run coverage.",
        "This guard refuses a note, one that asks the builder to prove 100% coverage.",
    ] {
        assert_eq!(said(&block("fix", "", notes)), Said::Pass, "{notes}");
    }
}

// 477 T131, RED FIRST (the tier review of lane-281, finding f356): T107 opened a later clause only at a comma, colon or spaced dash
// followed by a connective word, so an ask after a colon or a spaced dash alone, or after a bare `and`, passed - asks the guard
// refused before T94. A colon or spaced dash alone opens the clause now, and so does `and` where no told ask to a builder stands
// before it; a told ask in the later clause is still cut, and a bare comma still opens nothing.
// Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
#[test]
fn an_ask_after_a_colon_a_spaced_dash_or_and_is_refused() {
    let m = marker("fix", 1, "T334", T271);
    for note in [
        "The gate refuses anything under 100%: prove 100% coverage.",
        "The gate refuses anything under 100% - prove 100% coverage.",
        "The gate refuses anything under 100% and the builder must prove 100% coverage.",
    ] {
        assert_eq!(
            said(&block("fix", "", note)),
            Said::CoverageAsk(m.clone(), note.to_owned()),
            "{note}"
        );
    }
    for notes in [
        "The guard refuses one form: a note that asks the builder to run coverage.",
        "The guard refuses one form - a note asking its builder to prove 100% coverage.",
        "The guard refuses a gap and a note that asks the builder to run coverage.",
        "The guard refuses a note that asks the builder to check and prove coverage.",
        "The gate refuses a gap: no coverage run is owed here.",
        "This guard refuses a note, one that asks the builder to prove 100% coverage.",
        "The gate refuses 451:T334 - see its log.",
    ] {
        assert_eq!(said(&block("fix", "", notes)), Said::Pass, "{notes}");
    }
}
