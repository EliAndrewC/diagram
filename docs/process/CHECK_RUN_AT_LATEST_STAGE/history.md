## Correctness before `develop`, the standards after it (2026-11-28 and -29, 461 request.md)

- **Weighed**: one gate before work can be built on, or a fast stage before `develop` and the whole gate before `main`; and at the fast
  stage every crate built on a changed one and every hook suite, or the changed ones alone.
- **Rejected**: every hook suite: a suite seldom breaks where its hook did not change.
- **Rejected**: the dependent crates' tests: seven test reds that night, none of them a dependent broken by a change under it.
- **Taken**: `correctness_at_promotion` and `dependents_at_validation`, the GM's rulings under 2026-11-28 (evening) and 2026-11-29.
  Answers RN-051 with `dependents_at_validation`. Answers RN-104 with `dependents_at_validation`.
  Answers RN-161 with `correctness_at_promotion`. Answers RN-164 with `correctness_at_promotion`.
  Answers RN-175 with `dependents_at_validation`.
- **Reopens**: a frequent red at validation in a dependent crate, or in a suite whose hook did not change, that others had built on
  (`docs/process/audits/check-tier-checks.md` holds its threshold).

## Lint leaves the builders (2026-11-28, 462 request.md; restored 2026-11-30, 464 T153)

- **Weighed**: lint in each builder, or at validation alone; at promotion, a lint red that puts the change out, or one reported.
- **Rejected**: lint in the builders, put back for some hours on 2026-11-30 on a sum of machine minutes: 152.9 minutes of ejections and
  repairs without it against 128.5 saved. The minutes a task waits are the measure, and lint's are none once it leaves the builder.
- **Taken**: `lint_at_validation`, promotion still linting and only reporting. Answers RN-036 with `lint_at_validation`.
  Answers RN-063 with `lint_at_validation`. Answers RN-167 with `lint_at_validation`.
- **Reopens**: more than 10% of the last 50 landed tasks waiting on lint as it is now placed (the share and the window a GUESS:
  `docs/process/audits/check-tier-checks.md` names the measure and no number).

## Lint leaves promotion too (2026-12-05, the session's, on the GM's question; `docs/process/audits/check-tier-checks.md`)

- **Weighed**: the reported lint kept, or none.
- **Rejected**: keeping it: 955 s of 8,339 s of promotion's runs that day, `develop` held meanwhile, and nothing acted on the 8 reds it
  reported; validation's fix-up mended each batch anyway.
- **Taken**: `lint-changed` out of `check-tier-checks`; the report stays in the code for a setting that names it.
- **Reopens**: a use of an early report that saves validation's fix-up rounds, measured.

## A change of comments compiles nothing in a builder (2026-12-15, 485 T58, 485 T59)

- **Weighed**: every step for every change; the skip for plain comments, a documentation comment still linted; or the skip for every comment.
- **Rejected**: documentation comments linted in the builder: the GM's words part no comment from another.
- **Taken**: `comments_compile_nothing`. 485 T59 sized it (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-15/485-t59-comment-cost/results.md`): a
  plain comment was spared already by the kept greens, a documentation comment cost one crate a test build of 15.9 s and more, and the
  builds of every crate on a shared one.
- **Reopens**: a red at validation that a skipped change caused, or a skip that misses most changes of comments alone
  (`docs/process/audits/builder-checks-comment-skip.md`).

## What earns a check an earlier place (2026-12-19, 494 request.md, RN-213)

- **Weighed**: a check added at filing or promotion because validation was the first to find its fault, or left at validation.
- **Rejected**: adding it for that reason: it slows every builder to make validation faster.
- **Taken**: `earlier_only_if_develop_breaks`, the GM's ruling. Answers RN-051 with `earlier_only_if_develop_breaks`.
  Answers RN-175 with `earlier_only_if_develop_breaks`. Answers RN-210 with `earlier_only_if_develop_breaks`.
  Answers RN-213 with `earlier_only_if_develop_breaks`. Answers RN-232 with `earlier_only_if_develop_breaks`.
- **Reopens**: the GM's word.

## Promotion tests no crate for its comments (2026-12-23, 516 T51)

- **Weighed**: promotion testing each crate whose comments changed, where the GM's words for 485 T58 had put the compile a builder skips;
  or leaving that to validation too.
- **Rejected**: testing them: one batch of comment edits had promotion test 31 of 79 crates.
- **Taken**: a comment is no input under `correctness_at_promotion`, on the GM's word, which commit abb73cc95c records and 516 T51's line
  does not. A crate whose tests read the file, or that compiles its text in, is still tested.
- **Reopens**: a change of comments alone that breaks `develop` for others. Set here, no source giving a trigger.

## The dependents leave the builders as well (2026-12-23, 516 T03, 516 T19)

- **Weighed**: the dependents' tests in each builder's checks, where they had stood since one change reddened another crate's tests on
  `develop`, or at validation; and a compile of the dependents alone.
- **Rejected**: the tests: 715 minutes of building and 268 of running in a day; 40 of their 65 red lines were two crates' tests, red in
  task after task (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t03-dependents-tests/results.md`).
