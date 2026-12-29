## Tests chosen by what changed (2026-08-26)

- **Weighed**: the whole suite each time, against the tests that reach the changed code, found by a tool.
- **Taken**: `selected_by_change`. The GM asked for it: `specs/503-top-level-tidy/rulings-2026-08-26.md`. The tool then taken from the
  shelf went with the Python engine; the Rust checks read each crate's inputs instead.
- **Reopens**: a red on main that the choice of checks had passed over, in more than 1 of the last 50 landed batches (a GUESS).

## A lint fix after green tests (2026-12-01, 468 T19)

- **Weighed**: every check again after any fix, against keeping what a lint fix can hardly break.
- **Taken**: `lint_fix_keeps_tests`, `own_attempt_only` and `no_green_kept`. The GM ruled it:
  `specs/503-top-level-tidy/rulings-2026-12-01.md`, RN-065. Answers RN-065 with `lint_fix_keeps_tests`.
- **Rejected**: the fixed code marked green, which would leave the next gate nothing to catch.
- **Reopens**: a test red on main hidden by a kept result, in more than 1 of the last 50 landed tasks (a GUESS).

## A fix to a test or its coverage (2026-12-01, 468 T23)

- **Weighed**: every crate again, against the crates the fix touches.
- **Taken**: `test_fix_keeps_untouched` and `other_red_keeps_nothing`. Answers RN-065 with `test_fix_keeps_untouched`.
  Answers RN-080 with `test_fix_keeps_untouched`.
- **Reopens**: a crate built on a touched one found red at the next gate, in more than 1 of the last 50 landed tasks (a GUESS).

## A fix to a review's finding (2026-12-06, 468 T253)

- **Weighed**: a review's red emptying what was kept, as a red of no listed kind does, or keeping the crates the fix does not touch. In
  four batches coverage had run again over 5, 34, 34 and 34 crates, 156 to 419 s.
- **Taken**: the second, in `test_fix_keeps_untouched`. The risk is that such a fix changes code, and even one of prose can edit a
  comment in it; so the crates it touches run again and the next gate runs all. The task's line left that risk to the GM. Its commit
  rests on their ruling of 2026-12-05 on the partial run, and no source records their being asked of this one.
- **Rejected**: an interface finding kept so too: a crate built on the changed one is untouched and yet reads the new interface.
- **Reopens**: a red at the next gate in a crate kept across a review's fix, in more than 1 of the last 50 landed tasks (a GUESS).

## The second run whole, or partial (2026-12-05, 468 T203)

