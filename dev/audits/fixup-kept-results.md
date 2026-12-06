---
kind: adopted
title: a check passed at a batch's red attempt stays passed across a lint or format fix-up
for: a batch red only in lint and format reds has its fix-up's attempt keep the crate checks' tests and coverage, and the guard suites (468 T24), that passed at the red attempt, not run again, each said "kept across fix-up <sha>" and no green kept for the fixed code, so the next landing's gate runs them (468 T19)
measured: unmeasured
first-audit: the first ten fix-ups whose reds were all lint or format - for each, the fix-up attempt's wall seconds beside the fix-up attempts before 468 T19 (median 49 s, the forty-sixth entry's measurement, lane-54 to lane-69), the crates kept across it, and whether the next landing's gate went red in a kept crate's test or coverage
measurement: none of the keep itself: none has run. What prices it (2026-12-01, a read agent over the run log and the lane-54 to lane-69 attempt logs, specs/449-rust-codebase/port-talk-gm-goal.md's forty-sixth entry): 8 of the 12 batches landed 06:20-14:20Z needed a fix-up, mostly for lint; a fix-up's attempt already reuses every crate the fix did not touch by its kept key (lane-69-2: 32 crates' lint kept, 3 re-linted), so what this saves is the touched crates' test and coverage runs alone
command: make rust-test CRATE=rust/gate/crates/rustc ONLY="across::"; make rust-test CRATE=rust/gate/crates/lane ONLY="a_fix_up_keeps a_lint_only_fix_up a_coverage_fix_up"
falsifier: a test or coverage red reaching main that a kept-across result hid - the next landing's gate red in a crate a fix-up kept, on a test the lint fix broke; or fix-up attempts no faster than before (the kept crates' runs were not what the attempt waited on)
threshold: one such red in the first ten keeps reopens the lint row (GUESS); no faster in the median over those ten reopens the whole table (GUESS)
cost: a lint fix that breaks a test or leaves a line no test reaches lands on main red there until the next landing's gate re-runs it (its key was never kept green); one small file of attempt marks a crate and check in the clone's .git/rust-checks/
last-audited: never
cadence-days: 30
covers: KEEPS
covers: HOOKS_ATTEMPT_KEEP
covers: KEEP
---

468 T19 (`rust/gate/crates/lane/src/runner/run/fixup/across.rs`, `rust/gate/crates/rustc/src/rustc/across.rs`). The GM, 2026-12-01:
"if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't think it's
necessary to rerun the unit tests, because the risk of a test failing because of a lint error is very small, and even in the worst
case where it happens, and then a failing test ends up on main, that will be caught during the next landing."

THE CLASS TABLE, `KEEPS` and `REVIEW` (a GUESS table; nothing measured stands behind any row - the GM's judgment of the risk is the
whole ground of the lint, format, test and coverage rows; the review row's is the escalation check's cut of 2026-12-06, which left it
to the tooling rather than the GM, the precedent of 468 T23's test and coverage rows, which it keeps exactly as, and the next landing's
gate, which runs every crate over the fixed code):

| red the fix-up answers | passed checks it keeps | re-run as before (by their kept keys) |
|---|---|---|
| a crate's `lint` | `test`, `test-counters`, `cover`, `hooks` (each guard suite green at the red attempt, 468 T24) | lint, format, dead, the suites not green there, the rest of `make done` |
| a crate's `format` | `test`, `test-counters`, `cover`, `hooks` | the same |
| a test red (`<dir> test`, `<file> test`) | `test`, `test-counters`, `cover` in the crates the fix-up's commit does not touch (468 T23, `untouched`) | the touched crates' checks, and the rest as for lint |
| a coverage red (a gap `<file> cover-run`, a failed run `<dir> cover-run`) | the same (468 T23) | the same |
| a tier review's finding of class `edge`, `redo`, `scope` or `prose` (`review <f> <class>`, 468 T253, the row `REVIEW` beside `KEEPS`) | `test`, `test-counters`, `cover` in the crates the fix-up's commit does not touch, as the test and coverage rows | the same |
| a build red, a first-pass row, a guard message, a review finding of class `interface` or of a class not in the table | nothing | everything |

A fix-up keeps what every class of its reds keeps; one red of no class keeps nothing; one test or coverage red among them limits the
keep to the untouched crates. A crate is TOUCHED where the fix-up's commit (`git diff-tree` against its parent) changes one of its own
inputs as the correctness tier reads them (`rustc/changed.rs`'s `owns`: a file its directory holds most nearly, a workspace manifest,
a declared read, a file compiled in); a commit git cannot read keeps nothing. WHY 468 T23: T19's task line, "a fix-up that changes
code to answer a test or coverage red re-runs those units in its crates" - in its crates, not in every crate. PRICE (unmeasured,
2026-12-01): a coverage fix adds tests to the crates of the files the gap named, so what it saves is the test and coverage runs of
every other crate whose kept key moved with the batch - at a fix-up attempt, the crates built on the touched ones (33 of 35 build on
`rust/guard/shared`, `rustc/changed.rs`'s head); what it costs is a dependent's test that the touched crate's change breaks, red on
main until the next landing's gate re-runs it, as for lint. `hooks` (468 T24): a guard suite green at
an attempt - run green, or held at a kept key - is marked `<attempt> <key>` in `.git/hooks-test/<guard>.attempts`
(`tests/hooks/hookrun.sh`, the last 8, HOOKS_ATTEMPT_KEEP); a fix-up's attempt told to keep `hooks` holds the suite at that key, its
rendering read for the messages check, says `kept across fix-up <sha>`, and writes no hooks stamp, so the next landing's gate runs it.
A suite is no crate's, so a test or coverage red among the reds (kept only in untouched crates) keeps no suite.

WHEN it applies (the lane): only the attempt that is the fix-up's own - its commit not dropped, the set it was asked over, and the
same main beneath (the merge base of the batch as carried with `origin/main`, against the tree's). A halving's set, a cut, a
re-carry onto a moved main keep nothing: what is kept is only what the fix itself could have changed. `KEEP` (8, a GUESS): the
attempts a crate's check keeps marked; a batch's attempts before its one fix-up are few.

Weighed and not built: computing the red attempt's own key over the pre-fix tree and standing on it (the code views a key reads
come from the work tree, so the old key cannot be rebuilt without the old files); keeping the fixed code's key green (the next
landing's gate would then never re-run it, the backstop gone).