- **Rejected**: the compile alone (516 T19): 132 minutes that day and no red, waits left out, by the same file; the 166 of 516 T19's line
  holds the waits.
- **Taken**: `dependents_at_validation` holds for the builders too.
- **Reopens**: `docs/process/audits/builder-dependents-tests.md` holds the threshold.

## A hand-in confirms (2026-12-23, 516 T01)

- **Weighed**: the hand-in asking its checks again and compiling where its work meets newer work; or confirming the builder's own green.
- **Rejected**: asking again: 796 first passes at a median of 52.8 s, and hand-ins waiting in line for each other, a median of 584.6 s
  over 143 waits (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t01-hand-in-steps/results.md`).
- **Rejected**: the compile where two works meet: 33 runs at a median of 134 s, no red (the same file; 516 T19's line asks for its
  removal).
- **Taken**: `green_confirmed_at_hand_in`, the GM's ruling.
- **Reopens**: a promotion red for a fault that a check run again at the hand-in would have found, in work with a green of its own.
  Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T08)

- **Weighed**: which decision owns where a check runs: `BUILDER_STEP_WEIGHED`, `CHECKS_RERUN_ONLY_WHAT_CHANGED`, `COVERAGE_FLOOR_FULL`,
  `GATE_RUNS_WHOLE_SUITE`, or an ident of its own.
- **Rejected**: `BUILDER_STEP_WEIGHED`: it says who weighs a step added to the builders, and would stand wherever the checks ran.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it keeps a green that was given; here none has been given yet, and the check is put off,
  a change of comments among them.
- **Rejected**: `COVERAGE_FLOOR_FULL`, which keeps its own `landing_tier_only`: its subject is the floor, coverage's place one part of it.
- **Rejected**: `GATE_RUNS_WHOLE_SUITE`: it says the gate runs whole, not what runs before it.
- **Taken**: this ident, each rule as the code has it; no behavior changed. The hook suites missing from promotion are filed as 528 T96:
  taken out on 2026-12-21, "hooks reds environmental, held until 501 T01 lands" (the setting's logged reason, commit `5e4e6f5309`), and
  501 T01 is ticked.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-17-34Z/` - over 2026-12-11 to 2026-12-24, promotion ran 1,722 times, 268 of them red, at a median of 2.0
    minutes; validation's 301 red attempts of 449 held lint in 111 and coverage in 103, a failing test or build in 16 and a guard suite
    in 9, its last attempt on 2026-12-22. A hand-in took a median of 45 s, and 65 s on 2026-12-24, its waits among it.
- **Reopens**: a rule found in the code, about the stage a check runs at, that this card does not hold.

## A light tree's deletion waits for promotion (2026-12-25, S1513)

- **Weighed**: a deletion of code in a light tree sent to a crate's tests, which are refused there, or to the checks that compile nothing.
- **Taken**: the second, in `comments_compile_nothing`, so that its hand-in has a green to confirm; promotion tests it. In a Rust
  builder's tree a deletion stays code.
- **Reopens**: what reopens `LIGHT_BUILDER_COMPILES_NOTHING`'s entry of the same day.

## The repository's own files, not asked at the hand-in (2026-12-25, S1747)

- **Weighed**: the hand-in asking, of the files the work changed and with no compile, what four tests compare: a new file's carry rule, a
  setting's place, the launcher's list of verbs, a new guard's row in the firing-log suite; and the hand-in writing the three modal checks'
  agent files again where the work changed a page they repeat.
- **Rejected**: the four questions, built and taken out. Replayed on the four batches cited for them, they would have named one fault:
  check-4030's verb, a fault seen once. check-3916's work created the suite itself, 4025's brought the rule with it, and 4027's rule had
  changed on `staging` while a hand-in runs as `develop`'s build. The `builder-step-check` agent refused the step on that.
- **Rejected**: the agent files, built and taken out. Four batches went red on them (check-1978, 3227, 3926, 4034), 50.3 minutes of
  batches, and in each the files were in step before the change at fault and out of step after it. But 496 T35 asked `make
  builder-checks` for this over check-3227 and was withdrawn on the GM's words of 2026-12-19 (RN-213). Writing the file is not checking it,
  yet whether that is difference enough is his to say, so the same agent refused it without his word.
- **Taken**: no change here; promotion asks them still, and is to ask its quick checks first (F525.T02, F525.T03).
- **Reopens**: the GM's word on the agent files; for the rest, the threshold of
  `docs/process/audits/declined-repository-questions-at-hand-in.md`.

## A plan section written beside the tests (2026-12-25, S1831)

- **Weighed**: a green over documents that moved while the tests ran thrown away, as it was; kept for the crates, the checks that compile
  nothing left to the builder; or those asked again in the same run.
- **Rejected**: the first: 69 such reds in 23 hours, and 254 minutes in all from each to its builder's next green, a median of 1.7
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-25/s1831-small-change/results.md`). The hand-in had let documents move after a green all along.
- **Rejected**: the second: one more command for the builder, which the run can give itself.
- **Taken**: `documents_moved_keep_green`.
- **Reopens**: a promotion red in a crate whose test reads a document that moved in this way.

## The callers of what a change altered, at promotion (2026-12-26, S1991)

- **Weighed**: the crates built on a changed one left to validation, as they were; a compile alone, at promotion, of those naming an altered
  public item; their tests there; or the tests of every crate the change reaches.
- **Rejected**: the first: on 2026-12-26 three changes broke four crates they had not touched, past the threshold of 3 in a week, and each
  stood until a later change touched the broken crate, promotion stopped while the cause was looked for.
- **Rejected**: the compile alone: two of the four compiled and failed a test.
- **Rejected**: every crate reached: following each call through every crate built on the change took minutes for one promotion.
- **Taken**: `callers_at_promotion`. It names all four from the change at fault, and adds 3.3 crates a promotion on the mean, none in half of them
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/s1991-callers/results.md`). The builders still run none.
- **Reopens**: more than 1 such break in a week met after the change reached `develop`; or `docs/process/audits/builder-dependents-tests.md`'s cost.

