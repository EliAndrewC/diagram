## Correctness before `develop`, the standards after it (2026-11-28 and -29, 461 request.md)

- **Weighed**: one gate before work can be built on, or a fast stage before `develop` and the whole gate before `main`; and at the fast
  stage every crate built on a changed one and every hook suite, or the changed ones alone.
- **Rejected**: every hook suite: a suite seldom breaks where its hook did not change.
- **Rejected**: the dependent crates' tests: seven test reds that night, none of them a dependent broken by a change under it.
- **Taken**: `correctness_at_promotion` and `dependents_at_validation`, the GM's rulings under 2026-11-28 (evening) and 2026-11-29.
- **Reopens**: a frequent red at validation in a dependent crate, or in a suite whose hook did not change, that others had built on
  (`docs/process/audits/check-tier-checks.md` holds its threshold).

## Lint leaves the builders (2026-11-28, 462 request.md; restored 2026-11-30, 464 T153)

- **Weighed**: lint in each builder, or at validation alone; at promotion, a lint red that puts the change out, or one reported.
- **Rejected**: lint in the builders, put back for some hours on 2026-11-30 on a sum of machine minutes: 152.9 minutes of ejections and
  repairs without it against 128.5 saved. The minutes a task waits are the measure, and lint's are none once it leaves the builder.
- **Taken**: `lint_at_validation`, promotion still linting and only reporting.
- **Reopens**: minutes a landed task waits on lint as it is now placed.

## Lint leaves promotion too (2026-12-05, the session's, on the GM's question; `docs/process/audits/check-tier-checks.md`)

- **Weighed**: the reported lint kept, or none.
- **Rejected**: keeping it: 955 s of 8,339 s of promotion's runs that day, `develop` held meanwhile, and nothing acted on the 8 reds it
  reported; validation's fix-up mended each batch anyway.
- **Taken**: `lint-changed` out of `check-tier-checks`; the report stays in the code for a setting that names it.
- **Reopens**: a use of an early report that saves validation's fix-up rounds, measured.

## A change of comments compiles nothing in a builder (2026-12-15, 485 T58, 485 T59)

- **Weighed**: every step for every change; the skip for plain comments, a documentation comment still linted; or the skip for every comment.
- **Rejected**: documentation comments linted in the builder: the GM's words part no comment from another.
- **Taken**: `comments_compile_nothing`. 485 T59 sized it: a plain comment was spared already by the kept greens, a documentation
  comment cost one crate a test build of 15.9 s and more, and the builds of every crate on a shared one.
- **Reopens**: a red at validation that a skipped change caused, or a skip that misses most changes of comments alone
  (`docs/process/audits/builder-checks-comment-skip.md`).

## What earns a check an earlier place (2026-12-19, 494 request.md, RN-213)

- **Weighed**: a check added at filing or promotion because validation was the first to find its fault, or left at validation.
- **Rejected**: adding it for that reason: it slows every builder to make validation faster.
- **Taken**: `earlier_only_if_develop_breaks`, the GM's ruling.
- **Reopens**: the GM's word.

## The dependents leave the builders as well (2026-12-23, 516 T03, 516 T19)

- **Weighed**: the dependents' tests in each builder's checks, where they had stood since one change reddened another crate's tests on
  `develop`, or at validation; and a compile of the dependents alone.
- **Rejected**: the tests: 715 minutes of building and 268 of running in a day; 40 of their 65 red lines were two crates' tests, red in
  task after task.
- **Rejected**: the compile alone (516 T19): 132 minutes that day and no red.
- **Taken**: `dependents_at_validation` holds for the builders too. The option that ran them was deleted by 519 T06.
- **Reopens**: `docs/process/audits/builder-dependents-tests.md` holds the threshold.

## A hand-in confirms (2026-12-23, 516 T01)

- **Weighed**: the hand-in asking its checks again and compiling where its work meets newer work; or confirming the builder's own green.
- **Rejected**: asking again: 796 first passes at a median of 52.8 s, and hand-ins waiting in line for each other, a median of 584.6 s
  over 143 waits.
- **Rejected**: the compile where two works meet: 33 runs, no red.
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
- **Taken**: this ident, each rule as the code has it; no behavior changed. The hook suites missing from promotion are filed as 528 T96.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-17-34Z/` - over 2026-12-11 to 2026-12-24, promotion ran 1,722 times, 268 of them red, at a median of 2.0
    minutes; validation's 301 red attempts of 449 held lint in 111 and coverage in 103, a failing test or build in 16 and a guard suite
    in 9, its last attempt on 2026-12-22. A hand-in took a median of 45 s, and 65 s on 2026-12-24, its waits among it.
- **Reopens**: a rule found in the code, about the stage a check runs at, that this card does not hold.
