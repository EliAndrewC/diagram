## 2026-08-31: the floor is judged on the gate a merge needs (174)

- **Weighed**: the floor on a plain `make done`; on the optional `make done FULL=1`, where it stood; as `fail_under` in the coverage
  configuration, the GM's own example (174, `request.md`).
- **Taken**: the plain gate, 100% over the whole suite with nothing deselected, at a measured 237 s a gate against 89 s
  (`whole_gate_full`); the gate's standard named in the stamp's key (`older_standard_refused`).
- **Taken**: `GATE_STAMP_OK` kept, though a push under it needs no gate: it asks a reason, is logged and is not about coverage, and the
  GM had not asked for it to go (174's `spec.md`, FR-003a and D14).
- **Rejected**: the optional run - a plain gate stamped green below 100% and the push took it. `fail_under` - it fires on every partial
  run. The 94% ratchet and the list of four trees left out - 13,357 statements stood outside the 100%.
- **Reopens**: the GM would rather have the cheaper gate than the floor.

## 2026-08-31: code that cannot run is deleted, not marked (174 FR-009)

- **Weighed**: the 130 marker lines left as they were; judged by what each one's comment claimed; all stripped and the suite run.
- **Taken**: stripped and run, what nothing could reach deleted and the live rescues kept, each with its reason, on the GM's ruling
  recorded in 174's `request.md` (`nothing_marked_out`). Of the 469 lines the markers hid 356 were run already, and 13 sites were
  dead code.
- **Rejected**: leaving them - a marked line lets the gate pass below a true 100%. Judging by the comments - it would have deleted live
  code and kept dead code.
- **Reopens**: a line that no test can reach and that cannot be deleted or lifted out.

## 2026-08-31: the documents are checked against the floor there is (174 FR-011)

- **Weighed**: reviewers reading the documents for a false account of the floor; a test that asks the configuration.
- **Taken**: the test (`documents_tell_floor`), added by the session and not asked for by the GM, who may strike it.
- **Rejected**: the readers - six rounds each missed instances, and the test found one that thirteen had not.
- **Reopens**: the test refuses a document that tells the floor truly.

## 2026-09-02: new code owes it with no opt-in (174 FR-010)

- **Weighed**: a kept roster of what is measured; the surface derived from the tree.
- **Taken**: derived, on the GM's ruling in 174's `request.md` (`every_crate_owes`).
- **Rejected**: the roster - it left out 19 files, 1,843 statements, that nobody had decided to exempt.
- **Reopens**: the GM exempts a kind of code by name.

## 2026-11-02: the engine code being replaced is let off (448)

- **Weighed**: the floor kept on Python about to be deleted; lifted for the files a record names; lifted for whole packages.
- **Taken**: a record of files, any other file held to the floor, a stale entry refused so that the record shrinks as the port proceeds
  (`exempt_record`; the GM's words in 448's `request.md`).
- **Rejected**: keeping the floor there - the code was going away. Packages - a package can hold one stage's code and code that stays.
- **Reopens**: another body of code is slated for replacement.

## 2026-11-09: an entry must name its stages (449 T72)

- **Weighed**: porting to Rust the import walk that judged an entry naming no stage; dropping it.
- **Taken**: dropped, and such an entry refused, by the round arbiter (`ask:449-T72-coverage-exempt`; `exempt_record`).
- **Rejected**: the port - about 150 lines for a branch that no entry could reach, the record being empty.
- **Reopens**: a later replacement slates a file that no stage owns.

## 2026-11-10: the floor over Python goes with its tests (449 FR-001b)

- **Weighed**: the Python tests and their floor kept until the last Python went; both deleted at once.
- **Taken**: deleted at once, the floor left on Rust, each crate at 100% by its own tests (`whole_gate_full`; the GM's words in 449's
  `spec.md`, FR-001b). The gate's refusal of a stale exempt entry went with the Python floor, whose step made it (448's plan, D4);
  the landing's, which D4 set beside it, is what is left of `exempt_record`.
- **Rejected**: keeping them - the Python no longer changed, except by being deleted.
- **Reopens**: a language other than Rust enters the tooling.

## 2026-11-11: a nested crate answers for its own lines (449 T92)