## A repair is told each red its promotion's search met (2026-12-27, S2092)

- **Weighed**: a further attempt after S1991, S2032 and 516 T03, not enough because the rule was too loose: the crates it picks left out
  three that one cause turned red a second time (check-4213, then check-4217 after its repair r739), and S2032 tells of the snapshot's own
  log alone, not of a red only the search met. The ways: `callers_at_promotion` followed one call
  further, or two; every crate built on the change tested once by the repair of a red in a crate its change had not
  edited; the crates red in the search's own logs named to the repair.
- **Rejected**: the calls followed further. One call does not reach `land_carry` or `programs/rest`, two of the three crates red again; two
  calls reach them and test 10.6 crates more a promotion on the mean, against 4.3 as it stands.
- **Rejected**: the repair's run. `builder-step-check` (af599045fddbe4c80) refused it: the second red was seen once, promotion met it, and it is
  the dependents' run taken out of the builders, for fewer of them, without the GM's word. It holds all three crates, 67 for r739.
- **Taken**: the names. The brief says each crate red in the search's logs and not in the promotion's own. It would have named `land_carry`
  to r739, and nothing to any other of the week's 36 repairs. `measure_where` and `programs/rest` were in no log of check-4213, and are
  still met at the next promotion (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s2092-further/results.md`).
- **Reopens**: a second repair in a week whose next promotion is red by the same cause in a crate neither changed; the repair's run then
  goes to the GM with the count.

## The tests that read a document, run by the builder who changed it (2026-12-26, S1577)

- **Weighed**: a further attempt after S1747 and 496 T35, not enough because each asked about certain files only: `make builder-checks`
  testing every crate that declares it reads a document or a setting the work changed.
- **Rejected**: 0.55 crates more a commit, about two minutes for the one tried, and none of the three faults that came back would have been
  caught: their changes were documents and comments, which compile nothing (`comments_compile_nothing`).
- **Rejected**: `make builder-checks` writing the modal checks' agent files, built and taken out: the GM's word is still wanted, as S1747's
  entry says. S1777 has the promotion runner write them.
- **Taken**: no change; promotion runs those tests.
- **Reopens**: the threshold of `docs/process/audits/declined-document-readers-at-builder-checks.md`.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/standalone-s1577-document-readers/results.md`.

## A task's own section asks for no second green (2026-12-27, S2230)

- **Weighed**: a further attempt after 516 T01 and S1831, not enough because the rule was too loose: a green was of the whole tree, whatever
  the checks read. A green kept by the files each check reads; or kept where what moved is read by none.
- **Rejected**: one kept for each check: process-idents reads every document outside `specs/`, so an edit there owes a run all the same, now a
  median of 5 s.
- **Taken**: the second, in `green_confirmed_at_hand_in`: the text of a standalone task's own file, and a run asked where nothing moved. Of 280
  such greens in ten busy hours 41 followed an edit of that file alone and 46 no edit seen; of 128 in the next 24 hours, 11 and 14
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s2230-greens/results.md`).
- **Reopens**: a promotion red on a standalone task's own file in work whose green stood so.

## A hand-in that goes on after a stop is refused over a known red (2026-12-27, S1808)

- **Weighed**: a further attempt after 516 T01, not enough because the rule was too loose: a hand-in going on after a stop was asked for
  the code edited since and nothing else, so 525 T02's edit of a history file went in seconds after its own check had found it at fault.
  Asking a green of the documents too; the hand-in asking the checks itself; or refusing only what the builder's last check found red.
- **Rejected**: a green of the documents: 148 of 363 such hand-ins had no check since their stop, so each would owe one more run and a
  builder's turn, for faults that have held up no promotion; and 1 of 99 of them landed one, against 3 of 89 whose green was confirmed.
- **Rejected**: the hand-in asking them itself: the GM ruled that out in 516 T01.
- **Taken**: the third, in `green_confirmed_at_hand_in`. Of 1,461 hand-ins in 4.5 days 2 went in over a check that had ended red
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s1808-red-hand-ins/results.md`).
- **Reopens**: a promotion red for a document edited between a hand-in's stop and its going on, with no check run between.