- **Weighed**: the whole gate after a fix-up, as 461 had it, against what the fix-up reaches.
- **Taken**: `partial_rerun`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`. Answers RN-065 with `partial_rerun`.
  Answers RN-080 with `partial_rerun`. Answers RN-105 with `partial_rerun`. Answers RN-113 with `partial_rerun`.
- **Reopens**: the re-runs no shorter than whole ones. 468 T205 found the first batches too few to say. Over the next four, reach kept 36
  to 66 of 74 guard suites, none red later, and no crate's check that its kept green did not spare already (468 T223,
  `docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-06/468-t223-partial-rerun/results.md`).

## A moved file and the tests that read it (2026-12-07 to -09, 477 T122, T246, T251)

- **Weighed**: every test of a crate at each move of a file it declares it reads, or the tests that read those files.
- **Taken**: `tree_readers_apart`. From 2026-11-27 to 12-07, 3,488 test runs, 32,844 s, followed a build that compiled nothing
  (`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-07/477-t120-binary-key/record.md`). In the checks crate the readers
  were 75 of 407 tests, 2.69 s
  against a median of 5.47 s. A review then found a helper called from another file could hide an unlisted reader, so its callers are
  looked for in every file that sees it.
- **Reopens**: a red on main that the readers alone had passed over, in more than 1 of the last 50 landed batches (a GUESS).

## The same chosen tests asked twice (2026-12-18, 489 T61)

- **Weighed**: a green of chosen tests kept nowhere, or kept under its own words; and before a coverage run, the whole crate or nothing.
- **Rejected**: that green taken as the crate's: 451 T435's rule, that chosen tests never stand for the crate, was kept.
- **Taken**: `filtered_green_kept` and `whole_left_to_coverage`. Over 28 pairs of runs with no edit between, 13,179 s, the first would
  have saved 1,920 s and the second 165 s (489 T61's plan section, from the runs' `Phase` lines).
- **Reopens**: a test red at a landing that its builder's checks had passed over by either rule.

## Tests chosen within the changed crate (2026-12-18, 489 T70, T79, T80)

- **Weighed**: every test of a changed crate in the builder; those the change reaches, with the whole crate where a test's helper changed;
  or a changed helper followed to the tests that call it.
- **Rejected**: the whole crate at a changed helper: it saves 502 s where following saves 1,219 s, and caught no further real red.
- **Taken**: `builder_runs_reached_tests`; the GM asked for selection within a crate (489 request.md, 2026-12-18). The 1,219 s are modeled,
  of 4,193 s in 18.3 hours, and the choosing itself costs about 2.1 s a call. Of 29 builder reds whose tests were found it would have
  missed four failing tests, each already known to fail at random
  (`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-18/489-t70-own-crate-selection/results.md`).
- **Reopens**: a test red at promotion in a changed crate that its builder's checks had not run, in more than 1 of the last 50 landed
  tasks (a GUESS).

## A kept green that a fresh run contradicts (2026-12-22, 501 T60)

- **Weighed**: a key of everything a test depends on; the one green at the red's key dropped; or every kept green of the crate's tests.
- **Rejected**: the wider key, which the task had asked for: its plan section found that the test had read the machine's own processes,
  and no key made from the tree holds those.
- **Rejected**: one green dropped: the green kept by the built test binary would bring it back.
- **Taken**: `fresh_red_drops_greens`, after a green 7 hours old hid a red of `develop` and the changes under test were blamed for it.
- **Reopens**: a kept green found standing over a red that a fresh run had shown.

## Three rulings in three places, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rulings on the test tool, the lint fix and the second run kept apart, against one decision.
- **Taken**: one decision (503 request.md, 2026-12-22): each asks what a change could have altered.
- **Reopens**: the guard suites' own choice by change (`HOOK_SUITES_RUN_BY_CHANGE`) found to be the same rule when it is converted.
- **Measurements**: how the second run is set
  - `2026-12-23T17-31-51Z`: it stands at `fixup-partial` since 2026-12-05, and the lane has made 374 fix-ups

## Where five more behaviors belong (2026-12-25, 528 T53)

- **Weighed**: this decision, `CHECK_RUN_AT_LATEST_STAGE`, `GATE_RUNS_WHOLE_SUITE` and `COVERAGE_FLOOR_FULL`, for the tests a builder
  runs, a filtered green, the tests that read the tree, a fresh red and a change of comments.
- **Taken**: this one for the first four, by the same rule: each asks whether a change, or a fresh answer, could alter what a check said.
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE` for those: it says which stage runs a check, not which of its tests a change calls for. The
  change of comments is its own already, `comments_compile_nothing`, and is not said again here.
- **Rejected**: `GATE_RUNS_WHOLE_SUITE`: it forbids a subset picked by hand before the gate; these are picked by a tool.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it keeps a coverage result, for coverage's own reasons.
- **Reopens**: one of the four changed for a reason that leaves the others as they were.

## A change under `specs/` runs no test (2026-12-25, S1524)

- **Weighed**: `specs/` read like any other directory a crate declares, or left out of every declared read.
- **Rejected**: read like any other: three crates declare the whole tree, so each batch of filings alone compiled and ran them, 3.51
  minutes for check-3995, though none of their tests reads `specs/`.
- **Rejected**: the three crates' `reads` listed directory by directory: the next crate to declare `"."` would bring the fault back.
- **Taken**: `specs_pick_no_test`. The three tests that read a closed feature's file were given fixtures; one had read a path that was gone
  since the features moved, and so passed on empty text.
- **Reopens**: a red that only a test reading the live `specs/` would have caught.

## The setting for the partial run removed (2026-12-25, 503 T103)