- **Weighed**: a line counted wherever a test of any crate runs it; counted by its own crate's tests alone.
- **Taken**: its own crate's tests alone, when the gate was split into crates (`own_lines_own_tests`).
- **Rejected**: any crate's tests. Each proposed crate's tests, run alone before the split, left some lines that only another crate's
  tests reached (449 T92's plan section, `specs/449-rust-codebase/archive/plan-done/005-T82-T94.md`), and tests were written for them
  (718ad3d1a1's message). Why another crate's test was not enough is unexplained: no source weighs it.
- **Reopens**: a crate whose lines can be driven only through another crate.

## 2026-11-11: a clean crate is not run again (449 T93)

- **Weighed**: every crate run on each `make static`; the crates changed since their last green run alone; of a crate's clean
  results, the last one kept, or the last 8.
- **Taken**: the changed ones by default, the whole run left as an escape with a reason (`clean_result_stands`). The last 8 are kept,
  not one (5b3e946716); why 8 is unexplained, the code calling it a GUESS.
- **Rejected**: every crate each time as the default - an unchanged crate's passed result can be used again. The last one alone, as
  449 T93 first built it - an edit taken back ran its crate again.
- **Reopens**: a kept result found standing over a line no test runs. What would reopen the 8 is unexplained: no source says.

## 2026-11-12: a whole-tree test may leave the coverage build (449 T116)

- **Weighed**: the test that reads the whole repository kept in the coverage build; left out of it by `#[cfg(not(coverage))]`.
- **Taken**: left out, the plain test run still owing it and fixture tests reaching every line it did (`nothing_marked_out`). The GM had
  agreed on 2026-11-11 that this test's time be cut (449's `request.md`, "make static's own caching, and the three next candidates").
  His words do not say that a test may be left out; that was the task's own choice. It lets no line off, since a line only that test ran
  would turn the floor red.
- **Rejected**: keeping it - 8.9 s alone and 15-16 s beside the others, the floor of a core edit's coverage step.
- **Reopens**: a line that only such a test reaches.

## 2026-11-21: an assert message no test runs is named by the format (451 T114)

- **Weighed**: `make format` naming the lines it made; the crate's coverage run again after each format; `make static` reordered.
- **Taken**: the format names them (`unrun_message_named`), 0.16 s a file. Of 191 refused lines whose text was recovered, 70 were such
  messages.
- **Rejected**: the second coverage run - it costs a coverage build. The reordering - `make static` already checks the format first.
- **Reopens**: the coverage tool comes to count such a line as run.

## 2026-11-28: a clean result is kept by its instrumented binary (462 T572, T574)

- **Weighed**: rerunning every crate built on the edited one; rerunning the plain tests and keeping the coverage; a crate's result kept
  while its instrumented binary and what its tests read are the same.
- **Taken**: the binary's key (`clean_result_stands`).
- **Rejected**: rerunning all - 34 crates ran where 29 of 35 binaries had not changed, 91 s of a 351 s step. The plain tests - 300 s
  against 301 to 326 s, so no saving.
- **Reopens**: a kept result found standing over a line no test runs.

## 2026-11-28: a report cut short is not a test's failure (462 T575, T584)

- **Weighed**: one line for every failure, as it stood; the crate's coverage run again.
- **Taken**: the step that failed is named, and a cut profile runs the crate again once (`cut_profile_rerun`).
- **Rejected**: one line - a gate went red with every test passing and no cause named.
- **Reopens**: a second cut in a row that is not a full or busy disk.

## 2026-11-29: a blocking change reaches main without it (461 T232, 477 T32)

- **Weighed**: a blocking change waiting for a batch; moving main at once on the correctness tests; doing so after a coverage run of its
  crates.
- **Taken**: at once, on the GM's words that 461 T232's line holds (`direct_route_unasked`). The coverage run stands open, not
  rejected: 477 T22 put an uncovered line on main and every batch after it went red, and 477 T32, which asked for the run, built none
  and left it to the GM (697ab83175's message), since it reverses what he accepted and adds minutes to each blocking hand-in.
- **Rejected**: the wait - the change was holding up everything else.
- **Reopens**: more than 20 of the last 200 changes to reach main take this route (10%, a GUESS).

## 2026-12-01: the floor is read beside the other checks, not after them (468 T17)

- **Weighed**: the steps of `make static` one after another, stopping at the first red; all of them side by side, each red reported.
- **Taken**: side by side (`whole_gate_full`). The GM had asked that day for "separate things that can be shown to work independently"
  (`specs/503-top-level-tidy/rulings-2026-12-01.md`, RN-065), and `scripts/gates/static-run.sh` quotes him for it. The floor had been read
  last so that a run's own failures were reported; they still are.
- **Rejected**: one after another - in lane-69's first attempt a red lint hid the coverage step, which never ran, and each hidden red
  cost a fix-up round more.
- **Reopens**: a red of the floor that hid another failure of its run.

## 2026-12-01: a clean crate stays clean across its batch's fix-up (468 T19, T23, T203, T222)

- **Weighed**: covering again each crate the fix moved; keeping every crate clean at the red attempt; keeping only those the fix does not
  touch.
- **Taken**: by the kind of red the fix answers, every red of the fix-up read and not its first alone (`clean_result_stands`; the GM's
  rulings in `specs/503-top-level-tidy/rulings-2026-12-01.md` and
  `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`).
- **Rejected**: covering all again - a lint-only fix re-ran the tests and coverage of its crate. Keeping all after a test or coverage
  fix - such a fix changes the code the count is over.
- **Reopens**: a coverage red reaching main that a kept result hid.

## 2026-12-01: a message written so by hand is named too (468 T04)

- **Weighed**: naming only what the format pass made, as 451 T114 had it; naming what the builder wrote as well.
- **Taken**: both, in a builder's checks (`unrun_message_named`): three batch gates in a row had failed on such a line, two minutes and
  a gate run again each.
- **Rejected**: the format pass's alone - it let those lines through, the files being formatted already.
- **Reopens**: as the entry of 2026-11-21 says.

## 2026-12-05: only the blocking change skips the gate (468 T199)

- **Weighed**: main taking all that develop holds, as it did; the blocking change alone; all of it, with a review of its own owed.
- **Taken**: the blocking change alone, the rest left for the next batch (`direct_route_unasked`).
- **Rejected**: all of it - a blocking hand-in took another feature's Rust change to main with no gate and no batch review.
- **Reopens**: more than 10% of the blocking hand-ins among the last 200 changes to reach main could not be taken alone (a GUESS).

## 2026-12-07: which words of a note ask for a run (477 T75, T94, T97, T107, T116, T131)

- **Weighed**: refusing any note that names coverage; refusing a sentence that asks a builder for a run, however it is told.
- **Taken**: the sentence that asks (`landing_tier_only`): a check's name holding the word passes, and so does a note telling what is
  refused, while an ask before or after a refusal in the same sentence is still held, and one above the brief's block as one below it.
- **Rejected**: any naming - it refused a note on two checks whose names hold the word (477 T94).
- **Reopens**: a note that asks for a run in words this passes.

## 2026-12-16: the two map crates are let off while the map work waits (477 T651, T697)

- **Weighed**: the floor kept on `rust/mode_a` and `rust/phases` while no map is worked on; lifted for them by a switch.
- **Taken**: lifted (`every_crate_owes`), on the GM's ruling in 489's `request/01-2026-12-16-close-out-a-long-lived.md`, "the map code
  switched off while the process work runs", with every other check of the two crates.
- **Rejected**: the floor kept there - it held process work to tests of code that he had put on hold.
- **Reopens**: the switch `map-work` set to `on`, which ends it.

## 2026-12-18: coverage is asked at the landing alone (451 T308, 451 T381, 477 T678, 489 T69)

- **Weighed**: each builder running coverage over the crates it changed; the promotion to develop running it; the landing gate alone.
- **Taken**: the landing gate alone, `BUILDER_COVER=1` the opt-in, a session's note asking a builder for it refused (477 T71;
  `landing_tier_only`). The GM's words: 451's `request.md` under 2026-11-26 and 489's under 2026-12-18.
- **Rejected**: the builder's run, tried twice and reversed twice - as 451 T381, 7 to 111 s on each builder's own path to save repairs
  that block none; as 477 T678, after 28 of 35 first reds were coverage, 2-187 s a crate. The promotion - ruled out in the same words.
- **Reopens**: the repairs after a landing gate are measured to hold builders back by more than the run would.

## 2026-12-22: the direct route is watched by its share of what reaches main (500 T61)

- **Weighed**: reopening on any uncovered line the route puts on main; on the route's share of the last 200 changes.
- **Taken**: the share, since the log holds it and each such change is one the floor did not see (`direct_route_unasked`).
- **Rejected**: the single line - accepted in advance when the route was made.
- **Reopens**: the lane log no longer records a direct landing apart.
- **Measurements**: the last 204 changes to reach main, from 2026-12-19.
  - `measurements/results/2026-12-22T05-53-56Z/`: 6 took the direct route; the landing gate ran 80 times, 56 red, 24 of them in coverage
    and 1 in coverage alone; 2 tests are marked out of the coverage build and no other code.

## 2026-12-22: the binaries' lines are owed too (500 T84)

- **Weighed**: `own_lines_own_tests` as the coverage step has it, a crate's library tests alone, against the decision, the whole suite with
  nothing deselected.
- **Taken**: the decision stands, no ruling having narrowed it; the step's leaving out a binary's lines and tests is a fault of the code,
  filed as 500 T90.
- **Rejected**: the rule brought to the code: a program's lines could stand untested on main with nobody having let them off.
- **Reopens**: 500 T90 finds a binary whose lines no test of its crate can run.

## Where the code and the text disagreed at the close-out (500 T61, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `9. The verification and iteration rules, as ruled` in `part-3.md` (500 T72): lines 76-78 tell as current a Python floor and an exempt record that lists engine files. `docs_mechanism.rs` (500 T72): `prescribed` refuses with "the floor is `coverage report --fail-under=100` in the Makefile: describe that". `exempt_claims` in `docs_mechanism.rs` (500 T72): line 138 reads only `.py` files under `l7r`. `How the Rust code is written` in `rust-code.md` (500 T86): lines 45-46 allow an unreachable boundary call an exclusion from the count. `coverage.rs` (500 T88): `judged` drops any sentence holding a negation word anywhere, even one that does not negate the ask.
- **Taken**: for 500 T86 and 500 T88 the text stands and the code is to follow; 500 T72 retires the Python relics, and `exempt_record` leaves the card with them.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session reading it looks for a floor and exemptions that are not there and is not told of the Rust one; an author it refuses is told to write a false description of the floor, and a document describing the retired Python floor as current passes; a Rust module whose comment claims it owes no coverage is never caught by this check, though the cover step still asks its lines; an author following the document marks production code out of the coverage build, and no check refuses that form; a wrong write passes: a note saying "Run coverage before you hand in, do not skip it" reaches the builder with no `COVERAGE_ASK_OK`.
- **Reopens**: code in a language other than Rust brought under the floor (500 T72); builders' notes that only decline a coverage
  run refused because the negation stands away from the ask (500 T88); for 500 T86, as the entry of 2026-08-31 says.

## Code no test can reach: left inside, or lifted out (2026-08-28, 503 T43)

- **Weighed**: a function inside another left there and tested through a long setup, against moving it out to where a test can call it.
- **Taken**: `nothing_marked_out`, its second half. The GM's words: `specs/503-top-level-tidy/rulings-2026-08-28.md`.
- **Rejected**: left inside - its test needs "a lot of very complicated setup", in his words.
- **Reopens**: a function lifted out for its test that other code then came to depend on, to its harm.

## 2026-12-23: two checks that serve the floor are named here (500 T75)

- **Weighed**: the format's naming of an unrun message and the test of the documents as rules of this decision; as another's.
- **Taken**: this one's (`unrun_message_named`, `documents_tell_floor`): each exists only because the floor does. What the test's
  refusal says of the Makefile is a fault of the code, 500 T72's.
- **Rejected**: another decision's - none is about what the coverage run counts or what the documents say of it.
- **Reopens**: 500 T72 leaves the test nothing to read for.

## 2026-12-23: a check refuses shipped code marked out of the coverage build (500 T69)

- **Weighed**: the form left to the author and the review; a check of its text; a check that works out which builds the code is in.
- **Taken**: the last (`nothing_marked_out`), a step of `make static`: refused where the code ships and the coverage build lacks it.
- **Rejected**: the author alone - a marked line reads as 100% and nobody is told. The text - `all(unix, not(coverage))` passes it, and
  `any(test, not(coverage))`, which is counted, does not. A list of uses let off - a test says it is one in its own attribute.
- **Reopens**: `#[cfg(not(test))]`, 43 uses on 2026-12-23, is ruled on; or shipped code that cannot be built with the coverage flag.

## 2026-12-23: a negation excuses only the words it governs (500 T88)

- **Weighed**: a sentence holding a negation word passed whole, as the guard on a builder's notes had it; the words the negation governs
  taken out and the rest judged; every sentence naming coverage beside an ask verb refused, negated or not.
- **Taken**: the words it governs taken out (`landing_tier_only`). A negation turned back ("do not skip coverage", "ensure no coverage
  gap is left") is an ask.
- **Rejected**: passing the sentence whole - "Run coverage before you hand in, do not skip it" reached the builder with no
  `COVERAGE_ASK_OK`. Refusing negated asks too - a note that tells a builder to run no coverage says what this decision wants said.
- **Reopens**: notes that only decline a coverage run refused because the negation stands away from the ask.