## A make file's new target or command, held to its lists in the builder (2026-12-28, S862)

- **Weighed**: a further attempt after S1747 and S1577, not enough because the rule was too loose: they weighed documents, settings and
  faults seen once, and left the make files out; two tests of those have since turned four promotions red in three days. Testing every crate
  that declares a moved read; those on a test program that stands; the two tests alone, in a small crate built for each change of a make
  file; what they ask as a check that compiles nothing; and the tests of the `make builder-checks` recipe, for a change to it.
- **Rejected**: the first: 4,437 crate runs in five days, for at least 12 faults in 30, some 20 by the rate of the repairs whose log is left.
- **Rejected**: the second: such a program stands for about one crate in 25 in a builder's tree.
- **Rejected**: the third, built and taken out: `builder-step-check` (aff47536994414386) refused 11 to 64 minutes a day of builds to compare
  text with text, where 17 of 77 such changes add a target or a command.
- **Rejected**: the fifth, as a step: 9 minutes a day for two reds in 30 days (r626, r718). The recipe's own comment names the tests
  instead.
- **Taken**: the fourth, `make_lists_in_builder`, as that agent proposed: it names all four faults and stops none of 87 sound changes; the
  lists are read from the tree, so an older build answers right
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-28/s862-declared-readers/results.md`).
- **Reopens**: a third red of the recipe's tests, counted from 2026-12-28; or another test of a declared read, the agent files' apart
  (S1777), red at two promotions in 30 days from then for work that did not name its crate (both GUESSES).