- **Weighed**: the setting `land-tier-checks` kept with its two values, `full` and `fixup-partial`, or the one in use made the only way.
- **Taken**: the only way, in `partial_rerun`. It had stood at `fixup-partial` since 2026-12-05T18:48:33Z, set by Eli Courtwright, its
  reason "the GM 2026-12-05, Validation re-runs only what the fix-up touched (468 T203)"; six batches measured by 468 T252 kept it
  there. The GM asked that a finished setting go (503's FR-023).
- **Rejected**: `full` kept beside it, the default, which kept only what the kind of red keeps.
- **Reopens**: a red at a later gate in a crate or suite that a second run had kept.

## Promotion compiles no crate for a file its tests read (2026-12-26, S1943)

- **Weighed**: a crate built because a file its tests read had moved, or its reading tests run on the test program that stands.
- **Taken**: the second, in `tree_readers_apart`. Of the 4,640 crates promotion's builds tested in two days, 2,188 had no source of their
  own moved, and they took 27 to 31% of the compiling, at most 200 minutes a day
  (`specs/open/standalone-tasks/measurements/2026-12-26/standalone-s1934-tier-builds/results.md`).
- **Rejected**: their green kept as the crate's. The program may be behind in a crate below, and a kept green would hide that later.
- **Rejected**: `readers` named for the two programs that declare the whole tree: each has one test, so naming it runs no less.
- **Reopens**: a red at the landing's gate in a test that promotion had passed on a standing program, in more than 1 of the last 50 landed
  batches (a GUESS), or a day in which more than a tenth of such runs go red and are built after all (a GUESS; the `test-standing` lines).

## A method met beside another crate's function of its name (2026-12-28, S2225)

- **Weighed**: two crates passing on functions of one name: the later one's word that no method call names it standing for both, as it was,
  against a method call meeting the name where either is a method.
- **Taken**: the second, `builder_runs_reached_tests` served and unchanged. A test calling the earlier crate's method was not picked, seen red
  in `rust/gate/crates/rustc/src/rustc/tests/reach.rs` on the old code.
- **Reopens**: a promotion red on a test that reaches a builder's change and was not picked for it.

## Whether a filtered run counts as green for a builder (2026-12-28, S2165)

- **Weighed**: the GM's question of 2026-12-18 (RN-210), why a filtered run would not count as green in a builder when the later tiers run
  the rest: any filtered run counted, one the tool chose, or none.
- **Taken**: one the tool chose, as it has stood since 489 T80. `make builder-checks` is itself a filtered run, of the tests that reach the
  change, and its green is all a hand-in asks (`builder_runs_reached_tests`); the crate's other tests are promotion's. Answers RN-210.
- **Rejected**: a run the builder filtered by hand, `make rust-test ONLY=`. Its words are the builder's guess at what the change can break,
  and nothing compares them with the change. Its green is kept for the same words again (`filtered_green_kept`).
- **Reopens**: `make builder-checks` after a green `ONLY=` run is measured to hold builders for tests that run had already passed, past 5% of
  their checking minutes (a GUESS; not measured).

## A test file that two crates compile (2026-12-28, S2511)

- **Weighed**: a further attempt after S2225 and 501 T60, not enough because the first mended how a method's name is met and the second drops
  a green only once somebody has run afresh. `lane_batch` runs `lane_snapshot`'s test files as its own, by a `#[path]` on an inline
  module. Its picks named those tests by where the files stand, so a run met none, and an edit of one left its last green standing
  (S2443). Either every dependent's key takes such files back, or the crate that compiles them alone.
- **Taken**: the second, `builder_runs_reached_tests` served and unchanged. The walk that S2354 wrote says where a `#[path]` leads. The files
  it meets outside the crate are that crate's sources too: in its pick under the names libtest gives them, and in its keys.
- **Rejected**: every dependent's key. An edit of one test file would build and run each crate above it again.
- **Rejected**: the crate that loads the file run whole for an edit of it, and each crate above it: the scan reads the file as it reads the
  crate's own.
- **Reopens**: a kept green found standing over an edit of a file its crate compiles, or a pick that names no test there is.

## An edit to a line inside a string (2026-12-28, S2562)

- **Weighed**: a further attempt after S2225 and S2511, not enough because each mended another part of the pick. A line was judged with its
  strings blanked, so one inside a string changed nothing, as a comment does not: S137's edit of a refusal ran none of its 136 tests, and
  one was red at the correctness tier (check-4499). Either every blanked line is its function's, or strings are told from comments.
- **Taken**: the second, `builder_runs_reached_tests` served and unchanged. The line is judged with its comments alone blanked, a table's row
  that leaves only a comma too. An edit of the same refusal now picks 25 of the 136.
- **Rejected**: every blanked line: an edit of a comment would run its function's tests.
- **Reopens**: a promotion red on a test that shows an edited string and was not picked for it.

## A constant named inside a format string (2026-12-28, S2567)

- **Weighed**: a further attempt after S2225, S2511 and S2562, not enough because each mended another part of the pick. A function's words
  were read with its strings blanked, so `{WIDE}` in a `format!` was no word of it, and an edit of `WIDE` ran none of the tests that show it
  by that string alone. Either every word of a string is its function's, or the names a format string captures.
- **Taken**: the second, `builder_runs_reached_tests` served and unchanged: a `{NAME}`, and a width's or a precision's `NAME$`, in a
  function, a constant or a macro. Over 8 constants captured in the gate's crates, 6 reached tests they had not, `split`'s `DIR` 13 of its
  crate's 13 tests where it was 5; over all the gate's crates at most 15 of 10,396 tests more, and the pick took no longer.
- **Rejected**: every word of a string: a message that says a constant's name in prose would run its tests.
- **Reopens**: a promotion red on a test that shows a changed constant through a format string and was not picked for it.

## A function handed on by name (2026-12-28, S2640)

- **Weighed**: a further attempt after S2225, S2511, S2562 and S2567, not enough because each mended another part of the pick; S1722 had left
  this one aside and said so. A function was reached by its calls alone, and one in a table (`SCANS`) or given to another (`map(x)`) is
  called where nobody reads its name. S2658 changed a scan of that table, its checks were green, and the table's own test was red at promotion
  (check-4603). Either names by a path alone count as calls, or bare names too, or bare names but for those the body gives a variable.
- **Taken**: the third, `builder_runs_reached_tests` served and unchanged. Of a `let`, a loop, a parameter and a closure's the name is seen.
- **Measurements**: the pick run over the 74 newest changes of 6 crates or fewer before S2658 (2026-12-28, `own_reached` in a scratch clone, each
  against its parent): 22,204 of 51,937 tests before, 22,257 by paths alone, 23,803 with every bare name, 22,473 as taken in its trial form;
  as built, 14,062 where 13,935 were picked over the 38 newest. On S2658's own change the old pick left the red test out and this one takes
  it. The 38 took 110 s twice over where they took 100, by the clock, an unoptimized build on a busy machine.
- **Rejected**: names by a path alone: `map(x)` in the function's own module would still be missed.
- **Rejected**: every bare name: a variable would run the tests of a function that shares its name.
- **Reopens**: a promotion red on a test that reaches a change and was not picked for it.

## A source file read as text by a test (2026-12-28, 532 T69)

- **Weighed**: a further attempt after S2225, S2511, S2562, S2567 and S2640, not enough because each mended another part of the pick. A
  test that compiles its crate's own source in (`include_str!("../../record.rs")`) names nothing of what it reads, so an edit there did
  not pick it: 65 of `record`'s 113 tests ran and that one was red at promotion (check-4720). Either the crate runs whole for an edit of
  such a file, or what compiles the file in is reached.
- **Taken**: the second, `builder_runs_reached_tests` served and unchanged. A function or an item whose text names the changed file in such
  a macro is reached, whatever line changed, and what uses it as for any other.
- **Rejected**: the crate run whole: one test of `record` reads that file, and the other 112 would run for it.
- **Rejected**: a path built at compile time (`concat!`), and a macro outside every function and item, followed too: no Rust source is
  compiled in by either today, and the head of `rust/gate/crates/rustc/src/rustc/kept/reach.rs` says both are missed.
- **Measurements**: the pick over T18's own commit f805a0c22b against its parent, `record` alone (2026-12-28, `own_reached` in a scratch
  clone): 5 of its 113 tests, the one that was red among them.
- **Reopens**: a promotion red on a test that reads a changed file as text and was not picked for it.
